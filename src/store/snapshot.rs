//! What a snapshot needs of the database: its copy, its place in the journal, and the
//! hold of the documents when Pointsman starts on such a copy.

use std::path::Path;

use jiff::Timestamp;
use rusqlite::{Connection, OpenFlags, OptionalExtension, params};
use serde_json::{Value, json};

use super::documents::RESTORED;
use super::incidents::{self, IncidentKind, Subject};
use super::journal::{Event, record};
use super::mail;
use super::{DATABASE_FILE, Database, Error, Store, now, stored_time, write};
use crate::auth::Actor;

/// Key of `meta` that only the copy in a snapshot holds: the time of the snapshot.
const MARK: &str = "restored_mark";

pub(super) const WRITTEN: &str = "snapshot.written";
pub(super) const FAILED: &str = "snapshot.failed";

/// The file of a document, as the database knows it.
#[derive(Debug)]
pub struct StoredFile {
    /// Also the id of the document.
    pub name: String,
    pub size: u64,
}

/// Why there is no new snapshot.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SnapshotFailure {
    LowSpace,
    IoError,
    /// The file of a document is not there, or has another size.
    DocumentMissing,
    Other,
}

impl SnapshotFailure {
    pub const ALL: [Self; 4] = [
        Self::LowSpace,
        Self::IoError,
        Self::DocumentMissing,
        Self::Other,
    ];

    /// As the journal writes it.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::LowSpace => "low_space",
            Self::IoError => "io_error",
            Self::DocumentMissing => "document_missing",
            Self::Other => "other",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SnapshotOutcome {
    Written { documents: u64, seconds: u64 },
    Failed(SnapshotFailure),
}

/// What the journal tells about the snapshots.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SnapshotHistory {
    pub last_ok: Option<Timestamp>,
    /// Why the last attempt failed, if it did.
    pub failure: Option<SnapshotFailure>,
    /// The first event of the journal, which no purge deletes.
    pub beginning: Option<Timestamp>,
}

impl Store {
    /// Writes a consistent copy of the database to a new file, marks it with this time,
    /// and returns the document files it refers to. The copy holds everything, also the
    /// password of the mail server, so that a restore needs nothing more. Other work on the database goes on
    /// meanwhile. The copy is a single file, not yet synced.
    pub fn copy_database(&self, target: &Path, at: Timestamp) -> Result<Vec<StoredFile>, Error> {
        let source = Connection::open_with_flags(
            self.data_folder().join(DATABASE_FILE),
            OpenFlags::SQLITE_OPEN_READ_WRITE | OpenFlags::SQLITE_OPEN_NO_MUTEX,
        )?;
        source.busy_timeout(super::BUSY_TIMEOUT)?;
        // As bytes the path would be a blob, which SQLite refuses as a file name.
        let name = target
            .to_str()
            .ok_or(Error::Folder(std::io::ErrorKind::InvalidFilename))?;
        source.execute("VACUUM INTO ?1", [name])?;
        drop(source);

        let copy = Connection::open_with_flags(target, OpenFlags::SQLITE_OPEN_READ_WRITE)?;
        // Not WAL: no second file may be needed to read the copy.
        copy.execute_batch("PRAGMA journal_mode = DELETE")?;
        copy.execute(
            "INSERT OR REPLACE INTO meta (key, value) VALUES (?1, ?2)",
            [MARK, &stored_time(at)],
        )?;
        let mut statement =
            copy.prepare("SELECT id, size FROM documents WHERE state <> 'expired' ORDER BY id")?;
        let files = statement
            .query_map([], |row| {
                Ok(StoredFile {
                    name: row.get(0)?,
                    size: row.get::<_, i64>(1)?.unsigned_abs(),
                })
            })?
            .collect::<Result<_, _>>()?;
        Ok(files)
    }

    /// Writes the end of a snapshot to the journal. A failure opens an incident while
    /// snapshots are on, and the next success closes it.
    pub fn record_snapshot(&self, outcome: SnapshotOutcome, at: Timestamp) -> Result<(), Error> {
        let (kind, data) = match outcome {
            SnapshotOutcome::Written { documents, seconds } => {
                (WRITTEN, json!({"documents": documents, "seconds": seconds}))
            }
            SnapshotOutcome::Failed(failure) => (FAILED, json!({"reason": failure.as_str()})),
        };
        let mut database = self.database();
        let Database { connection, ids } = &mut *database;
        let transaction = write(connection)?;
        let event = Event {
            kind,
            document_id: None,
            routing_id: None,
            revision_id: None,
            data,
        };
        let (at, actor) = (stored_time(at), Actor::jobs());
        record(&transaction, ids, &at, &actor, &event)?;
        match outcome {
            SnapshotOutcome::Written { .. } => {
                let kind = IncidentKind::SnapshotFailed;
                incidents::close_about_itself(&transaction, ids, &at, &actor, kind)?;
            }
            SnapshotOutcome::Failed(_) => {
                // They may have been turned off meanwhile.
                let active = self.read_active(&transaction)?;
                if active.is_some_and(|revision| revision.settings().1.enabled) {
                    let (kind, itself) = (IncidentKind::SnapshotFailed, Subject::default());
                    incidents::open(&transaction, ids, &at, &actor, kind, &itself)?;
                }
            }
        }
        transaction.commit()?;
        Ok(())
    }

    pub fn snapshot_history(&self) -> Result<SnapshotHistory, Error> {
        let database = self.database();
        let mut last = database.connection.prepare_cached(
            "SELECT id, at, json_extract(data, '$.reason') FROM journal_events
             WHERE kind = ?1 ORDER BY id DESC LIMIT 1",
        )?;
        let mut last = |kind| {
            last.query_row([kind], |row| {
                let (id, at): (String, String) = (row.get(0)?, row.get(1)?);
                Ok((id, at, row.get::<_, Option<String>>(2)?))
            })
            .optional()
        };
        let (written, failed) = (last(WRITTEN)?, last(FAILED)?);
        let beginning: Option<String> = database
            .connection
            .query_row(
                "SELECT at FROM journal_events ORDER BY id LIMIT 1",
                [],
                |row| row.get(0),
            )
            .optional()?;
        let is_later = |id: &String| written.as_ref().is_none_or(|(written, ..)| id > written);
        Ok(SnapshotHistory {
            failure: failed.filter(|(id, ..)| is_later(id)).map(|(.., reason)| {
                SnapshotFailure::ALL
                    .into_iter()
                    .find(|failure| Some(failure.as_str()) == reason.as_deref())
                    .unwrap_or(SnapshotFailure::Other)
            }),
            last_ok: written.and_then(|(_, at, _)| at.parse().ok()),
            beginning: beginning.and_then(|at| at.parse().ok()),
        })
    }

    /// When the database is the copy of a snapshot, holds every document that waits to
    /// be routed, since it may have been routed after the snapshot, and removes the
    /// mark. Returns how many it held, or `None` on any other database.
    pub fn hold_after_restore(&self) -> Result<Option<u64>, Error> {
        let mut database = self.database();
        let Database { connection, ids } = &mut *database;
        let transaction = write(connection)?;
        let mark: Option<String> = transaction
            .query_row("SELECT value FROM meta WHERE key = ?1", [MARK], |row| {
                row.get(0)
            })
            .optional()?;
        let Some(snapshot_at) = mark else {
            return Ok(None);
        };
        let at = now();
        let actor = Actor::startup();
        let queued: Vec<String> = transaction
            .prepare("SELECT id FROM documents WHERE state = 'queued' ORDER BY taken_at, id")?
            .query_map([], |row| row.get(0))?
            .collect::<Result<_, _>>()?;
        let mut event = |kind, document_id, data: Value| {
            let event = Event {
                kind,
                document_id,
                routing_id: None,
                revision_id: None,
                data,
            };
            record(&transaction, ids, &at, &actor, &event)
        };
        for id in &queued {
            transaction.execute(
                "UPDATE documents SET state = 'held', held_reason = ?2, state_changed_at = ?3
                 WHERE id = ?1",
                params![id, RESTORED, at],
            )?;
            event("document.held", Some(id), json!({"reason": RESTORED}))?;
        }
        let held = queued.len() as u64;
        event(
            "system.restored",
            None,
            json!({"snapshot_at": snapshot_at, "held": held}),
        )?;
        // The emails that waited at the time of the snapshot may have left since.
        mail::drop_waiting(&transaction, &at)?;
        transaction.execute("DELETE FROM meta WHERE key = ?1", [MARK])?;
        transaction.commit()?;
        tracing::info!(held, "started from a snapshot");
        Ok(Some(held))
    }
}

/// Reads a whole copy again, and fails unless it is sound and marked.
pub fn check_copy(path: &Path) -> Result<(), Error> {
    let copy = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
    let sound: String = copy.query_row("PRAGMA integrity_check(1)", [], |row| row.get(0))?;
    let orphans = copy
        .query_row("PRAGMA foreign_key_check", [], |_| Ok(()))
        .optional()?;
    let marked: bool = copy.query_row(
        "SELECT EXISTS (SELECT 1 FROM meta WHERE key = ?1)",
        [MARK],
        |row| row.get(0),
    )?;
    if sound == "ok" && orphans.is_none() && marked {
        Ok(())
    } else {
        Err(Error::DamagedCopy)
    }
}
