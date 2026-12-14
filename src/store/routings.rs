//! The routings, their steps, and the copies at the destinations.
//!
//! Every change of a state commits here, with its journal event. What is about to
//! happen at a destination is written first, so that a stop at any point leaves
//! enough to tell what happened.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::{Path, PathBuf};
use std::sync::PoisonError;

use jiff::Timestamp;
use rusqlite::{Connection, OptionalExtension, Row, Transaction, params};
use serde_json::{Value, json};

use super::documents::is_sent;
use super::ids::IdGenerator;
use super::incidents::{self, IncidentKind, Subject};
use super::journal::{Event, record};
use super::retention;
use super::{Database, Error, Store, now, write};
use crate::auth::{Actor, PersonActor};
use crate::config::{Action, Config, Consumer, Entry};

/// Longest triage time that is counted, in seconds.
const LONGEST_TRIAGE: i64 = 3600;

/// Why nothing was copied: a destination is not ready.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    Missing,
    MarkerMissing,
    NotADirectory,
    NotWritable,
    StagingUnusable,
}

impl Refusal {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Missing => "missing",
            Self::MarkerMissing => "marker_missing",
            Self::NotADirectory => "not_a_directory",
            Self::NotWritable => "not_writable",
            Self::StagingUnusable => "staging_unusable",
        }
    }
}

/// Why a routing that began did not end.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Failure {
    IoError,
    VerifyMismatch,
    Timeout,
    NameTaken,
    NameExhausted,
    PublishUnsupported,
    SourceUnreadable,
}

impl Failure {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::IoError => "io_error",
            Self::VerifyMismatch => "verify_mismatch",
            Self::Timeout => "timeout",
            Self::NameTaken => "name_taken",
            Self::NameExhausted => "name_exhausted",
            Self::PublishUnsupported => "publish_unsupported",
            Self::SourceUnreadable => "source_unreadable",
        }
    }
}

/// Why no routing began. Nothing was written.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NotStarted {
    /// The document is routed, or being routed.
    NotQueued,
    /// Somebody else has it open.
    Claimed,
    /// The entry does not exist in the queue of the document any more.
    EntryGone,
    ConfigInvalid,
    HoldUnconfirmed,
    /// The route leaves out destinations that have a copy, and the person did not say
    /// what becomes of each.
    CopyUndecided,
    /// Whether these destinations received their copy earlier cannot be told yet.
    Uncertain(Vec<String>),
}

/// What becomes of a delivered copy that the chosen route leaves out.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CopyChoice {
    Leave,
    Remove,
}

/// What the person confirmed with the choice of an entry.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Decisions {
    pub confirm_hold: bool,
    /// By the id of the copy.
    pub copies: BTreeMap<String, CopyChoice>,
}

/// The choice of an entry for a document.
pub struct Choice<'a> {
    /// The id that `reserve_routing` gave.
    pub routing_id: &'a str,
    pub document_id: &'a str,
    pub entry_id: &'a str,
    pub decisions: &'a Decisions,
    pub person: &'a PersonActor,
    /// When the person chose, which may be before the routing gets its turn.
    pub chosen_at: Timestamp,
}

#[derive(Debug)]
pub enum Beginning {
    Begun(Begun),
    NotStarted(NotStarted),
    /// Another revision became active meanwhile.
    RevisionChanged,
}

/// A routing that is recorded as running.
#[derive(Debug)]
pub struct Begun {
    pub id: String,
    pub document_id: String,
    pub original_name: String,
    pub fingerprint: String,
    /// The copies of the route, in its order.
    pub steps: Vec<Step>,
    /// The delivered copies of the skipped steps.
    pub skipped: Vec<Delivered>,
    /// The copies that the route leaves out and the person wants removed.
    pub to_remove: Vec<Delivered>,
    /// The ids of those that stay, or that are no longer there as they were delivered.
    pub to_leave: Vec<String>,
}

macro_rules! states {
    ($(#[$doc:meta])* $name:ident { $($(#[$note:meta])* $state:ident $text:literal,)+ }) => {
        $(#[$doc])*
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum $name { $($(#[$note])* $state,)+ }

        impl $name {
            pub fn as_str(self) -> &'static str {
                match self { $(Self::$state => $text,)+ }
            }
        }

        impl rusqlite::types::FromSql for $name {
            fn column_result(value: rusqlite::types::ValueRef) -> rusqlite::types::FromSqlResult<Self> {
                match value.as_str()? {
                    $($text => Ok(Self::$state),)+
                    _ => Err(rusqlite::types::FromSqlError::InvalidType),
                }
            }
        }
    };
}
pub(super) use states;

states!(RoutingState {
    Running "running",
    Done "done",
    Failed "failed",
    Refused "refused",
    Incomplete "incomplete",
    Undone "undone",
});

states!(StepState {
    Planned "planned",
    Staged "staged",
    Publishing "publishing",
    Published "published",
    AlreadyPresent "already_present",
    Skipped "skipped",
    Failed "failed",
    Uncertain "uncertain",
    NotPublished "not_published",
    /// Its copy is being deleted.
    Removing "removing",
});

states!(CopyState {
    Present "present",
    Removed "removed",
    Gone "gone",
    Changed "changed",
    Left "left",
});

/// A copy to one destination, as planned when the routing began.
#[derive(Clone, Debug)]
pub struct Step {
    /// Names the unfinished file.
    pub id: String,
    pub routing_id: String,
    pub position: i64,
    /// Place in the order of publishing; a skipped step has none.
    pub rank: Option<i64>,
    pub destination_id: String,
    pub folder: String,
    /// Folder of the temporary files, while one may be left.
    pub staging: Option<String>,
    /// The name being given, or given, at the destination.
    pub final_name: Option<String>,
    pub state: StepState,
}

const STEP: &str = "steps.id, steps.routing_id, position, publish_rank, steps.destination_id,
    steps.destination_path, staging_path, steps.final_name, steps.state";

impl Step {
    fn read(row: &Row) -> rusqlite::Result<Self> {
        Ok(Self {
            id: row.get(0)?,
            routing_id: row.get(1)?,
            position: row.get(2)?,
            rank: row.get(3)?,
            destination_id: row.get(4)?,
            folder: row.get(5)?,
            staging: row.get(6)?,
            final_name: row.get(7)?,
            state: row.get(8)?,
        })
    }

    /// The unfinished file.
    pub fn part(&self) -> PathBuf {
        self.staging_folder()
            .join(format!(".pointsman-{}.part", self.id))
    }

    /// Where the unfinished file goes before it is deleted. Its presence says that the
    /// step published nothing, even when Pointsman stops before it writes so.
    pub fn void(&self) -> PathBuf {
        self.staging_folder()
            .join(format!(".pointsman-{}.void.part", self.id))
    }

    pub fn staging_folder(&self) -> &Path {
        Path::new(self.staging.as_ref().unwrap_or(&self.folder))
    }

    pub fn final_path(&self) -> Option<PathBuf> {
        Some(Path::new(&self.folder).join(self.final_name.as_ref()?))
    }

    /// Every temporary file that this step may have left.
    pub fn leftovers(&self) -> [PathBuf; 3] {
        let withdrawn = withdrawn(self.staging_folder(), &self.id);
        [self.part(), self.void(), withdrawn]
    }
}

/// Where the file of a copy goes before it is deleted.
pub fn withdrawn(staging: &Path, step_id: &str) -> PathBuf {
    staging.join(format!(".pointsman-{step_id}.removed.part"))
}

/// A file that a destination received for a document, or already had.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Delivered {
    pub id: String,
    pub step_id: String,
    /// The routing that made or found it.
    pub routing_id: String,
    pub destination_id: String,
    pub folder: String,
    pub final_name: String,
    /// It was there before Pointsman, which never deletes it.
    pub already_present: bool,
    pub state: CopyState,
    /// As the destination was described when it received the copy.
    pub consumer: String,
    /// Whether somebody was told to correct its records, settled or not: nobody is asked
    /// about it again.
    pub is_reported: bool,
}

pub(super) const COPY: &str = "copies.id, step_id, copies.destination_id, copies.destination_path,
    copies.final_name, already_present, copies.state,
    (SELECT consumer FROM steps WHERE steps.id = step_id),
    EXISTS (SELECT 1 FROM incidents WHERE incidents.copy_id = copies.id
        AND incidents.kind = 'correction_needed'), copies.routing_id";

impl Delivered {
    pub(super) fn read(row: &Row) -> rusqlite::Result<Self> {
        Ok(Self {
            id: row.get(0)?,
            step_id: row.get(1)?,
            destination_id: row.get(2)?,
            folder: row.get(3)?,
            final_name: row.get(4)?,
            already_present: row.get(5)?,
            state: row.get(6)?,
            consumer: row.get::<_, Option<String>>(7)?.unwrap_or_default(),
            is_reported: row.get(8)?,
            routing_id: row.get(9)?,
        })
    }

    pub fn path(&self) -> PathBuf {
        Path::new(&self.folder).join(&self.final_name)
    }
}

/// What a look at a destination told about a step that was cut short.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Settled {
    NotPublished,
    /// The file was published, and its copy is now in this state.
    Published(CopyState),
    /// The deletion of its copy did not happen.
    Kept,
    /// The copy was deleted.
    Removed,
    /// The destination did not tell.
    Unknown,
}

/// Why a copy of a failed routing stays at its destination.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kept {
    NotAllowed,
    Missing,
    Changed,
    IoError,
}

impl Kept {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::NotAllowed => "not_allowed",
            Self::Missing => "missing",
            Self::Changed => "changed",
            Self::IoError => "io_error",
        }
    }
}

/// How a routing failed.
#[derive(Debug)]
pub struct Failed {
    /// The step that failed; none when a destination did not answer the check, or when a
    /// copy of another route could not be removed.
    pub step: Option<Step>,
    pub destination_id: String,
    /// The name that was taken, or that the copy to remove has.
    pub name: Option<String>,
    pub code: Failure,
    pub publishing: bool,
    pub removed: Vec<String>,
    pub kept: Vec<(Delivered, Kept)>,
    pub uncertain: Vec<String>,
}

pub enum End<'a> {
    Done {
        /// Ids of the copies that the route leaves out and that Pointsman did not remove.
        left: &'a [String],
    },
    Refused(&'a [(String, Refusal)]),
    Failed(&'a Failed),
}

/// What recovery found out about one routing.
pub struct Recovered {
    pub routing_id: String,
    pub document_id: String,
    pub settled: Vec<(Step, Settled)>,
    pub parts_removed: u64,
}

/// The choice that waits for its turn, for the check of a new revision.
pub(super) struct Reserved {
    pub entry_id: String,
    pub destinations: Vec<String>,
}

/// The waiting or running choices, by document.
pub(super) type Reservations = HashMap<String, Reserved>;

/// The destinations that a route copies to, in its order.
pub fn destinations(entry: &Entry) -> impl Iterator<Item = &str> {
    entry.route.iter().filter_map(|action| match action {
        Action::Copy(id) => Some(id.as_str()),
        Action::Release => None,
    })
}

/// The entry of this id, when it belongs to this queue.
pub fn entry_of<'c>(config: &'c Config, queue_id: &str, entry_id: &str) -> Option<&'c Entry> {
    config
        .entries
        .iter()
        .find(|entry| entry.id == entry_id && entry.queue == queue_id)
}

/// What the checks before a routing read.
struct Plan<'c> {
    entry: &'c Entry,
    queue_id: String,
    original_name: String,
    fingerprint: String,
    held_reason: Option<String>,
    delivered: Vec<Delivered>,
}

impl Store {
    /// Reserves the id of a routing that waits its turn, and protects its entry and its
    /// destinations from a new revision until `release_routing`.
    pub fn reserve_routing(&self, document_id: &str, entry: &Entry) -> Result<String, Error> {
        let mut database = self.database();
        let Database { connection, ids } = &mut *database;
        let transaction = write(connection)?;
        let id = ids.next(&transaction)?;
        let reserved = Reserved {
            entry_id: entry.id.clone(),
            destinations: destinations(entry).map(str::to_owned).collect(),
        };
        self.reservations().insert(document_id.to_owned(), reserved);
        Ok(id)
    }

    pub fn release_routing(&self, document_id: &str) {
        self.reservations().remove(document_id);
    }

    pub(super) fn reservations(&self) -> std::sync::MutexGuard<'_, Reservations> {
        self.reservations
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }

    /// Why this choice cannot begin as it is, if it cannot. Writes nothing.
    pub fn check_choice(
        &self,
        document_id: &str,
        entry_id: &str,
        decisions: &Decisions,
        actor: &Actor,
        config: &Config,
    ) -> Result<Option<NotStarted>, Error> {
        let database = self.database();
        let connection = &database.connection;
        let plan = plan(connection, document_id, entry_id, decisions, actor, config)?;
        Ok(plan.err())
    }

    /// Records a routing and its steps before anything happens, confirms the hold of
    /// the document when the person did, and counts the triage time.
    pub fn begin_routing(
        &self,
        choice: &Choice,
        revision: i64,
        config: &Config,
    ) -> Result<Beginning, Error> {
        let mut database = self.database();
        let Database { connection, ids } = &mut *database;
        let transaction = write(connection)?;
        let Some(revision_id) = revision_id(&transaction, revision)? else {
            return Ok(Beginning::RevisionChanged);
        };
        let actor = choice.person.actor();
        let plan = match plan(
            &transaction,
            choice.document_id,
            choice.entry_id,
            choice.decisions,
            actor,
            config,
        )? {
            Ok(plan) => plan,
            Err(reason) => return Ok(Beginning::NotStarted(reason)),
        };
        let at = now();
        if let Some(reason) = &plan.held_reason {
            confirm_hold(
                &transaction,
                ids,
                &at,
                choice.document_id,
                reason,
                choice.person,
            )?;
        }

        one(transaction.execute(
            "INSERT INTO routings (id, document_id, revision_id, queue_id, entry_id, entry_label,
                 state, actor_kind, actor_id, started_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, 'running', ?7, ?8, ?9)",
            params![
                choice.routing_id,
                choice.document_id,
                revision_id,
                plan.queue_id,
                plan.entry.id,
                plan.entry.label,
                actor.kind().as_str(),
                actor.id(),
                at,
            ],
        )?)?;
        let (steps, skipped) = add_steps(&transaction, ids, choice.routing_id, &plan, config)?;
        set_document(&transaction, choice.document_id, "queued", "routing", &at)?;
        count_triage(&transaction, choice, &at)?;
        let skipped_ids: Vec<&str> = skipped
            .iter()
            .map(|copy| copy.destination_id.as_str())
            .collect();
        let event = Event {
            kind: "routing.started",
            document_id: Some(choice.document_id),
            routing_id: Some(choice.routing_id),
            revision_id: Some(&revision_id),
            data: json!({
                "queue_id": plan.queue_id,
                "entry_id": plan.entry.id,
                "entry_label": plan.entry.label,
                "skipped": skipped_ids,
            }),
        };
        record(&transaction, ids, &at, actor, &event)?;
        transaction.commit()?;

        let covered: BTreeSet<&str> = destinations(plan.entry).collect();
        let (mut to_remove, mut to_leave) = (Vec::new(), Vec::new());
        for copy in plan.delivered {
            if covered.contains(copy.destination_id.as_str()) {
                continue;
            }
            let is_there = matches!(copy.state, CopyState::Present | CopyState::Left);
            match choice.decisions.copies.get(&copy.id) {
                Some(CopyChoice::Remove) if is_there => to_remove.push(copy),
                _ => to_leave.push(copy.id),
            }
        }
        Ok(Beginning::Begun(Begun {
            id: choice.routing_id.to_owned(),
            document_id: choice.document_id.to_owned(),
            original_name: plan.original_name,
            fingerprint: plan.fingerprint,
            steps,
            skipped,
            to_remove,
            to_leave,
        }))
    }

    /// The file of a step is written and verified, under its temporary name.
    pub fn stage_step(&self, step_id: &str) -> Result<(), Error> {
        let database = self.database();
        one(database.connection.execute(
            "UPDATE steps SET state = 'staged' WHERE id = ?1 AND state = 'planned'",
            [step_id],
        )?)?;
        Ok(())
    }

    /// Writes the name that a step is about to give, before it gives it.
    pub fn begin_publish(&self, step_id: &str, final_name: &str) -> Result<(), Error> {
        let database = self.database();
        one(database.connection.execute(
            "UPDATE steps SET state = 'publishing', final_name = ?2
             WHERE id = ?1 AND state IN ('staged', 'publishing')",
            [step_id, final_name],
        )?)?;
        Ok(())
    }

    /// Records that the publish of a step did not happen, before the files that prove it
    /// are deleted.
    pub fn fail_publish(&self, step_id: &str, code: Failure) -> Result<(), Error> {
        self.database().connection.execute(
            "UPDATE steps SET state = 'failed', reason = ?2, ended_at = ?3
             WHERE id = ?1 AND state = 'publishing'",
            [step_id, code.as_str(), &now()],
        )?;
        Ok(())
    }

    /// Records the copy of a step that has its name, or found the same file under it.
    pub fn finish_publish(&self, step: &Step, already_present: bool) -> Result<Delivered, Error> {
        let mut database = self.database();
        let Database { connection, ids } = &mut *database;
        let transaction = write(connection)?;
        let state = if already_present {
            StepState::AlreadyPresent
        } else {
            StepState::Published
        };
        let at = now();
        let copy = publish(&transaction, ids, step, state, CopyState::Present, &at)?;
        transaction.commit()?;
        Ok(copy)
    }

    /// Ends a routing: the document is routed, or goes back to its queue.
    pub fn end_routing(&self, routing: &Begun, end: &End, actor: &Actor) -> Result<(), Error> {
        let mut database = self.database();
        let Database { connection, ids } = &mut *database;
        let transaction = write(connection)?;
        let at = now();
        let (state, reason, destination) = match end {
            End::Done { .. } => (RoutingState::Done, None, None),
            End::Refused(reasons) => {
                // No temporary file was made.
                transaction.execute(
                    "UPDATE steps SET staging_path = NULL WHERE routing_id = ?1",
                    [&routing.id],
                )?;
                let first = reasons.first();
                (
                    RoutingState::Refused,
                    first.map(|(_, reason)| reason.as_str()),
                    first.map(|(destination, _)| destination.as_str()),
                )
            }
            End::Failed(failed) => (
                RoutingState::Failed,
                Some(failed.code.as_str()),
                (failed.code != Failure::SourceUnreadable)
                    .then_some(failed.destination_id.as_str()),
            ),
        };
        close(&transaction, &routing.id, state, reason, destination, &at)?;
        let (kind, data) = match end {
            End::Done { left } => {
                for id in *left {
                    leave_copy(&transaction, ids, &at, &routing.document_id, id, actor)?;
                }
                report_left(&transaction, ids, &at, routing, left, actor)?;
                for copy in &routing.skipped {
                    incidents::close_correction(&transaction, ids, &at, actor, &copy.id)?;
                    // One that a person left is wanted where it is again. A file that was
                    // there before stays decided: no other entry asks about it again.
                    transaction.execute(
                        "UPDATE copies SET state = 'present', state_changed_at = ?2
                         WHERE id = ?1 AND state = 'left' AND NOT already_present",
                        [&copy.id, &at],
                    )?;
                }
                transaction.execute(
                    "UPDATE steps SET state = 'done', ended_at = ?2
                     WHERE routing_id = ?1 AND action = 'release'",
                    [&routing.id, &at],
                )?;
                transaction.execute(
                    "DELETE FROM claims WHERE document_id = ?1",
                    [&routing.document_id],
                )?;
                ("routing.done", done_data(&transaction, routing)?)
            }
            End::Refused(reasons) => {
                let reasons: Vec<Value> = reasons
                    .iter()
                    .map(|(id, reason)| json!({"destination_id": id, "code": reason.as_str()}))
                    .collect();
                ("routing.refused", json!({"reasons": reasons}))
            }
            End::Failed(failed) => {
                fail_steps(&transaction, &routing.id, failed, &at)?;
                ("routing.failed", failed_data(failed))
            }
        };
        let next = if state == RoutingState::Done {
            "routed"
        } else {
            "queued"
        };
        set_document(&transaction, &routing.document_id, "routing", next, &at)?;
        if state == RoutingState::Done {
            retention::remember(&transaction, &routing.document_id, &at)?;
        }
        let event = Event {
            kind,
            document_id: Some(&routing.document_id),
            routing_id: Some(&routing.id),
            revision_id: None,
            data,
        };
        record(&transaction, ids, &at, actor, &event)?;
        let ended = (routing.document_id.as_str(), routing.id.as_str(), state);
        follow_routing(&transaction, ids, &at, actor, ended)?;
        transaction.commit()?;
        Ok(())
    }

    /// Writes that the file of a copy is about to be deleted, and the folder where it
    /// goes first, before it is.
    pub fn begin_removal(&self, copy: &Delivered, staging: &str) -> Result<(), Error> {
        let database = self.database();
        one(database.connection.execute(
            "UPDATE steps SET state = 'removing', staging_path = ?2
             WHERE id = ?1 AND state = 'published'",
            [&copy.step_id, staging],
        )?)?;
        Ok(())
    }

    /// The file of a copy was not deleted after all.
    pub fn cancel_removal(&self, copy: &Delivered) -> Result<(), Error> {
        let database = self.database();
        database.connection.execute(
            "UPDATE steps SET state = 'published', staging_path = NULL
             WHERE id = ?1 AND state = 'removing'",
            [&copy.step_id],
        )?;
        Ok(())
    }

    /// Records that Pointsman deleted the file of a copy.
    pub fn remove_copy(
        &self,
        copy: &Delivered,
        actor: &Actor,
        confirmed_by_person: bool,
    ) -> Result<(), Error> {
        self.change_copy(copy, CopyState::Removed, actor, confirmed_by_person)
    }

    /// Records that a delivered copy is no longer at its place, or changed there.
    pub fn set_copy_state(
        &self,
        copy: &Delivered,
        state: CopyState,
        actor: &Actor,
    ) -> Result<(), Error> {
        self.change_copy(copy, state, actor, false)
    }

    fn change_copy(
        &self,
        copy: &Delivered,
        state: CopyState,
        actor: &Actor,
        confirmed: bool,
    ) -> Result<(), Error> {
        let mut database = self.database();
        let Database { connection, ids } = &mut *database;
        let transaction = write(connection)?;
        change(&transaction, ids, &now(), copy, state, actor, confirmed)?;
        transaction.commit()?;
        Ok(())
    }

    /// The steps of a document whose end is not known: a publish or a deletion that
    /// did not answer, or that a stop cut short.
    pub fn unsettled_steps(&self, document_id: &str) -> Result<Vec<Step>, Error> {
        self.steps_where(
            "routing_id IN (SELECT id FROM routings WHERE document_id = ?1)
             AND steps.state IN ('uncertain', 'removing')",
            document_id,
        )
    }

    /// Writes what became of a step of a routing that ended earlier.
    pub fn settle_step(&self, step: &Step, settled: Settled, actor: &Actor) -> Result<(), Error> {
        let mut database = self.database();
        let Database { connection, ids } = &mut *database;
        let transaction = write(connection)?;
        let at = now();
        settle(&transaction, ids, &at, step, settled, actor)?;
        if let Some(state) = settled_state(settled) {
            let document_id: String = transaction.query_row(
                "SELECT document_id FROM routings WHERE id = ?1",
                [&step.routing_id],
                |row| row.get(0),
            )?;
            let event = Event {
                kind: "routing.settled",
                document_id: Some(&document_id),
                routing_id: Some(&step.routing_id),
                revision_id: None,
                data: json!({
                    "destination_id": step.destination_id,
                    "final_name": step.final_name,
                    "state": state,
                }),
            };
            record(&transaction, ids, &at, actor, &event)?;
        }
        transaction.commit()?;
        Ok(())
    }

    /// The routings that a stop cut short, as id and document, with their steps.
    pub fn running_routings(&self) -> Result<Vec<(String, String, Vec<Step>)>, Error> {
        let running: Vec<(String, String)> = self
            .database()
            .connection
            .prepare("SELECT id, document_id FROM routings WHERE state = 'running' ORDER BY id")?
            .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?
            .collect::<Result<_, _>>()?;
        running
            .into_iter()
            .map(|(id, document)| {
                let steps = self.steps_of(&id)?;
                Ok((id, document, steps))
            })
            .collect()
    }

    pub fn steps_of(&self, routing_id: &str) -> Result<Vec<Step>, Error> {
        self.steps_where("routing_id = ?1", routing_id)
    }

    pub fn step(&self, id: &str) -> Result<Option<Step>, Error> {
        Ok(self.steps_where("steps.id = ?1", id)?.pop())
    }

    /// The steps of ended routings that may have left a temporary file.
    pub fn leftover_parts(&self) -> Result<Vec<Step>, Error> {
        self.steps_where(
            "staging_path IS NOT NULL AND steps.state NOT IN ('uncertain', 'removing')
             AND routing_id IN (SELECT id FROM routings WHERE state <> ?1)",
            "running",
        )
    }

    /// The temporary files of a step are known to be gone.
    pub fn forget_part(&self, step_id: &str) -> Result<(), Error> {
        self.database().connection.execute(
            "UPDATE steps SET staging_path = NULL WHERE id = ?1",
            [step_id],
        )?;
        Ok(())
    }

    /// Ends a routing that a stop cut short: its document goes back to its queue, and
    /// nothing is resumed.
    pub fn recover_at_start(&self, recovered: &Recovered) -> Result<(), Error> {
        let mut database = self.database();
        let Database { connection, ids } = &mut *database;
        let transaction = write(connection)?;
        let at = now();
        let id = &recovered.routing_id;
        let mut probed = 0;
        let mut uncertain = Vec::new();
        for (step, settled) in &recovered.settled {
            if matches!(
                step.state,
                StepState::Publishing | StepState::Uncertain | StepState::Removing
            ) {
                probed += 1;
            }
            if step.state != StepState::Removing && *settled == Settled::Unknown {
                uncertain.push(step.destination_id.as_str());
            }
            settle(&transaction, ids, &at, step, *settled, &Actor::startup())?;
        }
        let incomplete = RoutingState::Incomplete;
        close(&transaction, id, incomplete, Some("restarted"), None, &at)?;
        set_document(
            &transaction,
            &recovered.document_id,
            "routing",
            "queued",
            &at,
        )?;
        let copies: Vec<Value> = transaction
            .prepare("SELECT destination_id, final_name, state FROM copies WHERE routing_id = ?1")?
            .query_map([id], |row| {
                Ok(json!({
                    "destination_id": row.get::<_, String>(0)?,
                    "final_name": row.get::<_, String>(1)?,
                    "state": row.get::<_, String>(2)?,
                }))
            })?
            .collect::<Result<_, _>>()?;
        let event = Event {
            kind: "routing.incomplete",
            document_id: Some(&recovered.document_id),
            routing_id: Some(id),
            revision_id: None,
            data: json!({
                "copies": copies,
                "parts_removed": recovered.parts_removed,
                "probed": probed,
                "uncertain": uncertain,
            }),
        };
        record(&transaction, ids, &at, &Actor::startup(), &event)?;
        let ended = (recovered.document_id.as_str(), id.as_str(), incomplete);
        follow_routing(&transaction, ids, &at, &Actor::startup(), ended)?;
        transaction.commit()?;
        Ok(())
    }

    /// The files that a document left at its destinations, and those that it had there.
    pub fn copies(&self, document_id: &str) -> Result<Vec<Delivered>, Error> {
        Ok(delivered(&self.database().connection, document_id)?)
    }

    /// Whether another document that was sent, or is being sent, counts on the same file
    /// as this copy: same folder, same name and same content.
    pub fn is_shared(&self, copy: &Delivered) -> Result<bool, Error> {
        let database = self.database();
        Ok(database.connection.query_row(
            concat!(
                "SELECT EXISTS (SELECT 1 FROM copies AS own
                 JOIN documents AS mine ON mine.id = own.document_id
                 JOIN documents AS theirs ON theirs.fingerprint = mine.fingerprint
                     AND theirs.id <> mine.id AND (theirs.state = 'routing' OR ",
                is_sent!("theirs"),
                ")
                 JOIN copies AS other ON other.document_id = theirs.id
                     AND other.state IN ('present', 'left')
                     AND other.destination_path = own.destination_path
                     AND other.final_name = own.final_name
                 WHERE own.id = ?1)"
            ),
            [&copy.id],
            |row| row.get(0),
        )?)
    }

    pub fn fingerprint(&self, document_id: &str) -> Result<String, Error> {
        let database = self.database();
        Ok(database.connection.query_row(
            "SELECT fingerprint FROM documents WHERE id = ?1",
            [document_id],
            |row| row.get(0),
        )?)
    }

    fn steps_where(&self, condition: &str, value: &str) -> Result<Vec<Step>, Error> {
        let database = self.database();
        let mut statement = database.connection.prepare_cached(&format!(
            "SELECT {STEP} FROM steps WHERE action = 'copy' AND {condition}
             ORDER BY routing_id, position"
        ))?;
        let steps = statement
            .query_map([value], Step::read)?
            .collect::<Result<_, _>>()?;
        Ok(steps)
    }
}

/// Fails when a change did not meet the state it expects.
pub(super) fn one(changed: usize) -> rusqlite::Result<()> {
    match changed {
        1 => Ok(()),
        _ => Err(rusqlite::Error::StatementChangedRows(changed)),
    }
}

/// The id of the revision with this number, while it is the active one.
pub(super) fn revision_id(
    transaction: &Transaction,
    number: i64,
) -> rusqlite::Result<Option<String>> {
    transaction
        .query_row(
            "SELECT id FROM config_revisions WHERE number = ?1
             AND number = (SELECT MAX(number) FROM config_revisions)",
            [number],
            |row| row.get(0),
        )
        .optional()
}

/// Everything that must hold before a routing begins.
fn plan<'c>(
    connection: &Connection,
    document_id: &str,
    entry_id: &str,
    decisions: &Decisions,
    actor: &Actor,
    config: &'c Config,
) -> rusqlite::Result<Result<Plan<'c>, NotStarted>> {
    let found = connection
        .query_row(
            "SELECT queue_id, original_name, fingerprint, state, held_reason,
                 EXISTS (SELECT 1 FROM claims WHERE document_id = documents.id
                     AND expires_at > ?2 AND (actor_kind, actor_id) <> (?3, ?4))
             FROM documents WHERE id = ?1",
            params![document_id, now(), actor.kind().as_str(), actor.id()],
            |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get(1)?,
                    row.get(2)?,
                    row.get::<_, String>(3)?,
                    row.get::<_, Option<String>>(4)?,
                    row.get::<_, bool>(5)?,
                ))
            },
        )
        .optional()?;
    let Some((queue_id, original_name, fingerprint, state, held_reason, claimed)) = found else {
        return Ok(Err(NotStarted::NotQueued));
    };
    if state != "queued" && state != "held" {
        return Ok(Err(NotStarted::NotQueued));
    }
    if claimed {
        return Ok(Err(NotStarted::Claimed));
    }
    // One that opens a queue since it was chosen has no route: it would send the document
    // nowhere.
    let entry = entry_of(config, &queue_id, entry_id).filter(|entry| entry.opens.is_none());
    let Some(entry) = entry else {
        return Ok(Err(NotStarted::EntryGone));
    };
    if held_reason.is_some() && !decisions.confirm_hold {
        return Ok(Err(NotStarted::HoldUnconfirmed));
    }
    let delivered = delivered(connection, document_id)?
        .into_iter()
        .filter(|copy| copy.state != CopyState::Removed)
        .collect::<Vec<_>>();
    let undecided =
        left_out(&delivered, entry).any(|copy| !decisions.copies.contains_key(&copy.id));
    if undecided {
        return Ok(Err(NotStarted::CopyUndecided));
    }
    Ok(Ok(Plan {
        entry,
        queue_id,
        original_name,
        fingerprint,
        held_reason,
        delivered,
    }))
}

/// The delivered copies that need a decision when this entry is chosen: its route has
/// no copy for their destination. One that a person left earlier is decided, and so is
/// one that an incident tells of.
pub fn left_out<'d>(
    delivered: &'d [Delivered],
    entry: &'d Entry,
) -> impl Iterator<Item = &'d Delivered> {
    delivered.iter().filter(|copy| {
        !copy.is_reported
            && !matches!(copy.state, CopyState::Removed | CopyState::Left)
            && destinations(entry).all(|id| id != copy.destination_id)
    })
}

/// The copies of a document, the first one first.
pub(super) fn delivered(
    connection: &Connection,
    document_id: &str,
) -> rusqlite::Result<Vec<Delivered>> {
    connection
        .prepare_cached(&format!(
            "SELECT {COPY} FROM copies WHERE document_id = ?1 ORDER BY published_at, id"
        ))?
        .query_map([document_id], Delivered::read)?
        .collect()
}

/// Releases a hold, which only a person may do.
fn confirm_hold(
    transaction: &Transaction,
    ids: &mut IdGenerator,
    at: &str,
    document_id: &str,
    reason: &str,
    person: &PersonActor,
) -> rusqlite::Result<()> {
    one(transaction.execute(
        "UPDATE documents SET state = 'queued', held_reason = NULL, state_changed_at = ?2
         WHERE id = ?1 AND state = 'held'",
        [document_id, at],
    )?)?;
    let event = Event {
        kind: "document.confirmed",
        document_id: Some(document_id),
        routing_id: None,
        revision_id: None,
        data: json!({"reason": reason}),
    };
    record(transaction, ids, at, person.actor(), &event)
}

/// Writes the steps of a route, and returns its copies, then the earlier ones that
/// replace some of them.
fn add_steps(
    transaction: &Transaction,
    ids: &mut IdGenerator,
    routing_id: &str,
    plan: &Plan,
    config: &Config,
) -> rusqlite::Result<(Vec<Step>, Vec<Delivered>)> {
    let mut steps = Vec::new();
    let mut skipped = Vec::new();
    for (position, action) in (0..).zip(&plan.entry.route) {
        let Action::Copy(id) = action else {
            transaction.execute(
                "INSERT INTO steps (id, routing_id, position, action, state)
                 VALUES (?1, ?2, ?3, 'release', 'planned')",
                params![ids.next(transaction)?, routing_id, position],
            )?;
            continue;
        };
        // The validator lets no route name an unknown destination.
        let destination = config
            .destinations
            .iter()
            .find(|destination| destination.id == *id)
            .ok_or(rusqlite::Error::QueryReturnedNoRows)?;
        let earlier = plan
            .delivered
            .iter()
            .find(|copy| copy.destination_id == *id);
        skipped.extend(earlier.cloned());
        let step = Step {
            id: ids.next(transaction)?,
            routing_id: routing_id.to_owned(),
            position,
            rank: None,
            destination_id: id.clone(),
            folder: destination.path.clone(),
            staging: earlier.is_none().then(|| {
                destination
                    .staging
                    .as_ref()
                    .unwrap_or(&destination.path)
                    .clone()
            }),
            final_name: None,
            state: if earlier.is_some() {
                StepState::Skipped
            } else {
                StepState::Planned
            },
        };
        steps.push((step, destination.consumer));
    }
    // A consumer that takes files gets its copy first: one left by a failure there is
    // the one that nobody can take back.
    let mut order: Vec<usize> = (0..steps.len())
        .filter(|index| steps[*index].0.state == StepState::Planned)
        .collect();
    order.sort_by_key(|index| steps[*index].1 != Consumer::Takes);
    for (rank, index) in (0..).zip(order) {
        steps[index].0.rank = Some(rank);
    }
    for (step, consumer) in &steps {
        transaction.execute(
            "INSERT INTO steps (id, routing_id, position, publish_rank, action, destination_id,
                 destination_path, staging_path, consumer, state)
             VALUES (?1, ?2, ?3, ?4, 'copy', ?5, ?6, ?7, ?8, ?9)",
            params![
                step.id,
                step.routing_id,
                step.position,
                step.rank,
                step.destination_id,
                step.folder,
                step.staging,
                consumer.as_str(),
                step.state.as_str(),
            ],
        )?;
    }
    Ok((steps.into_iter().map(|(step, _)| step).collect(), skipped))
}

/// Adds the time from the claim to the choice to the count of its day, with neither the
/// person nor the document.
fn count_triage(transaction: &Transaction, choice: &Choice, at: &str) -> rusqlite::Result<()> {
    let actor = choice.person.actor();
    let claimed_at: Option<String> = transaction
        .query_row(
            "SELECT taken_at FROM claims
             WHERE document_id = ?1 AND (actor_kind, actor_id) = (?2, ?3)",
            params![choice.document_id, actor.kind().as_str(), actor.id()],
            |row| row.get(0),
        )
        .optional()?;
    // Without a claim nobody looked at the document, and there is no time to count.
    let Some(claimed_at) = claimed_at.and_then(|time| time.parse::<Timestamp>().ok()) else {
        return Ok(());
    };
    let seconds = choice.chosen_at.duration_since(claimed_at).as_secs();
    transaction.execute(
        "INSERT INTO triage_time_counts (day, seconds, count) VALUES (?1, ?2, 1)
         ON CONFLICT (day, seconds) DO UPDATE SET count = count + 1",
        params![&at[..10], seconds.clamp(0, LONGEST_TRIAGE)],
    )?;
    Ok(())
}

fn set_document(
    transaction: &Transaction,
    id: &str,
    from: &str,
    to: &str,
    at: &str,
) -> rusqlite::Result<()> {
    one(transaction.execute(
        "UPDATE documents SET state = ?3, state_changed_at = ?4 WHERE id = ?1 AND state = ?2",
        [id, from, to, at],
    )?)
}

fn close(
    transaction: &Transaction,
    id: &str,
    state: RoutingState,
    reason: Option<&str>,
    destination: Option<&str>,
    at: &str,
) -> rusqlite::Result<()> {
    one(transaction.execute(
        "UPDATE routings SET state = ?2, reason = ?3, reason_destination_id = ?4, ended_at = ?5
         WHERE id = ?1 AND state = 'running'",
        params![id, state.as_str(), reason, destination, at],
    )?)
}

/// Writes the end of a publish: the step, and the copy it made or found.
fn publish(
    transaction: &Transaction,
    ids: &mut IdGenerator,
    step: &Step,
    state: StepState,
    copy_state: CopyState,
    at: &str,
) -> rusqlite::Result<Delivered> {
    one(transaction.execute(
        "UPDATE steps SET state = ?2, ended_at = ?3,
             staging_path = iif(?2 = 'published', NULL, staging_path)
         WHERE id = ?1 AND state IN ('publishing', 'uncertain')",
        [&step.id, state.as_str(), at],
    )?)?;
    let id = ids.next(transaction)?;
    one(transaction.execute(
        "INSERT INTO copies (id, document_id, routing_id, step_id, destination_id,
             destination_path, final_name, already_present, state, published_at, state_changed_at)
         SELECT ?1, document_id, routings.id, steps.id, destination_id, destination_path,
             final_name, ?3, ?4, ?5, ?5
         FROM steps JOIN routings ON routings.id = routing_id WHERE steps.id = ?2",
        params![
            id,
            step.id,
            state == StepState::AlreadyPresent,
            copy_state.as_str(),
            at
        ],
    )?)?;
    transaction.query_row(
        &format!("SELECT {COPY} FROM copies WHERE id = ?1"),
        [id],
        Delivered::read,
    )
}

pub(super) fn change(
    transaction: &Transaction,
    ids: &mut IdGenerator,
    at: &str,
    copy: &Delivered,
    state: CopyState,
    actor: &Actor,
    confirmed: bool,
) -> rusqlite::Result<()> {
    one(transaction.execute(
        "UPDATE copies SET state = ?2, state_changed_at = ?3
         WHERE id = ?1 AND state IN ('present', 'left') AND state <> ?2",
        [&copy.id, state.as_str(), at],
    )?)?;
    // The file of a removed copy waits for its deletion under its temporary name.
    transaction.execute(
        "UPDATE steps SET state = 'published',
             staging_path = iif(?2 = 'removed', staging_path, NULL)
         WHERE id = ?1 AND state = 'removing'",
        [&copy.step_id, state.as_str()],
    )?;
    let (document_id, routing_id): (String, String) = transaction.query_row(
        "SELECT document_id, routing_id FROM copies WHERE id = ?1",
        [&copy.id],
        |row| Ok((row.get(0)?, row.get(1)?)),
    )?;
    let mut data = json!({"copy_id": copy.id, "destination_id": copy.destination_id});
    let kind = match state {
        CopyState::Removed => {
            data["final_name"] = copy.final_name.as_str().into();
            data["confirmed_by_person"] = confirmed.into();
            "copy.removed"
        }
        CopyState::Left => {
            data["final_name"] = copy.final_name.as_str().into();
            "copy.left"
        }
        CopyState::Gone => {
            data["consumer"] = copy.consumer.as_str().into();
            "copy.gone"
        }
        CopyState::Changed => "copy.changed",
        CopyState::Present => return Err(rusqlite::Error::StatementChangedRows(0)),
    };
    let event = Event {
        kind,
        document_id: Some(&document_id),
        routing_id: Some(&routing_id),
        revision_id: None,
        data,
    };
    record(transaction, ids, at, actor, &event)?;
    incidents::follow_copy(transaction, ids, at, actor, &copy.id, state)
}

/// Opens or closes the incidents of a document whose routing just ended in this state.
fn follow_routing(
    transaction: &Transaction,
    ids: &mut IdGenerator,
    at: &str,
    actor: &Actor,
    (document_id, routing_id, state): (&str, &str, RoutingState),
) -> rusqlite::Result<()> {
    let mut close =
        |kind| incidents::close_about_document(transaction, ids, at, actor, kind, document_id);
    close(IncidentKind::RoutingOverdue)?;
    if state == RoutingState::Done {
        return close(IncidentKind::RouteNotCompleted);
    }
    let subject = Subject {
        document_id: Some(document_id),
        routing_id: Some(routing_id),
        copy: None,
    };
    let kind = IncidentKind::RouteNotCompleted;
    incidents::open(transaction, ids, at, actor, kind, &subject)
}

/// Opens an incident for each copy that the route leaves out and that stays downstream:
/// somebody has to correct the records of its receiver.
fn report_left(
    transaction: &Transaction,
    ids: &mut IdGenerator,
    at: &str,
    routing: &Begun,
    left: &[String],
    actor: &Actor,
) -> rusqlite::Result<()> {
    for copy in delivered(transaction, &routing.document_id)? {
        if copy.already_present || copy.state == CopyState::Removed || !left.contains(&copy.id) {
            continue;
        }
        let subject = Subject {
            document_id: Some(&routing.document_id),
            routing_id: Some(&routing.id),
            copy: Some(&copy),
        };
        let kind = IncidentKind::CorrectionNeeded;
        incidents::open(transaction, ids, at, actor, kind, &subject)?;
    }
    Ok(())
}

/// Records that a person left a copy at a destination, unless it is known to be gone,
/// changed or left already.
pub(super) fn leave_copy(
    transaction: &Transaction,
    ids: &mut IdGenerator,
    at: &str,
    document_id: &str,
    copy_id: &str,
    actor: &Actor,
) -> rusqlite::Result<()> {
    let copies = delivered(transaction, document_id)?;
    let present = |copy: &&Delivered| copy.id == copy_id && copy.state == CopyState::Present;
    match copies.iter().find(present) {
        Some(copy) => change(transaction, ids, at, copy, CopyState::Left, actor, true),
        None => Ok(()),
    }
}

/// What `routing.done` says of each destination of the route.
fn done_data(transaction: &Transaction, routing: &Begun) -> rusqlite::Result<Value> {
    let copies = delivered(transaction, &routing.document_id)?;
    let lines: Vec<Value> = routing
        .steps
        .iter()
        .filter_map(|step| {
            let copy = copies.iter().rfind(|copy| {
                copy.destination_id == step.destination_id && copy.state != CopyState::Removed
            })?;
            Some(json!({
                "destination_id": copy.destination_id,
                "final_name": copy.final_name,
                "already_present": copy.already_present,
                "delivered_earlier": step.state == StepState::Skipped,
            }))
        })
        .collect();
    Ok(json!({"copies": lines}))
}

fn failed_data(failed: &Failed) -> Value {
    let kept: Vec<Value> = failed
        .kept
        .iter()
        .map(|(copy, why)| {
            json!({
                "destination_id": copy.destination_id,
                "final_name": copy.final_name,
                "why": why.as_str(),
            })
        })
        .collect();
    let has_destination = failed.code != Failure::SourceUnreadable;
    let mut data = json!({
        "failed_step": failed.step.as_ref().map(|step| step.position),
        "destination_id": has_destination.then_some(&failed.destination_id),
        "code": failed.code.as_str(),
        "phase": if failed.publishing { "publish" } else { "stage" },
        "removed": failed.removed,
        "kept": kept,
        "uncertain": failed.uncertain,
    });
    if let Some(name) = &failed.name {
        data["final_name"] = name.as_str().into();
    }
    data
}

/// Closes the steps that a failure leaves open.
fn fail_steps(
    transaction: &Transaction,
    routing_id: &str,
    failed: &Failed,
    at: &str,
) -> rusqlite::Result<()> {
    if let Some(step) = &failed.step {
        let state = if failed.uncertain.contains(&step.destination_id) {
            StepState::Uncertain
        } else {
            StepState::Failed
        };
        transaction.execute(
            "UPDATE steps SET state = ?2, reason = ?3, ended_at = ?4
             WHERE id = ?1 AND state IN ('planned', 'staged', 'publishing')",
            [&step.id, state.as_str(), failed.code.as_str(), at],
        )?;
    }
    transaction.execute(
        "UPDATE steps SET ended_at = ?2
         WHERE routing_id = ?1 AND state IN ('planned', 'staged')",
        [routing_id, at],
    )?;
    Ok(())
}

/// Writes what a look at the destination told about a step.
fn settle(
    transaction: &Transaction,
    ids: &mut IdGenerator,
    at: &str,
    step: &Step,
    settled: Settled,
    actor: &Actor,
) -> rusqlite::Result<()> {
    let set = |state: StepState| {
        one(transaction.execute(
            "UPDATE steps SET state = ?2, ended_at = ?3 WHERE id = ?1",
            [&step.id, state.as_str(), at],
        )?)
    };
    let mut copy = |state: CopyState| {
        transaction.execute(
            "UPDATE copies SET state = ?2, state_changed_at = ?3
             WHERE step_id = ?1 AND state IN ('present', 'left')",
            [&step.id, state.as_str(), at],
        )?;
        let copy_id: Option<String> = transaction
            .query_row(
                "SELECT id FROM copies WHERE step_id = ?1",
                [&step.id],
                |row| row.get(0),
            )
            .optional()?;
        match copy_id {
            Some(id) => incidents::follow_copy(transaction, ids, at, actor, &id, state),
            None => Ok(()),
        }
    };
    match (step.state, settled) {
        (StepState::Removing, Settled::Unknown) => Ok(()),
        (StepState::Removing, _) => {
            match settled {
                Settled::Removed => copy(CopyState::Removed)?,
                Settled::Published(state) if state != CopyState::Present => copy(state)?,
                _ => {}
            }
            if settled != Settled::Removed {
                transaction.execute(
                    "UPDATE steps SET staging_path = NULL WHERE id = ?1",
                    [&step.id],
                )?;
            }
            set(StepState::Published)
        }
        (_, Settled::NotPublished) => set(StepState::NotPublished),
        (_, Settled::Published(state)) => {
            publish(transaction, ids, step, StepState::Published, state, at)?;
            Ok(())
        }
        (StepState::Publishing, _) => set(StepState::Uncertain),
        _ => Ok(()),
    }
}

/// The word of the journal for what a look told, when it told something.
fn settled_state(settled: Settled) -> Option<&'static str> {
    match settled {
        Settled::NotPublished => Some("not_published"),
        Settled::Published(state) => Some(state.as_str()),
        Settled::Kept => Some(CopyState::Present.as_str()),
        Settled::Removed => Some(CopyState::Removed.as_str()),
        Settled::Unknown => None,
    }
}

/// For each object of the configuration that `config` lacks, and that a document
/// still needs, how many need it. A file left at a destination by a document that is
/// not routed is found again through that destination.
pub(super) fn documents_needing(
    connection: &Connection,
    reservations: &Reservations,
    in_queue: &str,
) -> rusqlite::Result<BTreeMap<(&'static str, String), BTreeSet<String>>> {
    let mut needs: BTreeMap<_, BTreeSet<String>> = BTreeMap::new();
    let mut read = |kind: &'static str, sql: &str| -> rusqlite::Result<()> {
        let mut statement = connection.prepare_cached(sql)?;
        let mut rows = statement.query([])?;
        while let Some(row) = rows.next()? {
            let (id, document) = (row.get(0)?, row.get(1)?);
            needs.entry((kind, id)).or_default().insert(document);
        }
        Ok(())
    };
    read(
        "queue",
        &format!("SELECT queue_id, id FROM documents WHERE state IN {in_queue}"),
    )?;
    read(
        "entry",
        "SELECT entry_id, document_id FROM routings WHERE state = 'running'",
    )?;
    read(
        "destination",
        "SELECT destination_id, document_id FROM steps JOIN routings ON routings.id = routing_id
         WHERE action = 'copy' AND routings.state = 'running'",
    )?;
    read(
        "destination",
        &format!(
            "SELECT destination_id, document_id FROM copies
             WHERE state = 'present'
               AND document_id IN (SELECT id FROM documents WHERE state IN {in_queue})"
        ),
    )?;
    read(
        "destination",
        &format!(
            "SELECT destination_id, document_id FROM steps
             JOIN routings ON routings.id = routing_id
             WHERE steps.state IN ('uncertain', 'removing')
               AND document_id IN (SELECT id FROM documents WHERE state IN {in_queue})"
        ),
    )?;
    // What an undo needs to be started again until the routing is undone.
    read(
        "queue",
        "SELECT undos.queue_id, undos.document_id FROM undos
         JOIN routings ON routings.id = routing_id
         WHERE routings.state = 'done' AND undos.state IN ('running', 'incomplete')",
    )?;
    read(
        "destination",
        "SELECT value, undos.document_id FROM undos
         JOIN routings ON routings.id = routing_id, json_each(destinations)
         WHERE routings.state = 'done' AND undos.state IN ('running', 'incomplete')",
    )?;
    for (document, reserved) in reservations {
        let mut need = |kind, id: &str| {
            let documents = needs.entry((kind, id.to_owned())).or_default();
            documents.insert(document.clone());
        };
        need("entry", &reserved.entry_id);
        for destination in &reserved.destinations {
            need("destination", destination);
        }
    }
    Ok(needs)
}
