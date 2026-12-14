//! The discard of a document that should not have entered its queue, and its return: each
//! one transaction, with its journal event. The file of the document stays.

use std::collections::{HashMap, HashSet};

use rusqlite::{Connection, OptionalExtension, Row, params};
use serde_json::json;

use super::documents::{DUPLICATE, RESTORED, is_sent};
use super::incidents::{self, IncidentKind};
use super::journal::{Event, record};
use super::retention;
use super::routings::{CopyState, Step, delivered, one, revision_id, tell_unconfirmed};
use super::undos::{CopyOutcome, UndoneCopy, settle_copies, told_outcomes};
use super::{Database, Error, Store, now, write};
use crate::auth::PersonActor;

/// A discard, taken back or not.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Discard {
    pub id: String,
    pub document_id: String,
    pub document_name: String,
    pub input_id: String,
    /// The queue that the document left.
    pub queue_id: String,
    pub actor_id: String,
    /// UTC, RFC 3339.
    pub discarded_at: String,
    /// `None` while the document is discarded.
    pub returned: Option<Returned>,
}

/// Who took a discard back, and when.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Returned {
    pub actor_id: String,
    /// UTC, RFC 3339.
    pub at: String,
}

/// What became of the return of a document.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Return {
    Done,
    /// The discard was taken back meanwhile.
    OutOfDate,
    /// The original of the document was deleted at the end of its period.
    Expired,
    /// Another revision became active meanwhile.
    RevisionChanged,
}

/// What `Discard::read` reads, in its order.
pub(super) const COLUMNS: &str = "discards.id, document_id,
    (SELECT original_name FROM documents WHERE documents.id = document_id),
    (SELECT input_id FROM documents WHERE documents.id = document_id),
    queue_id, actor_id, discarded_at, returned_actor_id, returned_at";

impl Discard {
    pub(super) fn read(row: &Row) -> rusqlite::Result<Self> {
        let returned: Option<String> = row.get(7)?;
        Ok(Self {
            id: row.get(0)?,
            document_id: row.get(1)?,
            document_name: row.get(2)?,
            input_id: row.get(3)?,
            queue_id: row.get(4)?,
            actor_id: row.get(5)?,
            discarded_at: row.get(6)?,
            returned: match returned {
                Some(actor_id) => Some(Returned {
                    actor_id,
                    at: row.get(8)?,
                }),
                None => None,
            },
        })
    }
}

impl Store {
    /// Takes a waiting document out of its queue, once its copies are treated. `outcomes`
    /// tells what became of each copy, by id; one that it does not tell of stays. A copy
    /// that Pointsman removed while the document waited is told too, and the steps that nothing
    /// told of and that the person goes on without: they stay open, and the document asks about
    /// them again when it returns. Returns the id of the
    /// discard, or nothing when the document does not wait any more.
    pub fn discard_document(
        &self,
        document_id: &str,
        outcomes: &HashMap<String, CopyOutcome>,
        unconfirmed: &[Step],
        person: &PersonActor,
    ) -> Result<Option<String>, Error> {
        let mut database = self.database();
        let Database { connection, ids } = &mut *database;
        let transaction = write(connection)?;
        let waiting: Option<(String, Option<String>)> = transaction
            .query_row(
                "SELECT queue_id, held_reason FROM documents
                 WHERE id = ?1 AND state IN ('queued', 'held')",
                [document_id],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .optional()?;
        let Some((queue_id, held_reason)) = waiting else {
            return Ok(None);
        };
        let (at, actor) = (now(), person.actor());
        let removed = removed_while_waiting(&transaction, document_id)?;
        let mut told = Vec::new();
        for copy in delivered(&transaction, document_id)? {
            if copy.state != CopyState::Removed {
                let outcome = outcomes.get(&copy.id).copied();
                told.push((copy, outcome.unwrap_or(CopyOutcome::Left)));
            } else if removed.contains(&copy.id) {
                told.push((copy, CopyOutcome::Removed));
            }
        }
        let copies = settle_copies(&transaction, ids, &at, actor, (document_id, None), &told)?;
        // Also for a copy that was there before Pointsman, whose state does not change.
        for kind in [IncidentKind::RouteNotCompleted, IncidentKind::CopyNotTaken] {
            incidents::close_about_document(&transaction, ids, &at, actor, kind, document_id)?;
        }

        let id = ids.next(&transaction)?;
        transaction.execute(
            "INSERT INTO discards (id, document_id, queue_id, held_reason, actor_kind, actor_id,
                 discarded_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![
                id,
                document_id,
                queue_id,
                held_reason,
                actor.kind().as_str(),
                actor.id(),
                at,
            ],
        )?;
        one(transaction.execute(
            "UPDATE documents SET state = 'discarded', held_reason = NULL, state_changed_at = ?2
             WHERE id = ?1 AND state IN ('queued', 'held')",
            [document_id, &at],
        )?)?;
        retention::remember(&transaction, document_id, &at)?;
        transaction.execute("DELETE FROM claims WHERE document_id = ?1", [document_id])?;
        let mut data = json!({
            "discard_id": id,
            "queue_id": queue_id,
            "held_reason": held_reason,
            "copies": copies,
        });
        tell_unconfirmed(&mut data, unconfirmed);
        let event = Event {
            kind: "document.discarded",
            document_id: Some(document_id),
            routing_id: None,
            revision_id: None,
            data,
        };
        record(&transaction, ids, &at, actor, &event)?;
        transaction.commit()?;
        Ok(Some(id))
    }

    /// Puts a discarded document back in this queue of the revision. It is held for the
    /// reason it had, or when Pointsman came back from a snapshot since and may have routed
    /// it, or when another document with the same content was routed since.
    pub fn return_document(
        &self,
        discard_id: &str,
        queue_id: &str,
        revision: i64,
        person: &PersonActor,
    ) -> Result<Return, Error> {
        let mut database = self.database();
        let Database { connection, ids } = &mut *database;
        let transaction = write(connection)?;
        if revision_id(&transaction, revision)?.is_none() {
            return Ok(Return::RevisionChanged);
        }
        let discarded: Option<(String, Option<String>, Option<String>)> = transaction
            .query_row(
                "SELECT document_id, discards.held_reason, duplicate_of
                 FROM discards JOIN documents ON documents.id = document_id
                 WHERE discards.id = ?1 AND returned_at IS NULL AND state = 'discarded'",
                [discard_id],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
            )
            .optional()?;
        let Some((document_id, mut held_reason, mut duplicate_of)) = discarded else {
            let has_expired: bool = transaction.query_row(
                "SELECT EXISTS (SELECT 1 FROM discards JOIN documents ON documents.id = document_id
                 WHERE discards.id = ?1 AND returned_at IS NULL AND state = 'expired')",
                [discard_id],
                |row| row.get(0),
            )?;
            return Ok(if has_expired {
                Return::Expired
            } else {
                Return::OutOfDate
            });
        };
        if held_reason.is_none() && is_restored_since(&transaction, discard_id)? {
            held_reason = Some(RESTORED.to_owned());
        }
        if held_reason.is_none()
            && let Some(routed) = routed_since(&transaction, discard_id)?
        {
            held_reason = Some(DUPLICATE.to_owned());
            duplicate_of = Some(routed);
        }
        let state = if held_reason.is_some() {
            "held"
        } else {
            "queued"
        };
        let (at, actor) = (now(), person.actor());
        one(transaction.execute(
            "UPDATE discards SET returned_at = ?2, returned_actor_kind = ?3,
                 returned_actor_id = ?4, returned_queue_id = ?5
             WHERE id = ?1 AND returned_at IS NULL",
            params![discard_id, at, actor.kind().as_str(), actor.id(), queue_id],
        )?)?;
        one(transaction.execute(
            "UPDATE documents SET state = ?2, held_reason = ?3, duplicate_of = ?4, queue_id = ?5,
                 state_changed_at = ?6
             WHERE id = ?1 AND state = 'discarded'",
            params![document_id, state, held_reason, duplicate_of, queue_id, at],
        )?)?;
        let is_duplicate = held_reason.as_deref() == Some(DUPLICATE);
        let event = Event {
            kind: "document.returned",
            document_id: Some(&document_id),
            routing_id: None,
            revision_id: None,
            data: json!({
                "discard_id": discard_id,
                "queue_id": queue_id,
                "state": state,
                "held_reason": held_reason,
                "duplicate_of": duplicate_of.filter(|_| is_duplicate),
            }),
        };
        record(&transaction, ids, &at, actor, &event)?;
        transaction.commit()?;
        Ok(Return::Done)
    }

    pub fn discard(&self, id: &str) -> Result<Option<Discard>, Error> {
        let database = self.database();
        let discard = database
            .connection
            .query_row(
                &format!("SELECT {COLUMNS} FROM discards WHERE id = ?1"),
                [id],
                Discard::read,
            )
            .optional()?;
        Ok(discard)
    }

    /// What became of each copy of a document when it was discarded.
    pub fn discard_outcomes(&self, id: &str) -> Result<Vec<UndoneCopy>, Error> {
        let of_discard = "journal_events.kind = 'document.discarded'
             AND document_id = (SELECT document_id FROM discards WHERE discards.id = ?1)
             AND json_extract(data, '$.discard_id') = ?1";
        Ok(told_outcomes(&self.database().connection, of_discard, id)?)
    }
}

/// The copies that Pointsman removed since the document last came to wait, without those
/// that a person said were removed downstream.
fn removed_while_waiting(
    connection: &Connection,
    document_id: &str,
) -> rusqlite::Result<HashSet<String>> {
    connection
        .prepare_cached(
            "SELECT copies.id FROM copies JOIN documents ON documents.id = document_id
             WHERE document_id = ?1 AND copies.state = 'removed'
               AND copies.state_changed_at > documents.state_changed_at
               AND NOT EXISTS (SELECT 1 FROM incidents
                   WHERE copy_id = copies.id AND answer = 'removed_there')",
        )?
        .query_map([document_id], |row| row.get(0))?
        .collect()
}

/// Whether Pointsman came back from a snapshot after the discard.
fn is_restored_since(connection: &Connection, discard_id: &str) -> rusqlite::Result<bool> {
    connection.query_row(
        "SELECT EXISTS (SELECT 1 FROM journal_events WHERE kind = 'system.restored'
             AND at > (SELECT discarded_at FROM discards WHERE id = ?1))",
        [discard_id],
        |row| row.get(0),
    )
}

/// The latest other document with the same content that is being routed, or whose routing
/// ended after the discard.
fn routed_since(connection: &Connection, discard_id: &str) -> rusqlite::Result<Option<String>> {
    connection
        .query_row(
            concat!(
                "SELECT other.id FROM discards
             JOIN documents AS own ON own.id = discards.document_id
             JOIN documents AS other ON other.fingerprint = own.fingerprint AND other.id <> own.id
             WHERE discards.id = ?1
               AND (other.state = 'routing' OR ",
                is_sent!("other"),
                " AND EXISTS (
                   SELECT 1 FROM routings WHERE routings.document_id = other.id
                     AND routings.state = 'done' AND routings.ended_at >= discarded_at))
             ORDER BY other.taken_at DESC, other.id DESC LIMIT 1"
            ),
            [discard_id],
            |row| row.get(0),
        )
        .optional()
}
