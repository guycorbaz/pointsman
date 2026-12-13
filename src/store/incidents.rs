//! What a person must look at: the copies whose records somebody has to correct, and the
//! undos that did not end.
//!
//! Every opening and closing commits in the transaction of the change that causes it,
//! with its journal event.

use rusqlite::{OptionalExtension, Transaction, params};
use serde_json::{Value, json};

use super::ids::IdGenerator;
use super::journal::{Event, record};
use super::routings::{CopyState, Delivered, states};
use super::{Database, Error, Store, now, write};
use crate::auth::{Actor, PersonActor};

states!(IncidentKind {
    /// A copy stays downstream, and the records of its receiver are wrong.
    CorrectionNeeded "correction_needed",
    UndoIncomplete "undo_incomplete",
});

states!(
    /// What a person says of a copy that stayed downstream.
    SettledAs {
        RemovedThere "removed_there",
        KeptThere "kept_there",
    }
);

/// An incident that nobody closed yet.
#[derive(Clone, Debug)]
pub struct Incident {
    pub id: String,
    pub kind: IncidentKind,
    pub document_id: String,
    pub document_name: String,
    /// The queue of the document, or the one it left.
    pub queue_id: String,
    /// Whether the document waits in this queue.
    pub is_queued: bool,
    pub routing_id: Option<String>,
    /// The destination of the copy, or the one that stopped an undo.
    pub destination_id: Option<String>,
    pub copy: Option<IncidentCopy>,
    /// UTC, RFC 3339.
    pub opened_at: String,
}

/// The copy that an incident is about.
#[derive(Clone, Debug)]
pub struct IncidentCopy {
    pub final_name: String,
    pub state: CopyState,
    /// As the destination was described when it received the copy.
    pub consumer: String,
}

/// What became of an answer to an incident.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Settling {
    Done,
    /// It was closed meanwhile.
    AlreadyClosed,
    /// There is no such incident, or it is not about a copy.
    NotFound,
}

/// What an incident is about.
pub(super) struct Subject<'a> {
    pub document_id: &'a str,
    pub routing_id: &'a str,
    pub copy: Option<&'a Delivered>,
}

impl Store {
    /// The open incidents, the oldest first.
    pub fn open_incidents(&self) -> Result<Vec<Incident>, Error> {
        let database = self.database();
        let mut statement = database.connection.prepare_cached(
            "SELECT incidents.id, incidents.kind, incidents.document_id, original_name, queue_id,
                 documents.state IN ('queued', 'held', 'routing'), incidents.routing_id,
                 coalesce(incidents.destination_id, (SELECT reason_destination_id FROM undos
                     WHERE undos.routing_id = incidents.routing_id ORDER BY undos.id DESC LIMIT 1)),
                 opened_at, copies.final_name, copies.state,
                 (SELECT consumer FROM steps WHERE steps.id = copies.step_id)
             FROM incidents JOIN documents ON documents.id = incidents.document_id
             LEFT JOIN copies ON copies.id = incidents.copy_id
             WHERE closed_at IS NULL ORDER BY opened_at, incidents.id",
        )?;
        let incidents = statement
            .query_map([], |row| {
                let name: Option<String> = row.get(9)?;
                Ok(Incident {
                    id: row.get(0)?,
                    kind: row.get(1)?,
                    document_id: row.get(2)?,
                    document_name: row.get(3)?,
                    queue_id: row.get(4)?,
                    is_queued: row.get(5)?,
                    routing_id: row.get(6)?,
                    destination_id: row.get(7)?,
                    opened_at: row.get(8)?,
                    copy: match name {
                        Some(final_name) => Some(IncidentCopy {
                            final_name,
                            state: row.get(10)?,
                            consumer: row.get::<_, Option<String>>(11)?.unwrap_or_default(),
                        }),
                        None => None,
                    },
                })
            })?
            .collect::<Result<_, _>>()?;
        Ok(incidents)
    }

    /// The queue of the document of each open incident, and how many there are.
    pub fn open_incident_counts(&self) -> Result<Vec<(String, u64)>, Error> {
        let database = self.database();
        let counts = database
            .connection
            .prepare_cached(
                "SELECT queue_id, COUNT(*) FROM incidents
                 JOIN documents ON documents.id = document_id
                 WHERE closed_at IS NULL GROUP BY queue_id",
            )?
            .query_map([], |row| {
                Ok((row.get(0)?, row.get::<_, i64>(1)?.unsigned_abs()))
            })?
            .collect::<Result<_, _>>()?;
        Ok(counts)
    }

    /// The document of an incident, open or not, and the queue of this document.
    pub fn incident_document(&self, id: &str) -> Result<Option<(String, String)>, Error> {
        let database = self.database();
        let found = database
            .connection
            .query_row(
                "SELECT documents.id, queue_id FROM incidents
                 JOIN documents ON documents.id = document_id WHERE incidents.id = ?1",
                [id],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .optional()?;
        Ok(found)
    }

    /// Closes an incident about a copy with the answer of a person. A copy that was
    /// removed there no longer counts as delivered.
    pub fn settle_incident(
        &self,
        id: &str,
        answer: SettledAs,
        person: &PersonActor,
    ) -> Result<Settling, Error> {
        let mut database = self.database();
        let Database { connection, ids } = &mut *database;
        let transaction = write(connection)?;
        let found: Option<(Option<String>, bool)> = transaction
            .query_row(
                "SELECT copy_id, closed_at IS NULL FROM incidents WHERE id = ?1",
                [id],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .optional()?;
        let copy_id = match found {
            Some((Some(copy_id), true)) => copy_id,
            Some((Some(_), false)) => return Ok(Settling::AlreadyClosed),
            _ => return Ok(Settling::NotFound),
        };
        let at = now();
        if answer == SettledAs::RemovedThere {
            transaction.execute(
                "UPDATE copies SET state = 'removed', state_changed_at = ?2
                 WHERE id = ?1 AND state <> 'removed'",
                [&copy_id, &at],
            )?;
        }
        let closing = ("id", id);
        close(
            &transaction,
            ids,
            &at,
            person.actor(),
            closing,
            Some(answer),
        )?;
        transaction.commit()?;
        Ok(Settling::Done)
    }
}

/// Opens an incident, unless the same one is open or, about a copy, was answered by a
/// person. One that Pointsman closed by itself opens again.
pub(super) fn open(
    transaction: &Transaction,
    ids: &mut IdGenerator,
    at: &str,
    actor: &Actor,
    kind: IncidentKind,
    subject: &Subject,
) -> rusqlite::Result<()> {
    let copy_id = subject.copy.map(|copy| &copy.id);
    let destination_id = subject.copy.map(|copy| &copy.destination_id);
    let is_known: bool = transaction.query_row(
        "SELECT EXISTS (SELECT 1 FROM incidents
         WHERE kind = ?1 AND document_id = ?2 AND copy_id IS ?3
           AND (closed_at IS NULL OR answer IS NOT NULL))",
        params![kind.as_str(), subject.document_id, copy_id],
        |row| row.get(0),
    )?;
    if is_known {
        return Ok(());
    }
    let id = ids.next(transaction)?;
    transaction.execute(
        "INSERT INTO incidents (id, kind, document_id, routing_id, copy_id, destination_id, opened_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
        params![
            id,
            kind.as_str(),
            subject.document_id,
            subject.routing_id,
            copy_id,
            destination_id,
            at
        ],
    )?;
    let event = Event {
        kind: "incident.opened",
        document_id: Some(subject.document_id),
        routing_id: Some(subject.routing_id),
        revision_id: None,
        data: json!({
            "incident_id": id,
            "kind": kind.as_str(),
            "copy_id": copy_id,
            "destination_id": destination_id,
        }),
    };
    record(transaction, ids, at, actor, &event)
}

/// Closes the incidents about a copy that nobody has to correct any more.
pub(super) fn close_about_copy(
    transaction: &Transaction,
    ids: &mut IdGenerator,
    at: &str,
    actor: &Actor,
    copy_id: &str,
) -> rusqlite::Result<()> {
    close(transaction, ids, at, actor, ("copy_id", copy_id), None)
}

/// Closes the incident of an undo that did not end, once one ends.
pub(super) fn close_undo(
    transaction: &Transaction,
    ids: &mut IdGenerator,
    at: &str,
    actor: &Actor,
    document_id: &str,
) -> rusqlite::Result<()> {
    let of_document = ("kind = 'undo_incomplete' AND document_id", document_id);
    close(transaction, ids, at, actor, of_document, None)
}

/// Closes the open incidents where `column` has this value.
fn close(
    transaction: &Transaction,
    ids: &mut IdGenerator,
    at: &str,
    actor: &Actor,
    (column, value): (&str, &str),
    answer: Option<SettledAs>,
) -> rusqlite::Result<()> {
    let answer = answer.map(SettledAs::as_str);
    let open: Vec<(String, Option<String>, Option<String>, Value)> = transaction
        .prepare_cached(&format!(
            "SELECT id, document_id, routing_id, kind, copy_id, destination_id FROM incidents
             WHERE {column} = ?1 AND closed_at IS NULL ORDER BY id"
        ))?
        .query_map([value], |row| {
            let id: String = row.get(0)?;
            let data = json!({
                "incident_id": id,
                "kind": row.get::<_, String>(3)?,
                "copy_id": row.get::<_, Option<String>>(4)?,
                "destination_id": row.get::<_, Option<String>>(5)?,
                "answer": answer,
            });
            Ok((id, row.get(1)?, row.get(2)?, data))
        })?
        .collect::<Result<_, _>>()?;
    for (id, document_id, routing_id, data) in open {
        transaction.execute(
            "UPDATE incidents SET closed_at = ?2, closed_actor_kind = ?3, closed_actor_id = ?4,
                 answer = ?5
             WHERE id = ?1",
            params![id, at, actor.kind().as_str(), actor.id(), answer],
        )?;
        let event = Event {
            kind: "incident.resolved",
            document_id: document_id.as_deref(),
            routing_id: routing_id.as_deref(),
            revision_id: None,
            data,
        };
        record(transaction, ids, at, actor, &event)?;
    }
    Ok(())
}
