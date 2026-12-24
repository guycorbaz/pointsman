//! The database: the only module that reads or writes it.
//!
//! Every function blocks; the web handlers call them on a blocking thread.

mod claims;
mod discards;
mod documents;
mod history;
mod ids;
mod incidents;
mod journal;
mod late;
mod mail;
mod migrations;
mod moves;
mod retention;
mod routings;
mod snapshot;
mod undos;

use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;
use std::{fs, io};

use arc_swap::ArcSwapOption;
use jiff::tz::TimeZone;
use jiff::{SignedDuration, Timestamp};
use rusqlite::{
    Connection, ErrorCode, OptionalExtension, Transaction, TransactionBehavior, params,
};
use serde_json::json;

use crate::auth::{Actor, ConfigActor};
use crate::config::{self, Code, Config, Finding, Retention, SnapshotSettings, StoreSettings};
pub use claims::GoOn;
pub use discards::{Discard, Return};
pub use documents::{
    DOCUMENTS_FOLDER, Document, Duplicate, Earlier, Hold, NewDocument, Place, SourceVersion,
    Taking, Waiting,
};
pub use history::{Detail, HistoryItem, Line, LineCopy, Routing};
use ids::IdGenerator;
pub use incidents::{Incident, IncidentKind, SettledAs, Settling};
use journal::Event;
pub use journal::Pause;
pub use late::LateCopy;
pub use mail::{IncidentCounts, MailBacklog, MailFailure, MailPassword};
pub use moves::Moving;
pub use retention::{Future, Original, Purge, PurgeEnd, Purged, Rule};
pub use routings::{
    Beginning, Begun, Choice, Chosen, CopyChoice, CopyState, Decisions, Delivered, End, Failed,
    Failure, FileAt, FolderChoice, Kept, NotStarted, Recovered, Refusal, RoutingState, Settled,
    Spot, Step, StepState, Twin, choosing, destinations, left_out, spots, withdrawn,
};
#[cfg(test)]
pub use snapshot::SnapshotHistory;
pub use snapshot::{SnapshotFailure, SnapshotOutcome, check_copy};
pub use undos::{CopyOutcome, Undo, UndoBeginning, UndoState, UndoStop, Undoable, UndoneCopy};

use crate::i18n::Language;
use documents::removed_in_use;
use routings::Reservations;

pub const DATABASE_FILE: &str = "pointsman.db";
const BUSY_TIMEOUT: Duration = Duration::from_secs(5);

/// Messages carry no path: they end up in the log.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("the folder does not exist")]
    NoFolder,
    #[error("the folder cannot be used: {0}")]
    Folder(io::ErrorKind),
    #[error("the database is at version {found}, newer than version {supported} of this Pointsman")]
    NewerDatabase { found: i64, supported: i64 },
    #[error("the database failed: {}", database_error_kind(.0))]
    Database(#[from] rusqlite::Error),
    #[error("a copy of the database failed its check")]
    DamagedCopy,
    #[error("the database could not be brought to version {version}, and stays as it was: {cause}")]
    Migration { version: i64, cause: Box<Error> },
    #[error("a row of the database refers to one that does not exist")]
    BrokenReference,
}

/// The kind of a database error, without the path some messages hold.
fn database_error_kind(error: &rusqlite::Error) -> String {
    match error.sqlite_error() {
        Some(error) => format!("{:?} ({})", error.code, error.extended_code),
        None => "unexpected content".to_owned(),
    }
}

/// What added a revision.
#[derive(Clone, Copy, Debug)]
pub enum Source {
    Configurator,
    Import,
    Cli,
}

impl Source {
    fn as_str(self) -> &'static str {
        match self {
            Self::Configurator => "configurator",
            Self::Import => "import",
            Self::Cli => "cli",
        }
    }
}

/// The active configuration revision, as stored.
#[derive(Debug)]
pub struct Revision {
    /// UUIDv7.
    pub id: String,
    pub number: i64,
    pub toml: String,
    pub actor_id: String,
    /// UTC, RFC 3339.
    pub created_at: String,
    /// The configuration, or why this version cannot use it.
    pub config: Result<Config, Vec<Finding>>,
}

impl Revision {
    /// The settings of the whole installation. An unusable configuration has the
    /// defaults: documents may be waiting all the same.
    pub fn settings(&self) -> (StoreSettings, SnapshotSettings) {
        match &self.config {
            Ok(config) => (config.store.clone(), config.snapshot.clone()),
            Err(_) => Default::default(),
        }
    }

    /// The periods of the purges; `None` while they are off, and for an unusable
    /// configuration.
    pub fn retention(&self) -> Option<Retention> {
        self.config.as_ref().ok()?.retention()
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum Activation {
    Added { number: i64 },
    Unchanged { number: i64 },
}

#[derive(Debug)]
pub enum ActivationError {
    /// Nothing was stored, for these reasons.
    Refused(Vec<Finding>),
    /// Nothing was stored: the configuration deletes earlier than the active one, and nobody
    /// confirmed it.
    Unconfirmed(PurgeWarning),
    Store(Error),
}

/// What to tell a person before a configuration deletes earlier than the active one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PurgeWarning {
    /// How many originals the next purge would delete.
    pub originals: u64,
    /// The new periods.
    pub retention: Retention,
    /// Whether the purges are on already.
    pub is_on: bool,
}

impl PurgeWarning {
    pub fn texts(&self, language: Language) -> [String; 3] {
        let key = if self.is_on {
            "purge-warning-shorter"
        } else {
            "purge-warning-on"
        };
        let periods = [
            ("originals", self.retention.originals),
            ("fingerprints", self.retention.fingerprints),
            ("journal", self.retention.journal),
        ];
        [
            language.text_with(key, periods),
            language.text_with("purge-warning-count", [("count", self.originals)]),
            language.text("purge-warning-final"),
        ]
    }
}

impl From<rusqlite::Error> for ActivationError {
    fn from(error: rusqlite::Error) -> Self {
        Self::Store(error.into())
    }
}

pub struct Store {
    database: Mutex<Database>,
    live: ArcSwapOption<Revision>,
    /// The data folder, without symbolic link and as given.
    data_folders: Vec<PathBuf>,
    /// The choices that wait their turn or run. Locked after the database.
    reservations: Mutex<Reservations>,
    /// The documents whose original must not expire now. Locked after the database.
    relied_on: Mutex<HashSet<String>>,
}

struct Database {
    connection: Connection,
    ids: IdGenerator,
}

impl Store {
    /// Opens the database of an existing, writable folder and brings it up to date.
    pub fn open(folder: &Path) -> Result<Self, Error> {
        let unusable = |error: io::Error| match error.kind() {
            io::ErrorKind::NotFound => Error::NoFolder,
            kind => Error::Folder(kind),
        };
        let real = fs::canonicalize(folder).map_err(unusable)?;
        if !real.is_dir() {
            return Err(Error::Folder(io::ErrorKind::NotADirectory));
        }
        let mut data_folders = vec![real.clone()];
        let given = std::path::absolute(folder).map_err(unusable)?;
        // `absolute` drops no `..`, and no configured path holds one.
        data_folders.push(given.components().collect());
        data_folders.dedup();

        let connection = open_database(&real.join(DATABASE_FILE)).map_err(not_writable)?;

        Ok(Self {
            database: Mutex::new(Database {
                connection,
                ids: IdGenerator::default(),
            }),
            live: ArcSwapOption::empty(),
            data_folders,
            reservations: Mutex::default(),
            relied_on: Mutex::default(),
        })
    }

    /// The data folder, without symbolic link.
    pub fn data_folder(&self) -> &Path {
        &self.data_folders[0]
    }

    pub fn data_folders(&self) -> &[PathBuf] {
        &self.data_folders
    }

    /// The revision with the highest number, reloaded when another process added one.
    pub fn active(&self) -> Result<Option<Arc<Revision>>, Error> {
        let database = self.database();
        let number = highest_number(&database.connection)?;
        let live = self.live.load_full();
        if live.as_ref().map(|revision| revision.number) == number {
            return Ok(live);
        }
        let revision = self.read_active(&database.connection)?.map(Arc::new);
        self.live.store(revision.clone());
        Ok(revision)
    }

    /// Adds a configuration as the new active revision, with its journal event.
    ///
    /// `base` is the number of the revision the change started from, 0 when there
    /// was none; `None` skips the check against a newer one. One that deletes earlier than
    /// the active one is refused until a person confirmed it: see `activate_confirmed`.
    pub fn activate_revision(
        &self,
        text: &str,
        source: Source,
        base: Option<i64>,
        actor: &ConfigActor,
    ) -> Result<Activation, ActivationError> {
        self.activate(text, source, base, actor, false)
    }

    /// Does as `activate_revision`, for a person who read what the purges will delete.
    pub fn activate_confirmed(
        &self,
        text: &str,
        source: Source,
        base: Option<i64>,
        actor: &ConfigActor,
    ) -> Result<Activation, ActivationError> {
        self.activate(text, source, base, actor, true)
    }

    /// What a person has to confirm before this configuration becomes active, if anything.
    pub fn purge_warning(&self, config: &Config) -> Result<Option<PurgeWarning>, Error> {
        let database = self.database();
        let active = self.read_active(&database.connection)?;
        Ok(purge_warning(
            &database.connection,
            active.as_ref(),
            config,
        )?)
    }

    fn activate(
        &self,
        text: &str,
        source: Source,
        base: Option<i64>,
        actor: &ConfigActor,
        is_confirmed: bool,
    ) -> Result<Activation, ActivationError> {
        let config = config::parse_toml(text, &self.data_folders)
            .map_err(ActivationError::Refused)?
            .config;
        let toml = config::to_canonical_toml(&config);

        let mut database = self.database();
        let Database { connection, ids } = &mut *database;
        // Immediate: no other process may add a revision after the checks below.
        let transaction = write(connection)?;
        let active = highest_number(&transaction)?.unwrap_or(0);
        if let Some(base) = base
            && base != active
        {
            return Err(ActivationError::Refused(vec![stale(base, active)]));
        }
        let unchanged: bool = transaction.query_row(
            "SELECT EXISTS (SELECT 1 FROM config_revisions WHERE number = ?1 AND toml = ?2)",
            params![active, toml],
            |row| row.get(0),
        )?;
        if unchanged {
            return Ok(Activation::Unchanged { number: active });
        }

        let current = self.read_active(&transaction)?;
        let in_use = removed_in_use(
            &transaction,
            &self.reservations(),
            current.as_ref(),
            &config,
        )?;
        if !in_use.is_empty() {
            return Err(ActivationError::Refused(in_use));
        }
        if !is_confirmed
            && let Some(warning) = purge_warning(&transaction, current.as_ref(), &config)?
        {
            return Err(ActivationError::Unconfirmed(warning));
        }

        let revision = Revision {
            id: ids.next(&transaction)?,
            number: active + 1,
            toml,
            actor_id: actor.actor().id().to_owned(),
            created_at: now(),
            config: Ok(config),
        };
        add_revision(&transaction, ids, &revision, source, actor.actor())?;
        if let Ok(config) = &revision.config {
            let at = &revision.created_at;
            late::follow_config(&transaction, ids, at, actor.actor(), config)?;
            if !config.snapshot.enabled {
                let kind = IncidentKind::SnapshotFailed;
                incidents::close_about_itself(&transaction, ids, at, actor.actor(), kind)?;
            }
            if config.retention().is_none() {
                let kind = IncidentKind::PurgeFailed;
                incidents::close_about_itself(&transaction, ids, at, actor.actor(), kind)?;
            }
            // Without a mail server nothing can leave, and nothing waits for the next one.
            if config.smtp.is_none() {
                mail::drop_waiting(&transaction)?;
            } else if !config.alerts.arrival {
                mail::drop_arrival(&transaction)?;
            }
            // No digest for a time before its days or its time were chosen, or before
            // there was a mail server.
            let former = current.as_ref().and_then(|it| it.config.as_ref().ok());
            let keeps_digest = former.is_some_and(|former| {
                let days_and_time = |it: &Config| {
                    let alerts = &it.alerts;
                    (alerts.digest_days.clone(), alerts.digest_at.clone())
                };
                former.smtp.is_some() && days_and_time(former) == days_and_time(config)
            });
            if config.smtp.is_some() && !keeps_digest {
                mail::drop_digest(&transaction)?;
            }
        }
        transaction.commit()?;
        tracing::info!(
            revision_id = revision.id,
            number = revision.number,
            source = source.as_str(),
            "configuration revision activated"
        );

        let number = revision.number;
        self.live.store(Some(Arc::new(revision)));
        Ok(Activation::Added { number })
    }

    fn database(&self) -> MutexGuard<'_, Database> {
        // A panic leaves the connection usable: its transaction was rolled back.
        self.database.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn read_active(&self, connection: &Connection) -> rusqlite::Result<Option<Revision>> {
        let revision = connection
            .query_row(
                "SELECT id, number, toml, actor_id, created_at FROM config_revisions
                 ORDER BY number DESC LIMIT 1",
                [],
                |row| {
                    Ok(Revision {
                        id: row.get(0)?,
                        number: row.get(1)?,
                        toml: row.get(2)?,
                        actor_id: row.get(3)?,
                        created_at: row.get(4)?,
                        config: Err(Vec::new()),
                    })
                },
            )
            .optional()?;
        Ok(revision.map(|mut revision| {
            revision.config = config::parse_toml(&revision.toml, &self.data_folders)
                .map(|checked| checked.config)
                .inspect_err(|findings| {
                    tracing::warn!(
                        number = revision.number,
                        errors = findings.len(),
                        "the active configuration revision is invalid"
                    );
                });
            revision
        }))
    }
}

fn purge_warning(
    connection: &Connection,
    active: Option<&Revision>,
    config: &Config,
) -> rusqlite::Result<Option<PurgeWarning>> {
    let former = active.and_then(Revision::retention);
    let Some(retention) = config.retention().filter(|it| it.is_shorter(former)) else {
        return Ok(None);
    };
    let tomorrow = clock() + SignedDuration::from_hours(24);
    let next_night = config.snapshot.last_night(tomorrow, &TimeZone::system());
    let next_night = next_night.unwrap_or(tomorrow);
    Ok(Some(PurgeWarning {
        originals: retention::count_due(connection, &retention, next_night)?,
        retention,
        is_on: former.is_some(),
    }))
}

/// The refusal of a change that started from revision `base` when `active` is newer.
pub fn stale(base: i64, active: i64) -> Finding {
    let (base, active) = (base.to_string(), active.to_string());
    let args = [("base", base.as_str()), ("active", active.as_str())];
    Finding::new(Code::RevisionStale, "", None, &args)
}

fn open_database(path: &Path) -> Result<Connection, Error> {
    let mut connection = Connection::open(path)?;
    connection.busy_timeout(BUSY_TIMEOUT)?;
    connection.execute_batch(
        "PRAGMA journal_mode = WAL;
         PRAGMA foreign_keys = OFF;
         PRAGMA synchronous = FULL;",
    )?;
    migrations::run(&mut connection)?;
    // Only now: within a transaction the setting has no effect, and a migration drops tables.
    connection.execute_batch("PRAGMA foreign_keys = ON")?;
    Ok(connection)
}

/// Tells a folder or file without write access from a damaged or busy database.
fn not_writable(error: Error) -> Error {
    match &error {
        Error::Database(cause)
            if matches!(
                cause.sqlite_error_code(),
                Some(ErrorCode::CannotOpen | ErrorCode::ReadOnly)
            ) =>
        {
            Error::Folder(io::ErrorKind::PermissionDenied)
        }
        _ => error,
    }
}

/// Begins a transaction that writes. Immediate: no other process may write between
/// what it reads and what it writes.
fn write(connection: &mut Connection) -> rusqlite::Result<Transaction<'_>> {
    connection.transaction_with_behavior(TransactionBehavior::Immediate)
}

fn highest_number(connection: &Connection) -> rusqlite::Result<Option<i64>> {
    connection.query_row("SELECT MAX(number) FROM config_revisions", [], |row| {
        row.get(0)
    })
}

/// Writes the revision and its event.
fn add_revision(
    transaction: &Transaction,
    ids: &mut IdGenerator,
    revision: &Revision,
    source: Source,
    actor: &Actor,
) -> rusqlite::Result<()> {
    transaction.execute(
        "INSERT INTO config_revisions
             (id, number, schema, toml, source, actor_kind, actor_id, created_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
        params![
            revision.id,
            revision.number,
            config::SCHEMA,
            revision.toml,
            source.as_str(),
            actor.kind().as_str(),
            actor.id(),
            revision.created_at,
        ],
    )?;
    let event = Event {
        kind: "revision.activated",
        document_id: None,
        routing_id: None,
        revision_id: Some(&revision.id),
        data: json!({
            "number": revision.number,
            "source": source.as_str(),
            "schema": config::SCHEMA,
        }),
    };
    journal::record(transaction, ids, &revision.created_at, actor, &event)?;
    Ok(())
}

/// The current time as stored: UTC, with exactly three decimals, so that text
/// order is time order.
fn now() -> String {
    stored_time(clock())
}

/// The clock of the system; a test moves it.
#[cfg(not(test))]
fn clock() -> Timestamp {
    Timestamp::now()
}

#[cfg(test)]
use tests::clock;

fn stored_time(time: Timestamp) -> String {
    format!("{time:.3}")
}

#[cfg(test)]
pub mod tests;
