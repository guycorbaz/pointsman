//! What is kept for a time only: the originals, the fingerprints and the events of the
//! journal, which the purges delete once their period is over.
//!
//! Nothing undoes a purge, so whatever is in doubt is kept. Each step is a short transaction
//! that checks again, for the active revision, all that allows it.

use std::collections::HashSet;
use std::io;
use std::sync::{MutexGuard, PoisonError};

use jiff::{SignedDuration, Timestamp};
use rusqlite::{Connection, OptionalExtension, Transaction, params};
use serde_json::json;
use uuid::Uuid;

use super::incidents::{self, IncidentKind, Subject};
use super::journal::{Event, PAUSES, record};
use super::routings::{one, revision_id};
use super::snapshot::{FAILED, WRITTEN};
use super::{Database, Error, Store, clock, stored_time, write};
use crate::auth::Actor;
use crate::config::Retention;

/// Key of `meta`: until when the clock was found right.
const CLOCK: &str = "clock_confirmed";

/// How many rows one transaction deletes at most.
const BATCH: i64 = 500;

/// Whether a routing, an undo or a step of a document may still need its original, as an SQL
/// condition. A document leaves its queue with an uncertain step only when a person went on
/// without a copy in a chosen folder.
const IS_OPEN: &str = "
    EXISTS (SELECT 1 FROM routings WHERE document_id = documents.id AND state = 'running')
    OR EXISTS (SELECT 1 FROM undos JOIN routings ON routings.id = undos.routing_id
        WHERE undos.document_id = documents.id AND (undos.state = 'running'
            OR undos.state = 'incomplete' AND routings.state = 'done'))
    OR EXISTS (SELECT 1 FROM steps JOIN routings ON routings.id = steps.routing_id
        WHERE routings.document_id = documents.id
          AND (steps.state IN ('publishing', 'removing')
              OR steps.state = 'uncertain' AND steps.chosen_folder IS NULL))";

/// Whether the column `at` holds a time, as an SQL condition.
const IS_TIME: &str = "at GLOB '[0-9][0-9][0-9][0-9]-[0-1][0-9]-[0-3][0-9]T[0-2][0-9]:*Z'";

/// What is known of the file that a document was taken as.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Original {
    /// Kept without an end: the document waits, or something about it is open or unclear.
    Needed,
    /// Its period began at this time.
    Since(Timestamp),
    /// Deleted at the end of its period.
    Expired,
}

impl Original {
    /// When its period of this many days is over.
    pub fn end(self, days: i64) -> Option<Timestamp> {
        match self {
            Self::Since(since) => since.checked_add(period(days)).ok(),
            Self::Needed | Self::Expired => None,
        }
    }

    fn is_due(self, now: Timestamp, days: i64) -> bool {
        self.end(days).is_some_and(|end| end <= now)
    }
}

fn period(days: i64) -> SignedDuration {
    SignedDuration::from_hours(24 * days)
}

/// What a purge deletes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Purge {
    Originals,
    Fingerprints,
    Journal,
}

impl Purge {
    /// As the journal writes it.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Originals => "originals",
            Self::Fingerprints => "fingerprints",
            Self::Journal => "journal",
        }
    }
}

/// What the purges of a night did.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Purged {
    /// How many items each purge removed; one that had nothing to do is absent.
    pub removed: Vec<(Purge, u64)>,
    pub end: PurgeEnd,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PurgeEnd {
    Done,
    Failed,
    /// The process stops; the next night goes on.
    Stopped,
}

/// By what a purge decides.
#[derive(Clone, Copy, Debug)]
pub struct Rule {
    /// The number of the revision that gave the periods. Once another one is active, nothing
    /// more is deleted by this rule.
    pub revision: i64,
    pub retention: Retention,
    /// Never later than the real time.
    pub now: Timestamp,
    /// Whether the clock is right and tells `now`. Otherwise `now` may be behind, and what
    /// seems to come later may be past.
    pub is_checked: bool,
}

/// What was dated later than the clock, by one that was ahead.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Future {
    pub documents: u64,
    pub fingerprints: u64,
    pub events: u64,
}

/// Keeps the original of a document while something counts on it.
pub struct Reliance<'a> {
    store: &'a Store,
    document_id: &'a str,
}

impl Drop for Reliance<'_> {
    fn drop(&mut self) {
        self.store.relied_on().remove(self.document_id);
    }
}

impl Store {
    /// Keeps the original of a document until the answer is dropped; `None` when it expired
    /// already.
    pub fn rely_on_original<'a>(
        &'a self,
        document_id: &'a str,
    ) -> Result<Option<Reliance<'a>>, Error> {
        // Held until the mark is set: the original expires under the same lock.
        let database = self.database();
        let state: Option<String> = database
            .connection
            .query_row(
                "SELECT state FROM documents WHERE id = ?1",
                [document_id],
                |row| row.get(0),
            )
            .optional()?;
        if state.is_none_or(|state| state == "expired") {
            return Ok(None);
        }
        self.relied_on().insert(document_id.to_owned());
        Ok(Some(Reliance {
            store: self,
            document_id,
        }))
    }

    fn relied_on(&self) -> MutexGuard<'_, HashSet<String>> {
        self.relied_on
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }

    /// The name and the size of a document, and what is known of its original.
    pub fn original(&self, document_id: &str) -> Result<Option<(String, u64, Original)>, Error> {
        let database = self.database();
        let connection = &database.connection;
        let found = connection
            .query_row(
                "SELECT original_name, size FROM documents WHERE id = ?1",
                [document_id],
                |row| Ok((row.get(0)?, row.get::<_, i64>(1)?.unsigned_abs())),
            )
            .optional()?;
        let Some((name, size)) = found else {
            return Ok(None);
        };
        let now = clock();
        let original = match original(connection, document_id, now, true)? {
            // The next purge has it count from then.
            Original::Since(since) => Original::Since(since.min(now)),
            other => other,
        };
        Ok(Some((name, size, original)))
    }

    /// Has what left a queue at a time still to come count from now on: the clock was ahead,
    /// and nothing tells the real time. Only for a clock that is right.
    pub fn correct_future(&self, rule: &Rule) -> Result<Future, Error> {
        if !rule.is_checked {
            return Ok(Future::default());
        }
        let now = stored_time(rule.now);
        let mut database = self.database();
        let transaction = write(&mut database.connection)?;
        if revision_id(&transaction, rule.revision)?.is_none() {
            return Ok(Future::default());
        }
        let documents = transaction.execute(
            &format!(
                "UPDATE documents SET state_changed_at = ?1 WHERE id IN (
                     SELECT id FROM (SELECT id, state_changed_at AS at FROM documents
                         WHERE state IN ('routed', 'discarded'))
                     WHERE at > ?1 AND {IS_TIME})"
            ),
            [&now],
        )?;
        let fingerprints = transaction.execute(
            &format!(
                "UPDATE fingerprints SET last_at = ?1 WHERE fingerprint IN (
                     SELECT fingerprint FROM (SELECT fingerprint, last_at AS at FROM fingerprints)
                     WHERE at > ?1 AND {IS_TIME})"
            ),
            [&now],
        )?;
        let events: i64 = transaction.query_row(
            &format!("SELECT COUNT(*) FROM journal_events WHERE at > ?1 AND {IS_TIME}"),
            [&now],
            |row| row.get(0),
        )?;
        transaction.commit()?;
        Ok(Future {
            documents: documents as u64,
            fingerprints: fingerprints as u64,
            events: events.unsigned_abs(),
        })
    }

    /// The documents whose original may be deleted.
    pub fn due_originals(&self, rule: &Rule) -> Result<Vec<String>, Error> {
        self.documents_where("state IN ('routed', 'discarded')", |connection, id| {
            let original = original(connection, id, rule.now, rule.is_checked)?;
            Ok(original.is_due(rule.now, rule.retention.originals))
        })
    }

    /// Records that the original of a document expired, before its file is deleted. Returns
    /// false, and changes nothing, when it has to be kept after all.
    pub fn expire_original(&self, document_id: &str, rule: &Rule) -> Result<bool, Error> {
        let mut database = self.database();
        let transaction = write(&mut database.connection)?;
        let original = original(&transaction, document_id, rule.now, rule.is_checked)?;
        if !original.is_due(rule.now, rule.retention.originals)
            || self.relied_on().contains(document_id)
            || revision_id(&transaction, rule.revision)?.is_none()
        {
            return Ok(false);
        }
        one(transaction.execute(
            // The time stays the one when it left its queue: the history counts from it too.
            "UPDATE documents SET state = 'expired'
             WHERE id = ?1 AND state IN ('routed', 'discarded')",
            [document_id],
        )?)?;
        transaction.commit()?;
        Ok(true)
    }

    /// The documents whose original expired. Only their files may be deleted.
    pub fn expired_documents(&self) -> Result<HashSet<String>, Error> {
        let ids = self.documents_where("state = 'expired'", |_, _| Ok(true))?;
        Ok(ids.into_iter().collect())
    }

    /// Forgets fingerprints that were last seen before their period, and returns how many: at
    /// most as many as one short transaction may delete.
    pub fn purge_fingerprints(&self, rule: &Rule) -> Result<u64, Error> {
        let mut database = self.database();
        let transaction = write(&mut database.connection)?;
        if revision_id(&transaction, rule.revision)?.is_none() {
            return Ok(0);
        }
        let deleted = transaction.execute(
            &format!(
                "DELETE FROM fingerprints WHERE fingerprint IN (
                     SELECT fingerprint FROM (SELECT fingerprint, last_at AS at FROM fingerprints)
                         AS old
                     WHERE at <= ?1 AND {IS_TIME} AND NOT EXISTS (SELECT 1 FROM documents
                         WHERE documents.fingerprint = old.fingerprint AND state <> 'expired')
                     LIMIT ?2)"
            ),
            params![limit(rule.now, rule.retention.fingerprints), BATCH],
        )?;
        transaction.commit()?;
        Ok(deleted as u64)
    }

    /// The documents whose events may all be purged.
    pub fn old_documents(&self, rule: &Rule) -> Result<Vec<String>, Error> {
        self.documents_where("state = 'expired'", |connection, id| {
            is_forgettable(connection, id, rule)
        })
    }

    /// Removes a document from the history with all that refers to it, and returns how many
    /// events went. Nothing goes while its file is there: nothing else leads to it.
    pub fn forget_document(&self, document_id: &str, rule: &Rule) -> Result<u64, Error> {
        match std::fs::symlink_metadata(self.documents_folder().join(document_id)) {
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            Err(error) => return Err(Error::Folder(error.kind())),
            Ok(_) => return Ok(0),
        }
        let mut database = self.database();
        let transaction = write(&mut database.connection)?;
        if !is_forgettable(&transaction, document_id, rule)?
            || revision_id(&transaction, rule.revision)?.is_none()
        {
            return Ok(0);
        }
        let events = transaction.execute(
            "DELETE FROM journal_events WHERE document_id = ?1",
            [document_id],
        )?;
        for sql in [
            "DELETE FROM incidents WHERE document_id = ?1",
            "DELETE FROM copies WHERE document_id = ?1",
            "DELETE FROM undos WHERE document_id = ?1",
            "DELETE FROM steps WHERE routing_id IN
                 (SELECT id FROM routings WHERE document_id = ?1)",
            "DELETE FROM routings WHERE document_id = ?1",
            "DELETE FROM discards WHERE document_id = ?1",
            "DELETE FROM moves WHERE document_id = ?1",
            "UPDATE documents SET duplicate_of = NULL WHERE duplicate_of = ?1",
            "DELETE FROM documents WHERE id = ?1",
        ] {
            transaction.execute(sql, [document_id])?;
        }
        transaction.commit()?;
        Ok(events as u64)
    }

    /// Deletes old events that are about no document, and returns how many: at most as many as
    /// one short transaction may delete. Those that Pointsman reads back stay.
    pub fn purge_events(&self, rule: &Rule) -> Result<u64, Error> {
        let mut database = self.database();
        let transaction = write(&mut database.connection)?;
        if revision_id(&transaction, rule.revision)?.is_none() {
            return Ok(0);
        }
        let limit = limit(rule.now, rule.retention.journal);
        // An id holds no time before the one of an earlier event. One that comes after a
        // right clock tells nothing.
        let is_old = "at <= ?1 AND (id < ?3 OR (?4 AND id >= ?5))";
        let next = |at: Timestamp| id_from(at + SignedDuration::from_millis(1));
        let old = rule.now.saturating_sub(period(rule.retention.journal));
        let first_kept = next(old.unwrap_or(Timestamp::MIN));
        let first_future = next(rule.now);
        let last_of_pair = |pair: [&str; 2], subject: &str| {
            let [first, second] = pair;
            format!(
                "kind IN ('{first}', '{second}') AND NOT EXISTS (
                     SELECT 1 FROM journal_events AS later
                     WHERE later.kind IN ('{first}', '{second}') AND later.id > event.id
                       AND json_extract(later.data, '{subject}')
                           IS json_extract(event.data, '{subject}'))"
            )
        };
        let is_read_back = [
            "id = (SELECT MIN(id) FROM journal_events)".to_owned(),
            format!(
                "kind IN ('{WRITTEN}', '{FAILED}') AND id =
                     (SELECT MAX(id) FROM journal_events WHERE kind = event.kind)"
            ),
            last_of_pair(["input.unavailable", "input.available"], "$.input_id"),
            last_of_pair(PAUSES, "$.reason"),
            "kind = 'system.restored' AND EXISTS
                 (SELECT 1 FROM documents WHERE state IN ('held', 'discarded'))"
                .to_owned(),
            "kind = 'incident.opened' AND EXISTS (SELECT 1 FROM incidents WHERE closed_at IS NULL
                 AND id = json_extract(event.data, '$.incident_id'))"
                .to_owned(),
        ]
        .join(" OR ");
        let deleted = transaction.execute(
            &format!(
                "DELETE FROM journal_events WHERE id IN (
                     SELECT id FROM journal_events AS event
                     WHERE (document_id IS NULL
                             OR document_id NOT IN (SELECT id FROM documents))
                       AND {is_old} AND {IS_TIME} AND NOT ({is_read_back}) LIMIT ?2)"
            ),
            params![limit, BATCH, first_kept, rule.is_checked, first_future],
        )?;
        transaction.execute(
            &format!(
                "DELETE FROM incidents WHERE id IN (
                     SELECT id FROM (SELECT id, document_id, closed_at AS at FROM incidents)
                     WHERE document_id IS NULL AND {is_old} AND {IS_TIME} LIMIT ?2)"
            ),
            params![limit, BATCH, first_kept, rule.is_checked, first_future],
        )?;
        transaction.commit()?;
        Ok(deleted as u64)
    }

    /// Writes to the journal how the purges of a night ended. A failure opens an incident
    /// while they are on, and the next night without one closes it.
    pub fn record_purges(&self, purged: &Purged, at: Timestamp) -> Result<(), Error> {
        let mut database = self.database();
        let Database { connection, ids } = &mut *database;
        let transaction = write(connection)?;
        let (at, actor, kind) = (stored_time(at), Actor::jobs(), IncidentKind::PurgeFailed);
        for (purge, removed) in &purged.removed {
            let event = Event {
                kind: "purge.done",
                document_id: None,
                routing_id: None,
                revision_id: None,
                data: json!({"kind": purge.as_str(), "removed": removed}),
            };
            record(&transaction, ids, &at, &actor, &event)?;
        }
        match purged.end {
            PurgeEnd::Done => {
                incidents::close_about_itself(&transaction, ids, &at, &actor, kind)?;
            }
            PurgeEnd::Failed => {
                // They may have been turned off meanwhile.
                let active = self.read_active(&transaction)?;
                if active.is_some_and(|revision| revision.retention().is_some()) {
                    let itself = Subject::default();
                    incidents::open(&transaction, ids, &at, &actor, kind, &itself)?;
                }
            }
            PurgeEnd::Stopped => {}
        }
        transaction.commit()?;
        Ok(())
    }

    /// Until when the clock was found right, as far as the database knows.
    pub fn confirmed_clock(&self) -> Result<Option<Timestamp>, Error> {
        Ok(confirmed_clock(&self.database().connection)?)
    }

    pub fn confirm_clock(&self, at: Timestamp) -> Result<(), Error> {
        self.database().connection.execute(
            "INSERT OR REPLACE INTO meta (key, value) VALUES (?1, ?2)",
            [CLOCK, &stored_time(at)],
        )?;
        Ok(())
    }

    /// The ids of the documents that meet an SQL condition and then this one. Other work on
    /// the database goes on meanwhile.
    fn documents_where(
        &self,
        condition: &str,
        accepts: impl Fn(&Connection, &str) -> rusqlite::Result<bool>,
    ) -> Result<Vec<String>, Error> {
        let mut accepted = Vec::new();
        let mut last = String::new();
        loop {
            let database = self.database();
            let ids: Vec<String> = database
                .connection
                .prepare_cached(&format!(
                    "SELECT id FROM documents WHERE id > ?1 AND {condition} ORDER BY id LIMIT ?2"
                ))?
                .query_map(params![last, BATCH], |row| row.get(0))?
                .collect::<Result<_, _>>()?;
            let Some(end) = ids.last() else {
                return Ok(accepted);
            };
            last.clone_from(end);
            for id in ids {
                if accepts(&database.connection, &id)? {
                    accepted.push(id);
                }
            }
        }
    }
}

fn confirmed_clock(connection: &Connection) -> rusqlite::Result<Option<Timestamp>> {
    let at: Option<String> = connection
        .query_row("SELECT value FROM meta WHERE key = ?1", [CLOCK], |row| {
            row.get(0)
        })
        .optional()?;
    Ok(at.and_then(|at| at.parse().ok()))
}

/// How many originals a purge would delete at this time.
pub(super) fn count_due(
    connection: &Connection,
    retention: &Retention,
    now: Timestamp,
) -> rusqlite::Result<u64> {
    let ids: Vec<String> = connection
        .prepare("SELECT id FROM documents WHERE state IN ('routed', 'discarded')")?
        .query_map([], |row| row.get(0))?
        .collect::<Result<_, _>>()?;
    let mut count = 0;
    for id in ids {
        count += u64::from(original(connection, &id, now, true)?.is_due(now, retention.originals));
    }
    Ok(count)
}

/// Records that a document left its queue at this time, routed or discarded: its periods
/// begin. They begin later when something tells that the clock is behind: the time last found
/// right, or the one in the last id.
pub(super) fn remember(
    transaction: &Transaction,
    document_id: &str,
    at: &str,
) -> rusqlite::Result<()> {
    let last: Option<String> =
        transaction.query_row("SELECT MAX(id) FROM journal_events", [], |row| row.get(0))?;
    let last = last.and_then(|id| time_of(&id));
    let known = last.max(confirmed_clock(transaction)?).map(stored_time);
    let at = known.as_deref().map_or(at, |known| at.max(known));
    one(transaction.execute(
        "UPDATE documents SET state_changed_at = ?2 WHERE id = ?1",
        [document_id, at],
    )?)?;
    one(transaction.execute(
        "INSERT INTO fingerprints (fingerprint, last_at)
         SELECT fingerprint, ?2 FROM documents WHERE id = ?1
         ON CONFLICT (fingerprint) DO UPDATE SET last_at = max(last_at, excluded.last_at)",
        [document_id, at],
    )?)
}

/// The time before which something is past its period, as stored.
fn limit(now: Timestamp, days: i64) -> String {
    stored_time(now.saturating_sub(period(days)).unwrap_or(Timestamp::MIN))
}

/// What is known of the original of a document. Its period begins when the latest routing or
/// the discard ended, and not before what `remember` found. For a document of an earlier
/// version, the id of its event tells as much. What comes after a right clock tells nothing,
/// except that of `remember`, which `correct_future` corrects.
pub(super) fn original(
    connection: &Connection,
    document_id: &str,
    now: Timestamp,
    is_checked: bool,
) -> rusqlite::Result<Original> {
    let found: Option<(String, String, bool)> = connection
        .prepare_cached(&format!(
            "SELECT state, state_changed_at, {IS_OPEN} FROM documents WHERE id = ?1"
        ))?
        .query_row([document_id], |row| {
            Ok((row.get(0)?, row.get(1)?, row.get(2)?))
        })
        .optional()?;
    let Some((state, changed, false)) = found else {
        let is_expired = found.is_some_and(|(state, ..)| state == "expired");
        return Ok(if is_expired {
            Original::Expired
        } else {
            Original::Needed
        });
    };
    let (ends, kind) = match state.as_str() {
        "expired" => return Ok(Original::Expired),
        "routed" => (
            "SELECT ended_at FROM routings WHERE document_id = ?1",
            "routing.done",
        ),
        "discarded" => (
            "SELECT discarded_at FROM discards WHERE document_id = ?1 AND returned_at IS NULL",
            "document.discarded",
        ),
        _ => return Ok(Original::Needed),
    };
    let ends: Vec<Option<String>> = connection
        .prepare_cached(ends)?
        .query_map([document_id], |row| row.get(0))?
        .collect::<Result<_, _>>()?;
    let ends: Option<Vec<Timestamp>> = ends.into_iter().map(|end| end?.parse().ok()).collect();
    let (Some(ends), Ok(changed)) = (ends, changed.parse::<Timestamp>()) else {
        return Ok(Original::Needed);
    };
    if ends.is_empty() {
        return Ok(Original::Needed);
    }
    let event: Option<String> = connection
        .prepare_cached("SELECT MAX(id) FROM journal_events WHERE document_id = ?1 AND kind = ?2")?
        .query_row([document_id, kind], |row| row.get(0))?;
    let event = event.and_then(|id| time_of(&id));
    let told = ends.into_iter().chain(event);
    let since = told
        .filter(|at| !is_checked || *at <= now)
        .fold(changed, Timestamp::max);
    Ok(Original::Since(since))
}

/// The first id of a time.
fn id_from(at: Timestamp) -> String {
    let milliseconds = format!("{:012x}", at.as_millisecond().max(0));
    let (high, low) = milliseconds.split_at(8);
    format!("{high}-{low}")
}

/// The time in an id.
fn time_of(id: &str) -> Option<Timestamp> {
    let (seconds, nanoseconds) = Uuid::try_parse(id).ok()?.get_timestamp()?.to_unix();
    let at = Timestamp::new(seconds.try_into().ok()?, nanoseconds.try_into().ok()?);
    at.ok()
}

/// Whether a document may leave the history: its original expired, its latest event is past
/// its period, and nothing about it is open.
fn is_forgettable(
    connection: &Connection,
    document_id: &str,
    rule: &Rule,
) -> rusqlite::Result<bool> {
    let changed: Option<String> = connection
        .prepare_cached(&format!(
            "SELECT state_changed_at FROM documents WHERE id = ?1 AND state = 'expired'
             AND NOT ({IS_OPEN}) AND NOT EXISTS (SELECT 1 FROM incidents
                 WHERE document_id = documents.id AND closed_at IS NULL)"
        ))?
        .query_row([document_id], |row| row.get(0))
        .optional()?;
    let Some(changed) = changed else {
        return Ok(false);
    };
    let events: Vec<(String, String)> = connection
        .prepare_cached("SELECT id, at FROM journal_events WHERE document_id = ?1")?
        .query_map([document_id], |row| Ok((row.get(0)?, row.get(1)?)))?
        .collect::<Result<_, _>>()?;
    let Ok(limit) = rule.now.checked_sub(period(rule.retention.journal)) else {
        return Ok(false);
    };
    let is_old = |at: &str| at.parse().is_ok_and(|at: Timestamp| at <= limit);
    let is_old_id = |id: &str| {
        // As in `purge_events`.
        time_of(id).is_none_or(|at| at <= limit || (rule.is_checked && at > rule.now))
    };
    let are_old = events.iter().all(|(id, at)| is_old(at) && is_old_id(id));
    Ok(is_old(&changed) && are_old)
}
