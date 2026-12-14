//! The moves of a waiting document from one queue to another by an entry that opens it, and
//! the way back: each one transaction, with its journal event.
//!
//! A move changes the queue of the document and nothing else: its state, its hold, its copies,
//! its claim and every time of it stay. `state_changed_at` too, because the periods and the
//! time of a hold count from it.

use rusqlite::{Connection, OptionalExtension, Transaction, params};
use serde_json::json;

use super::ids::IdGenerator;
use super::journal::{Event, record};
use super::routings::{entry_of, one, revision_id};
use super::{Database, Error, Store, now, write};
use crate::auth::{self, Action, PersonActor, Scope};
use crate::config::Config;

/// The open move that put a document in the queue where it waits.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WayBack {
    /// The id of the move.
    pub id: String,
    /// The queue that the document came from. The configuration may not have it any more.
    pub queue_id: String,
    pub entry_id: String,
}

/// What became of the demand to move a document. But for the first answer, nothing changed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Moving {
    Done,
    /// The document does not wait any more, its queue does not offer this entry, or this is
    /// not its way back any more.
    OutOfDate,
    /// Somebody else has the document open.
    Claimed,
    /// The person may not use both queues.
    Forbidden,
    /// Another revision became active meanwhile.
    RevisionChanged,
}

/// A change of queue, once everything allows it.
struct Change<'a> {
    kind: &'a str,
    move_id: &'a str,
    document_id: &'a str,
    from: &'a str,
    to: &'a str,
    entry: (&'a str, &'a str),
}

impl Store {
    /// Moves a waiting document to the queue that this entry of its queue opens.
    pub fn move_document(
        &self,
        document_id: &str,
        entry_id: &str,
        (revision, config): (i64, &Config),
        person: &PersonActor,
    ) -> Result<Moving, Error> {
        let mut database = self.database();
        let Database { connection, ids } = &mut *database;
        let transaction = write(connection)?;
        if revision_id(&transaction, revision)?.is_none() {
            return Ok(Moving::RevisionChanged);
        }
        let Some((from, is_claimed)) = waiting(&transaction, document_id, person)? else {
            return Ok(Moving::OutOfDate);
        };
        let entry = entry_of(config, &from, entry_id);
        let Some((entry, to)) = entry.and_then(|entry| Some((entry, entry.opens.as_ref()?))) else {
            return Ok(Moving::OutOfDate);
        };
        if !may_move(person, [&from, to]) {
            return Ok(Moving::Forbidden);
        }
        if is_claimed {
            return Ok(Moving::Claimed);
        }
        let (id, at, actor) = (ids.next(&transaction)?, now(), person.actor());
        transaction.execute(
            "INSERT INTO moves (id, document_id, from_queue_id, to_queue_id, entry_id, entry_label,
                 actor_kind, actor_id, moved_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
            params![
                id,
                document_id,
                from,
                to,
                entry.id,
                entry.label,
                actor.kind().as_str(),
                actor.id(),
                at,
            ],
        )?;
        let change = Change {
            kind: "document.moved",
            move_id: &id,
            document_id,
            from: &from,
            to,
            entry: (&entry.id, &entry.label),
        };
        change_queue(&transaction, ids, &at, &change, person)?;
        transaction.commit()?;
        Ok(Moving::Done)
    }

    /// Sends a document back to the queue it came from with this move, while that is its way
    /// back and the queue exists.
    pub fn send_back(
        &self,
        document_id: &str,
        move_id: &str,
        (revision, config): (i64, &Config),
        person: &PersonActor,
    ) -> Result<Moving, Error> {
        let mut database = self.database();
        let Database { connection, ids } = &mut *database;
        let transaction = write(connection)?;
        if revision_id(&transaction, revision)?.is_none() {
            return Ok(Moving::RevisionChanged);
        }
        let Some((from, is_claimed)) = waiting(&transaction, document_id, person)? else {
            return Ok(Moving::OutOfDate);
        };
        let way = way_back(&transaction, document_id)?;
        let exists = |id: &str| config.queues.iter().any(|queue| queue.id == id);
        let Some(way) = way.filter(|way| way.id == move_id && exists(&way.queue_id)) else {
            return Ok(Moving::OutOfDate);
        };
        if !may_move(person, [&from, &way.queue_id]) {
            return Ok(Moving::Forbidden);
        }
        if is_claimed {
            return Ok(Moving::Claimed);
        }
        let (at, actor) = (now(), person.actor());
        let entry_label: String = transaction.query_row(
            "UPDATE moves SET returned_at = ?2, returned_actor_kind = ?3, returned_actor_id = ?4
             WHERE id = ?1 AND returned_at IS NULL RETURNING entry_label",
            [move_id, &at, actor.kind().as_str(), actor.id()],
            |row| row.get(0),
        )?;
        let change = Change {
            kind: "document.sent_back",
            move_id,
            document_id,
            from: &from,
            to: &way.queue_id,
            entry: (&way.entry_id, &entry_label),
        };
        change_queue(&transaction, ids, &at, &change, person)?;
        transaction.commit()?;
        Ok(Moving::Done)
    }

    /// Whether this move of the document was taken back, and the document is in the queue where
    /// that put it.
    pub fn is_sent_back(&self, document_id: &str, move_id: &str) -> Result<bool, Error> {
        Ok(self.database().connection.query_row(
            "SELECT EXISTS (SELECT 1 FROM moves JOIN documents ON documents.id = document_id
                 WHERE moves.id = ?1 AND document_id = ?2 AND returned_at IS NOT NULL
                     AND from_queue_id = queue_id)",
            [move_id, document_id],
            |row| row.get(0),
        )?)
    }

    /// The way back of a document from the queue where it waits, if an entry put it there.
    pub fn way_back(&self, document_id: &str) -> Result<Option<WayBack>, Error> {
        Ok(way_back(&self.database().connection, document_id)?)
    }
}

fn may_move(person: &PersonActor, queues: [&str; 2]) -> bool {
    let may = |queue: &&str| auth::may(person.actor(), Action::Move, Scope::Queue(queue));
    queues.iter().all(may)
}

/// The queue of a document that waits, and whether somebody else has it open.
fn waiting(
    connection: &Connection,
    document_id: &str,
    person: &PersonActor,
) -> rusqlite::Result<Option<(String, bool)>> {
    let actor = person.actor();
    connection
        .query_row(
            "SELECT queue_id, EXISTS (SELECT 1 FROM claims WHERE document_id = documents.id
                 AND expires_at > ?2 AND (actor_kind, actor_id) <> (?3, ?4))
             FROM documents WHERE id = ?1 AND state IN ('queued', 'held')",
            params![document_id, now(), actor.kind().as_str(), actor.id()],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .optional()
}

/// The latest open move that leads to the queue of the document. An undo or a return puts the
/// document back in the queue that it left, where its way back is the one it had. When that
/// queue is gone, they put it in the one of its input: no open move leads there, unless an
/// entry did open it for this document.
fn way_back(connection: &Connection, document_id: &str) -> rusqlite::Result<Option<WayBack>> {
    connection
        .prepare_cached(
            "SELECT moves.id, from_queue_id, entry_id FROM moves
             JOIN documents ON documents.id = document_id
             WHERE document_id = ?1 AND returned_at IS NULL AND to_queue_id = queue_id
             ORDER BY moves.id DESC LIMIT 1",
        )?
        .query_row([document_id], |row| {
            Ok(WayBack {
                id: row.get(0)?,
                queue_id: row.get(1)?,
                entry_id: row.get(2)?,
            })
        })
        .optional()
}

/// The queues that the way back of a document leads to, one after the other, from its queue to
/// the one where it started.
pub(super) fn queues_before(
    connection: &Connection,
    document_id: &str,
    queue_id: &str,
) -> rusqlite::Result<Vec<String>> {
    let mut statement = connection.prepare_cached(
        "SELECT from_queue_id, to_queue_id FROM moves
         WHERE document_id = ?1 AND returned_at IS NULL ORDER BY id DESC",
    )?;
    let moves = statement.query_map([document_id], |row| {
        Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
    })?;
    let mut before: Vec<String> = Vec::new();
    for found in moves {
        let (from, to) = found?;
        if before.last().map_or(queue_id, String::as_str) == to {
            before.push(from);
        }
    }
    Ok(before)
}

fn change_queue(
    transaction: &Transaction,
    ids: &mut IdGenerator,
    at: &str,
    change: &Change,
    person: &PersonActor,
) -> rusqlite::Result<()> {
    one(transaction.execute(
        "UPDATE documents SET queue_id = ?3
         WHERE id = ?1 AND queue_id = ?2 AND state IN ('queued', 'held')",
        [change.document_id, change.from, change.to],
    )?)?;
    let (entry_id, entry_label) = change.entry;
    let event = Event {
        kind: change.kind,
        document_id: Some(change.document_id),
        routing_id: None,
        revision_id: None,
        data: json!({
            "move_id": change.move_id,
            "from_queue_id": change.from,
            "to_queue_id": change.to,
            "entry_id": entry_id,
            "entry_label": entry_label,
        }),
    };
    record(transaction, ids, at, person.actor(), &event)
}
