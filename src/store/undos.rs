//! The undo of a routing: written before it touches a file, and ended in one
//! transaction, which puts the document back in a queue.

use std::collections::HashMap;

use rusqlite::{Connection, OptionalExtension, Row, Transaction, params};
use serde_json::{Value, json};

use super::history::reason_spot;
use super::ids::IdGenerator;
use super::incidents::{self, IncidentKind, Subject};
use super::journal::{Event, record};
use super::routings::{
    CopyState, Delivered, Spot, delivered, leave_copy, one, revision_id, states, told_at,
};
use super::{Database, Error, Store, now, write};
use crate::auth::{Actor, PersonActor};

/// The latest routing of a document that is done and not undone.
pub(super) const CAN_UNDO: &str = "routings.state = 'done'
    AND EXISTS (SELECT 1 FROM documents
        WHERE documents.id = routings.document_id AND documents.state = 'routed')
    AND NOT EXISTS (SELECT 1 FROM routings AS later
        WHERE later.document_id = routings.document_id AND later.state = 'done'
          AND (later.started_at, later.id) > (routings.started_at, routings.id))";

states!(UndoState {
    Running "running",
    Done "done",
    Incomplete "incomplete",
});

states!(
    /// Why an undo did not end.
    UndoStop {
        /// Pointsman stopped meanwhile.
        Restarted "restarted",
        /// A copy may still be where it was to be removed.
        RemovalFailed "removal_failed",
        InternalError "internal_error",
    }
);

states!(
    /// What an undo did with a copy, or found.
    CopyOutcome {
        Removed "removed",
        Left "left",
        Gone "gone",
        Changed "changed",
        /// It was there before Pointsman.
        AlreadyPresent "already_present",
    }
);

/// A routing that may be undone.
#[derive(Clone, Debug)]
pub struct Undoable {
    pub routing_id: String,
    pub document_id: String,
    pub queue_id: String,
    pub input_id: String,
    pub original_name: String,
    pub fingerprint: String,
}

#[derive(Debug)]
pub enum UndoBeginning {
    Begun(Undo),
    /// The routing may not be undone any more.
    OutOfDate,
    /// Another revision became active meanwhile.
    RevisionChanged,
}

/// An undo that is recorded as running.
#[derive(Clone, Debug)]
pub struct Undo {
    pub id: String,
    pub routing_id: String,
    pub document_id: String,
}

/// The last undo of a routing, as the pages tell it.
#[derive(Clone, Debug)]
pub struct LastUndo {
    pub state: UndoState,
    pub reason: Option<UndoStop>,
    pub reason_spot: Option<Spot>,
    pub actor_id: String,
    /// UTC, RFC 3339.
    pub started_at: String,
    /// What became of each copy, once the undo is done.
    pub copies: Vec<UndoneCopy>,
}

#[derive(Clone, Debug)]
pub struct UndoneCopy {
    pub spot: Spot,
    pub final_name: String,
    pub consumer: String,
    pub outcome: CopyOutcome,
}

const UNDO: &str = "SELECT id, routing_id, document_id FROM undos WHERE state = 'running'";

impl Undo {
    fn read(row: &Row) -> rusqlite::Result<Self> {
        Ok(Self {
            id: row.get(0)?,
            routing_id: row.get(1)?,
            document_id: row.get(2)?,
        })
    }
}

impl Store {
    /// The routing of this id, when it may be undone.
    pub fn undoable(&self, routing_id: &str) -> Result<Option<Undoable>, Error> {
        let database = self.database();
        let found = database
            .connection
            .query_row(
                &format!(
                    "SELECT routings.id, document_id, routings.queue_id, input_id, original_name,
                         fingerprint
                     FROM routings JOIN documents ON documents.id = document_id
                     WHERE routings.id = ?1 AND {CAN_UNDO}"
                ),
                [routing_id],
                |row| {
                    Ok(Undoable {
                        routing_id: row.get(0)?,
                        document_id: row.get(1)?,
                        queue_id: row.get(2)?,
                        input_id: row.get(3)?,
                        original_name: row.get(4)?,
                        fingerprint: row.get(5)?,
                    })
                },
            )
            .optional()?;
        Ok(found)
    }

    /// Records an undo before it changes anything. It protects this queue, where the
    /// document returns, and these destinations from a new revision until the routing is
    /// undone, also when this undo does not end.
    pub fn begin_undo(
        &self,
        routing: &Undoable,
        queue_id: &str,
        destinations: &[&str],
        revision: i64,
        person: &PersonActor,
    ) -> Result<UndoBeginning, Error> {
        let mut database = self.database();
        let Database { connection, ids } = &mut *database;
        let transaction = write(connection)?;
        if revision_id(&transaction, revision)?.is_none() {
            return Ok(UndoBeginning::RevisionChanged);
        }
        let may_begin: bool = transaction.query_row(
            &format!("SELECT EXISTS (SELECT 1 FROM routings WHERE id = ?1 AND {CAN_UNDO})"),
            [&routing.routing_id],
            |row| row.get(0),
        )?;
        if !may_begin {
            return Ok(UndoBeginning::OutOfDate);
        }
        let undo = Undo {
            id: ids.next(&transaction)?,
            routing_id: routing.routing_id.clone(),
            document_id: routing.document_id.clone(),
        };
        let actor = person.actor();
        transaction.execute(
            "INSERT INTO undos (id, routing_id, document_id, queue_id, destinations, state,
                 actor_kind, actor_id, started_at)
             VALUES (?1, ?2, ?3, ?4, ?5, 'running', ?6, ?7, ?8)",
            params![
                undo.id,
                undo.routing_id,
                undo.document_id,
                queue_id,
                json!(destinations).to_string(),
                actor.kind().as_str(),
                actor.id(),
                now(),
            ],
        )?;
        transaction.commit()?;
        Ok(UndoBeginning::Begun(undo))
    }

    /// Ends an undo: the document is back in its queue, and each copy that stays
    /// downstream has its incident. `outcomes` has the copies that were not removed, by
    /// id.
    pub fn end_undo(
        &self,
        undo: &Undo,
        outcomes: &HashMap<String, CopyOutcome>,
        person: &PersonActor,
    ) -> Result<(), Error> {
        let mut database = self.database();
        let Database { connection, ids } = &mut *database;
        let transaction = write(connection)?;
        let (at, actor) = (now(), person.actor());
        let document_id = &undo.document_id;

        let told = told(&transaction, undo, outcomes)?;
        let subject = (document_id.as_str(), Some(undo.routing_id.as_str()));
        let copies = settle_copies(&transaction, ids, &at, actor, subject, &told)?;
        let undo_incomplete = IncidentKind::UndoIncomplete;
        incidents::close_about_document(
            &transaction,
            ids,
            &at,
            actor,
            undo_incomplete,
            document_id,
        )?;

        one(transaction.execute(
            "UPDATE routings SET state = 'undone' WHERE id = ?1 AND state = 'done'",
            [&undo.routing_id],
        )?)?;
        let queue_id: String = transaction.query_row(
            "UPDATE undos SET state = 'done', ended_at = ?2 WHERE id = ?1 AND state = 'running'
             RETURNING queue_id",
            [&undo.id, &at],
            |row| row.get(0),
        )?;
        one(transaction.execute(
            "UPDATE documents SET state = 'queued', queue_id = ?2, state_changed_at = ?3
             WHERE id = ?1 AND state = 'routed'",
            [document_id, &queue_id, &at],
        )?)?;
        let event = Event {
            kind: "routing.undone",
            document_id: Some(document_id),
            routing_id: Some(&undo.routing_id),
            revision_id: None,
            data: json!({"undo_id": undo.id, "queue_id": queue_id, "copies": copies}),
        };
        record(&transaction, ids, &at, actor, &event)?;
        transaction.commit()?;
        Ok(())
    }

    /// Closes an undo that did not end: the document stays routed, and an incident asks
    /// a person to start the undo again.
    pub fn stop_undo(
        &self,
        undo: &Undo,
        reason: UndoStop,
        spot: Option<&Spot>,
        actor: &Actor,
    ) -> Result<(), Error> {
        let mut database = self.database();
        let Database { connection, ids } = &mut *database;
        let transaction = write(connection)?;
        let folder = spot.and_then(|spot| spot.folder.as_ref());
        let at = now();
        one(transaction.execute(
            "UPDATE undos SET state = 'incomplete', reason = ?2, reason_destination_id = ?3,
                 reason_chosen_folder = ?4, ended_at = ?5
             WHERE id = ?1 AND state = 'running'",
            params![
                undo.id,
                reason.as_str(),
                spot.map(|spot| &spot.destination_id),
                folder,
                at
            ],
        )?)?;
        let mut data = json!({
            "undo_id": undo.id,
            "code": reason.as_str(),
            "destination_id": spot.map(|spot| &spot.destination_id),
        });
        if let Some(folder) = folder {
            data["chosen_folder"] = folder.as_str().into();
        }
        let event = Event {
            kind: "routing.undo_incomplete",
            document_id: Some(&undo.document_id),
            routing_id: Some(&undo.routing_id),
            revision_id: None,
            data,
        };
        record(&transaction, ids, &at, actor, &event)?;
        let subject = Subject {
            document_id: Some(&undo.document_id),
            routing_id: Some(&undo.routing_id),
            copy: None,
        };
        let kind = IncidentKind::UndoIncomplete;
        incidents::open(&transaction, ids, &at, actor, kind, &subject)?;
        transaction.commit()?;
        Ok(())
    }

    /// The undos that are recorded as running.
    pub fn running_undos(&self) -> Result<Vec<Undo>, Error> {
        let database = self.database();
        let undos = database
            .connection
            .prepare_cached(&format!("{UNDO} ORDER BY id"))?
            .query_map([], Undo::read)?
            .collect::<Result<_, _>>()?;
        Ok(undos)
    }

    /// The undo of a document that is recorded as running.
    pub fn running_undo(&self, document_id: &str) -> Result<Option<Undo>, Error> {
        let database = self.database();
        let undo = database
            .connection
            .query_row(
                &format!("{UNDO} AND document_id = ?1"),
                [document_id],
                Undo::read,
            )
            .optional()?;
        Ok(undo)
    }
}

/// Records which copies a person left, opens an incident for each one that somebody has to
/// correct downstream, and returns what the journal tells of them all. The incidents name
/// this routing, or the one that made the copy.
pub(super) fn settle_copies(
    transaction: &Transaction,
    ids: &mut IdGenerator,
    at: &str,
    actor: &Actor,
    (document_id, routing_id): (&str, Option<&str>),
    told: &[(Delivered, CopyOutcome)],
) -> rusqlite::Result<Vec<Value>> {
    let mut copies = Vec::new();
    for (copy, outcome) in told {
        if *outcome == CopyOutcome::Left {
            leave_copy(transaction, ids, at, document_id, &copy.id, actor)?;
        }
        if !matches!(outcome, CopyOutcome::Removed | CopyOutcome::AlreadyPresent) {
            let subject = Subject {
                document_id: Some(document_id),
                routing_id: Some(routing_id.unwrap_or(&copy.routing_id)),
                copy: Some(copy),
            };
            let kind = IncidentKind::CorrectionNeeded;
            incidents::open(transaction, ids, at, actor, kind, &subject)?;
        }
        let data = json!({
            "copy_id": copy.id,
            "final_name": copy.final_name,
            "outcome": outcome.as_str(),
        });
        let Spot {
            destination_id,
            folder,
        } = copy.spot();
        copies.push(told_at(data, &destination_id, folder.as_deref()));
    }
    Ok(copies)
}

/// The copies that the end of an undo tells of, the first one first: those that stay,
/// and those that this undo removed, or an earlier one of the same routing that did not
/// end.
fn told(
    transaction: &Transaction,
    undo: &Undo,
    outcomes: &HashMap<String, CopyOutcome>,
) -> rusqlite::Result<Vec<(Delivered, CopyOutcome)>> {
    let mut removed = transaction.prepare_cached(
        "SELECT EXISTS (SELECT 1 FROM copies WHERE id = ?1 AND state_changed_at >=
             (SELECT MIN(started_at) FROM undos WHERE routing_id = ?2))
         AND NOT EXISTS (SELECT 1 FROM incidents
             WHERE copy_id = ?1 AND answer = 'removed_there')",
    )?;
    let mut told = Vec::new();
    for copy in delivered(transaction, &undo.document_id)? {
        let outcome = if copy.state == CopyState::Removed {
            let is_by_undo = removed.query_row([&copy.id, &undo.routing_id], |row| row.get(0))?;
            let is_by_undo: bool = is_by_undo;
            is_by_undo.then_some(CopyOutcome::Removed)
        } else {
            // Whatever is not told of stays downstream.
            let known = outcomes.get(&copy.id).copied();
            Some(known.unwrap_or(CopyOutcome::Left))
        };
        told.extend(outcome.map(|outcome| (copy, outcome)));
    }
    Ok(told)
}

/// The last undo of a routing, with the outcomes that its end wrote in the journal.
pub(super) fn last_undo(
    connection: &Connection,
    routing_id: &str,
) -> rusqlite::Result<Option<LastUndo>> {
    let undo = connection
        .query_row(
            "SELECT state, reason, reason_destination_id, actor_id, started_at,
                 reason_chosen_folder FROM undos
             WHERE routing_id = ?1 ORDER BY id DESC LIMIT 1",
            [routing_id],
            |row| {
                Ok(LastUndo {
                    state: row.get(0)?,
                    reason: row.get(1)?,
                    reason_spot: reason_spot(row.get(2)?, row.get(5)?),
                    actor_id: row.get(3)?,
                    started_at: row.get(4)?,
                    copies: Vec::new(),
                })
            },
        )
        .optional()?;
    let Some(mut undo) = undo else {
        return Ok(None);
    };
    let of_undo = "journal_events.kind = 'routing.undone' AND routing_id = ?1";
    undo.copies = told_outcomes(connection, of_undo, routing_id)?;
    Ok(Some(undo))
}

/// What became of each copy, as the journal events that meet this condition tell it.
pub(super) fn told_outcomes(
    connection: &Connection,
    condition: &str,
    value: &str,
) -> rusqlite::Result<Vec<UndoneCopy>> {
    connection
        .prepare_cached(&format!(
            "SELECT json_extract(value, '$.destination_id'), json_extract(value, '$.final_name'),
                 json_extract(value, '$.outcome'),
                 (SELECT consumer FROM steps JOIN copies ON copies.step_id = steps.id
                  WHERE copies.id = json_extract(value, '$.copy_id')),
                 json_extract(value, '$.chosen_folder')
             FROM journal_events, json_each(data, '$.copies')
             WHERE {condition} ORDER BY json_each.key"
        ))?
        .query_map([value], |row| {
            Ok(UndoneCopy {
                spot: Spot {
                    destination_id: row.get(0)?,
                    folder: row.get(4)?,
                },
                final_name: row.get(1)?,
                outcome: row.get(2)?,
                consumer: row.get::<_, Option<String>>(3)?.unwrap_or_default(),
            })
        })?
        .collect()
}
