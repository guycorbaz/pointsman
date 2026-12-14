//! The claims that keep two people from triaging the same document.

use std::time::Duration;

use jiff::Timestamp;
use rusqlite::{Connection, OptionalExtension, params};
use serde_json::json;

use super::documents::{COLUMNS, Document};
use super::moves::queues_before;
use super::{Error, Store, stored_time, write};
use crate::auth::Actor;

/// How long a claim lasts unless its page renews it.
pub const LEASE: Duration = Duration::from_secs(5 * 60);

/// What a person sees after a document that left its queue.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GoOn {
    /// The document of this id.
    Document(String),
    /// The queue of this id, where nothing waits for this person.
    Queue(String),
}

impl Store {
    /// Claims the oldest document of a queue that nobody else holds.
    pub fn open_oldest(&self, queue_id: &str, actor: &Actor) -> Result<Option<Document>, Error> {
        self.open_oldest_at(queue_id, actor, Timestamp::now())
    }

    pub(super) fn open_oldest_at(
        &self,
        queue_id: &str,
        actor: &Actor,
        now: Timestamp,
    ) -> Result<Option<Document>, Error> {
        let mut database = self.database();
        let transaction = write(&mut database.connection)?;
        let chosen = self.chosen_documents();
        let oldest = next_free(&transaction, queue_id, &chosen, ("", ""), actor, now)?;
        if let Some(document) = &oldest {
            upsert(&transaction, &document.id, actor, now)?;
        }
        transaction.commit()?;
        Ok(oldest)
    }

    /// Takes or renews the claim of an actor; `false` when somebody else holds it.
    pub fn claim(&self, document_id: &str, actor: &Actor) -> Result<bool, Error> {
        self.claim_at(document_id, actor, Timestamp::now())
    }

    pub(super) fn claim_at(
        &self,
        document_id: &str,
        actor: &Actor,
        now: Timestamp,
    ) -> Result<bool, Error> {
        Ok(upsert(
            &self.database().connection,
            document_id,
            actor,
            now,
        )?)
    }

    /// Goes on in a queue from the place of a document there: releases the claim of the actor
    /// on it, and returns the next one that nobody else holds, starting again with the oldest
    /// after the last. A document that is in another queue by now keeps its claim.
    pub fn skip(
        &self,
        document: &Document,
        queue_id: &str,
        actor: &Actor,
    ) -> Result<Option<String>, Error> {
        let mut database = self.database();
        let transaction = write(&mut database.connection)?;
        transaction.execute(
            "DELETE FROM claims WHERE document_id = ?1 AND actor_kind = ?2 AND actor_id = ?3
                 AND ?4 = (SELECT queue_id FROM documents WHERE id = ?1)",
            params![document.id, actor.kind().as_str(), actor.id(), queue_id],
        )?;
        let chosen = self.chosen_documents();
        let place = (document.taken_at.as_str(), document.id.as_str());
        let now = Timestamp::now();
        let found = next_around(&transaction, queue_id, &chosen, place, actor, now)?;
        transaction.commit()?;
        Ok(found)
    }

    /// Where to go on after a document that was routed or discarded: with the next one of its
    /// queue, in the order of `skip`, or else of the nearest queue that it came from and that
    /// `is_usable` accepts.
    pub fn go_on_after(
        &self,
        document_id: &str,
        actor: &Actor,
        is_usable: impl Fn(&str) -> bool,
    ) -> Result<GoOn, Error> {
        let database = self.database();
        let connection = &database.connection;
        let (queue_id, taken_at): (String, String) = connection.query_row(
            "SELECT queue_id, taken_at FROM documents WHERE id = ?1",
            [document_id],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )?;
        let mut before = queues_before(connection, document_id, &queue_id)?;
        before.retain(|queue| is_usable(queue));
        let chosen = self.chosen_documents();
        let (place, now) = ((taken_at.as_str(), document_id), Timestamp::now());
        for queue in std::iter::once(&queue_id).chain(&before) {
            if let Some(next) = next_around(connection, queue, &chosen, place, actor, now)? {
                return Ok(GoOn::Document(next));
            }
        }
        // Nothing waits: where the document started.
        Ok(GoOn::Queue(before.pop().unwrap_or(queue_id)))
    }

    /// The documents whose entry is chosen, as a JSON array: nobody has to look at them.
    fn chosen_documents(&self) -> String {
        json!(self.reservations().keys().collect::<Vec<_>>()).to_string()
    }
}

/// The first document of a queue after a place in its order, or before it when there is none
/// after.
fn next_around(
    connection: &Connection,
    queue_id: &str,
    chosen: &str,
    place: (&str, &str),
    actor: &Actor,
    now: Timestamp,
) -> rusqlite::Result<Option<String>> {
    let next = |after| next_free(connection, queue_id, chosen, after, actor, now);
    let found = match next(place)? {
        Some(found) => Some(found),
        None => next(("", ""))?,
    };
    Ok(found.map(|document| document.id))
}

/// The first document of a queue after a place in its order, given as time and id,
/// that no other actor holds and that no routing sends or is about to send.
fn next_free(
    connection: &Connection,
    queue_id: &str,
    chosen: &str,
    after: (&str, &str),
    actor: &Actor,
    now: Timestamp,
) -> rusqlite::Result<Option<Document>> {
    connection
        .query_row(
            &format!(
                "SELECT {COLUMNS} FROM documents
                 WHERE queue_id = ?1 AND state IN ('queued', 'held') AND (taken_at, id) > (?2, ?3)
                   AND id NOT IN (SELECT value FROM json_each(?7))
                   AND NOT EXISTS (
                       SELECT 1 FROM claims WHERE document_id = documents.id
                       AND expires_at > ?4 AND (actor_kind, actor_id) <> (?5, ?6))
                 ORDER BY taken_at, id LIMIT 1"
            ),
            params![
                queue_id,
                after.0,
                after.1,
                stored_time(now),
                actor.kind().as_str(),
                actor.id(),
                chosen,
            ],
            Document::read,
        )
        .optional()
}

/// The start of a claim stays while its holder renews it before it expires.
fn upsert(
    connection: &Connection,
    document_id: &str,
    actor: &Actor,
    now: Timestamp,
) -> rusqlite::Result<bool> {
    let changed = connection.execute(
        "INSERT INTO claims (document_id, actor_kind, actor_id, taken_at, expires_at)
         VALUES (?1, ?2, ?3, ?4, ?5)
         ON CONFLICT (document_id) DO UPDATE SET
             taken_at = iif(expires_at > ?4, taken_at, excluded.taken_at),
             expires_at = excluded.expires_at,
             actor_kind = excluded.actor_kind,
             actor_id = excluded.actor_id
         WHERE expires_at <= ?4 OR (actor_kind, actor_id) = (?2, ?3)",
        params![
            document_id,
            actor.kind().as_str(),
            actor.id(),
            stored_time(now),
            stored_time(now + LEASE),
        ],
    )?;
    Ok(changed == 1)
}
