//! What a person must look at: the copies whose records somebody has to correct or that
//! nobody took, the routings and the undos that did not end well, and the failed snapshots
//! and purges.
//!
//! Every opening and closing commits in the transaction of the change that causes it,
//! with its journal event.

use rusqlite::{OptionalExtension, Transaction, params};
use serde_json::{Value, json};

use super::history::reason_spot;
use super::ids::IdGenerator;
use super::journal::{Event, record};
use super::mail;
use super::routings::{CopyState, Delivered, Spot, states};
use super::{Database, Error, Store, now, write};
use crate::auth::{Actor, PersonActor};

states!(IncidentKind {
    /// A copy stays downstream, and the records of its receiver are wrong.
    CorrectionNeeded "correction_needed",
    UndoIncomplete "undo_incomplete",
    /// The document waits: its last routing was refused, failed or was cut short.
    RouteNotCompleted "route_not_completed",
    /// The routing runs longer than its deadlines allow.
    RoutingOverdue "routing_overdue",
    /// A copy is still there after the delay of its destination.
    CopyNotTaken "copy_not_taken",
    SnapshotFailed "snapshot_failed",
    PurgeFailed "purge_failed",
});

impl IncidentKind {
    #[cfg(test)]
    pub const ALL: [Self; 7] = [
        Self::CorrectionNeeded,
        Self::UndoIncomplete,
        Self::RouteNotCompleted,
        Self::RoutingOverdue,
        Self::CopyNotTaken,
        Self::SnapshotFailed,
        Self::PurgeFailed,
    ];
}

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
    /// `None` when it is about Pointsman itself.
    pub document: Option<IncidentDocument>,
    pub routing_id: Option<String>,
    /// The destination of the copy, or the one that stopped an undo.
    pub spot: Option<Spot>,
    pub copy: Option<IncidentCopy>,
    /// UTC, RFC 3339.
    pub opened_at: String,
}

/// The document that an incident is about.
#[derive(Clone, Debug)]
pub struct IncidentDocument {
    pub id: String,
    pub name: String,
    /// Its queue, or the one it left.
    pub queue_id: String,
    /// Whether it waits in this queue.
    pub is_queued: bool,
}

/// The copy that an incident is about.
#[derive(Clone, Debug)]
pub struct IncidentCopy {
    pub final_name: String,
    pub state: CopyState,
    /// As the destination was described when it received the copy.
    pub consumer: String,
    /// UTC, RFC 3339.
    pub published_at: String,
}

/// What became of an answer to an incident.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Settling {
    Done,
    /// It was closed meanwhile.
    AlreadyClosed,
    /// There is no such incident, or it does not take this answer.
    NotFound,
}

/// What an incident is about: Pointsman itself when there is nothing.
#[derive(Default)]
pub(super) struct Subject<'a> {
    pub document_id: Option<&'a str>,
    pub routing_id: Option<&'a str>,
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
                 (SELECT consumer FROM steps WHERE steps.id = copies.step_id), published_at,
                 iif(copy_id IS NULL, (SELECT reason_chosen_folder FROM undos
                     WHERE undos.routing_id = incidents.routing_id ORDER BY undos.id DESC LIMIT 1),
                     copies.chosen_folder)
             FROM incidents LEFT JOIN documents ON documents.id = incidents.document_id
             LEFT JOIN copies ON copies.id = incidents.copy_id
             WHERE closed_at IS NULL ORDER BY opened_at, incidents.id",
        )?;
        let incidents = statement
            .query_map([], |row| {
                let document: Option<String> = row.get(2)?;
                let name: Option<String> = row.get(9)?;
                Ok(Incident {
                    id: row.get(0)?,
                    kind: row.get(1)?,
                    document: match document {
                        Some(id) => Some(IncidentDocument {
                            id,
                            name: row.get(3)?,
                            queue_id: row.get(4)?,
                            is_queued: row.get(5)?,
                        }),
                        None => None,
                    },
                    routing_id: row.get(6)?,
                    spot: reason_spot(row.get(7)?, row.get(13)?),
                    opened_at: row.get(8)?,
                    copy: match name {
                        Some(final_name) => Some(IncidentCopy {
                            final_name,
                            state: row.get(10)?,
                            consumer: row.get::<_, Option<String>>(11)?.unwrap_or_default(),
                            published_at: row.get(12)?,
                        }),
                        None => None,
                    },
                })
            })?
            .collect::<Result<_, _>>()?;
        Ok(incidents)
    }

    /// How many incidents are open about the documents of each queue, and, without a
    /// queue, about Pointsman itself.
    pub fn open_incident_counts(&self) -> Result<Vec<(Option<String>, u64)>, Error> {
        let database = self.database();
        let counts = database
            .connection
            .prepare_cached(
                "SELECT queue_id, COUNT(*) FROM incidents
                 LEFT JOIN documents ON documents.id = document_id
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
    /// removed there no longer counts as delivered. One that was not taken can only stay:
    /// when it goes, Pointsman sees it.
    pub fn settle_incident(
        &self,
        id: &str,
        answer: SettledAs,
        person: &PersonActor,
    ) -> Result<Settling, Error> {
        let mut database = self.database();
        let Database { connection, ids } = &mut *database;
        let transaction = write(connection)?;
        let found: Option<(IncidentKind, Option<String>, bool)> = transaction
            .query_row(
                "SELECT kind, copy_id, closed_at IS NULL FROM incidents WHERE id = ?1",
                [id],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
            )
            .optional()?;
        let copy_id = match found {
            Some((IncidentKind::CopyNotTaken, ..)) if answer != SettledAs::KeptThere => {
                return Ok(Settling::NotFound);
            }
            Some((_, Some(copy_id), true)) => copy_id,
            Some((_, Some(_), false)) => return Ok(Settling::AlreadyClosed),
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
/// person. One that Pointsman closed by itself opens again. Its email, when it sends one, is
/// written here, so that no incident opens without it.
pub(super) fn open(
    transaction: &Transaction,
    ids: &mut IdGenerator,
    at: &str,
    actor: &Actor,
    kind: IncidentKind,
    subject: &Subject,
) -> rusqlite::Result<()> {
    let copy_id = subject.copy.map(|copy| &copy.id);
    let spot = subject.copy.map(Delivered::spot);
    let destination_id = spot.as_ref().map(|spot| &spot.destination_id);
    let is_known: bool = transaction.query_row(
        "SELECT EXISTS (SELECT 1 FROM incidents
         WHERE kind = ?1 AND document_id IS ?2 AND copy_id IS ?3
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
    mail::enqueue(transaction, ids, at, &id, kind)?;
    let mut data = json!({
        "incident_id": id,
        "kind": kind.as_str(),
        "copy_id": copy_id,
        "destination_id": destination_id,
    });
    if let Some(folder) = spot.as_ref().and_then(|spot| spot.folder.as_ref()) {
        data["chosen_folder"] = folder.as_str().into();
    }
    let event = Event {
        kind: "incident.opened",
        document_id: subject.document_id,
        routing_id: subject.routing_id,
        revision_id: None,
        data,
    };
    record(transaction, ids, at, actor, &event)
}

/// Closes the incidents that a copy no longer has in its new state: every one once it is
/// removed, and otherwise the one that says it was not taken.
pub(super) fn follow_copy(
    transaction: &Transaction,
    ids: &mut IdGenerator,
    at: &str,
    actor: &Actor,
    copy_id: &str,
    state: CopyState,
) -> rusqlite::Result<()> {
    let of_copy = match state {
        CopyState::Present => return Ok(()),
        CopyState::Removed => "copy_id",
        CopyState::Gone | CopyState::Changed | CopyState::Left => {
            "kind = 'copy_not_taken' AND copy_id"
        }
    };
    close(transaction, ids, at, actor, (of_copy, copy_id), None)
}

/// Closes the correction of a copy that is wanted where it is.
pub(super) fn close_correction(
    transaction: &Transaction,
    ids: &mut IdGenerator,
    at: &str,
    actor: &Actor,
    copy_id: &str,
) -> rusqlite::Result<()> {
    let of_copy = ("kind = 'correction_needed' AND copy_id", copy_id);
    close(transaction, ids, at, actor, of_copy, None)
}

/// Closes the incidents of this kind about a document.
pub(super) fn close_about_document(
    transaction: &Transaction,
    ids: &mut IdGenerator,
    at: &str,
    actor: &Actor,
    kind: IncidentKind,
    document_id: &str,
) -> rusqlite::Result<()> {
    let column = format!("kind = '{}' AND document_id", kind.as_str());
    let of_document = (column.as_str(), document_id);
    close(transaction, ids, at, actor, of_document, None)
}

/// Closes the incident of this kind about Pointsman itself.
pub(super) fn close_about_itself(
    transaction: &Transaction,
    ids: &mut IdGenerator,
    at: &str,
    actor: &Actor,
    kind: IncidentKind,
) -> rusqlite::Result<()> {
    close(transaction, ids, at, actor, ("kind", kind.as_str()), None)
}

/// Closes the open incidents where `column` has this value.
pub(super) fn close(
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
            "SELECT id, document_id, routing_id, kind, copy_id, destination_id,
                 (SELECT chosen_folder FROM copies WHERE copies.id = copy_id) FROM incidents
             WHERE {column} = ?1 AND closed_at IS NULL ORDER BY id"
        ))?
        .query_map([value], |row| {
            let id: String = row.get(0)?;
            let folder: Option<String> = row.get(6)?;
            let mut data = json!({
                "incident_id": id,
                "kind": row.get::<_, String>(3)?,
                "copy_id": row.get::<_, Option<String>>(4)?,
                "destination_id": row.get::<_, Option<String>>(5)?,
                "answer": answer,
            });
            if let Some(folder) = folder {
                data["chosen_folder"] = folder.into();
            }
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
        mail::cancel(transaction, &id)?;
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
