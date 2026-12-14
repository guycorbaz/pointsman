//! The documents and what is counted about them.

use std::collections::BTreeMap;
use std::path::PathBuf;

use jiff::Timestamp;
use rusqlite::{Connection, OptionalExtension, Row, params};
use serde_json::json;

use super::journal::{Event, record};
use super::routings::{Reservations, RoutingState, documents_needing};
use super::{Database, Error, Revision, Store, now, stored_time, write};
use crate::auth::Actor;
use crate::config::{Code, Config, Finding};

/// Folder of the document files in the data folder, each named after its document.
pub const DOCUMENTS_FOLDER: &str = "documents";

macro_rules! in_queue {
    () => {
        "('queued', 'held', 'routing')"
    };
}

/// Whether a person took the document of this table out of its queue and did not return it,
/// as an SQL condition: an expired original does not tell.
macro_rules! is_discarded {
    ($table:literal) => {
        concat!(
            "EXISTS (SELECT 1 FROM discards AS open_discard
                 WHERE open_discard.document_id = ",
            $table,
            ".id AND open_discard.returned_at IS NULL)"
        )
    };
}

/// Whether the document of this table was sent, as an SQL condition.
macro_rules! is_sent {
    ($table:literal) => {
        concat!(
            "(",
            $table,
            ".state = 'routed' OR ",
            $table,
            ".state = 'expired' AND NOT ",
            $crate::store::documents::is_discarded!($table),
            ")"
        )
    };
}
pub(super) use {is_discarded, is_sent};

/// Whether a document in a queue has a copy that a routing later than its latest undone
/// one delivered, as an SQL condition: an undo already told of the earlier copies.
macro_rules! partly_delivered {
    () => {
        "state IN ('queued', 'held') AND EXISTS (SELECT 1 FROM copies
             JOIN routings AS maker ON maker.id = copies.routing_id
             WHERE copies.document_id = documents.id AND copies.state <> 'removed'
               AND NOT EXISTS (SELECT 1 FROM routings AS undone
                   WHERE undone.document_id = documents.id AND undone.state = 'undone'
                     AND (undone.started_at, undone.id) >= (maker.started_at, maker.id)))"
    };
}

/// The states in which a document still needs its queue, as an SQL list.
pub(super) const IN_QUEUE: &str = in_queue!();

/// A document in a queue.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Document {
    pub id: String,
    pub queue_id: String,
    pub input_id: String,
    pub original_name: String,
    pub size: u64,
    /// UTC, RFC 3339.
    pub taken_at: String,
    /// Why it waits for a person, when it is held.
    pub hold: Option<Hold>,
    /// Whether a routing sends it now.
    pub routing: bool,
    /// Whether a destination received it, or had it already, although no routing of it
    /// is done. Copies that stayed after an undo do not count.
    pub partly_delivered: bool,
    /// Whether copies stayed after an undo, and none was delivered since.
    pub undone: bool,
    /// How its last routing ended.
    pub last_outcome: Option<RoutingState>,
}

/// Why a document is held.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Hold {
    Duplicate(Duplicate),
    /// The same content was routed or discarded, last at this time, by a document that left
    /// the history since.
    SeenBefore {
        /// UTC, RFC 3339.
        last_at: String,
    },
    /// Pointsman came back from a snapshot taken at this time, and may have routed the
    /// document since.
    Restored {
        /// UTC, RFC 3339.
        snapshot_at: String,
    },
}

/// The earlier document that has the same content.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Duplicate {
    pub earlier_id: String,
    pub earlier_name: String,
    /// The queue of the earlier document, while it is in one.
    pub earlier_queue_id: Option<String>,
    /// The discard of the earlier document, while it is discarded.
    pub earlier_discard_id: Option<String>,
}

pub(super) const DUPLICATE: &str = "duplicate";
pub(super) const RESTORED: &str = "restored";

/// The id of the document that a duplicate names, as an SQL expression: the one that was
/// found when it was held, unless that one is discarded since and another one was routed.
macro_rules! earlier {
    () => {
        concat!(
            "coalesce((SELECT routed.id FROM documents AS named
                 JOIN documents AS routed ON routed.fingerprint = named.fingerprint
                     AND (routed.state = 'routing' OR ",
            is_sent!("routed"),
            ") AND routed.id <> documents.id
                 WHERE named.id = documents.duplicate_of AND ",
            is_discarded!("named"),
            " ORDER BY routed.taken_at DESC, routed.id DESC LIMIT 1), documents.duplicate_of)"
        )
    };
}

/// What `Document::read` reads, in its order. The hold after a restore began with its
/// event, also when the document was discarded and returned since, or with the return that
/// held it; the last restore before holds the time of the snapshot.
pub(super) const COLUMNS: &str = concat!(
    "id, queue_id, input_id, original_name, size, taken_at,
     iif(held_reason = 'duplicate', ",
    earlier!(),
    ", NULL),
     (SELECT earlier.original_name FROM documents AS earlier
      WHERE earlier.id = ",
    earlier!(),
    "),
     (SELECT earlier.queue_id FROM documents AS earlier
      WHERE earlier.id = ",
    earlier!(),
    " AND earlier.state IN ",
    in_queue!(),
    "),
     iif(held_reason = 'restored', coalesce(
         (SELECT json_extract(data, '$.snapshot_at') FROM journal_events
          WHERE kind = 'system.restored' AND at <= coalesce(
              (SELECT held.at FROM journal_events AS held
               WHERE held.document_id = documents.id
                 AND (held.kind = 'document.held'
                     AND json_extract(held.data, '$.reason') = 'restored'
                   OR held.kind = 'document.returned'
                     AND json_extract(held.data, '$.held_reason') = 'restored'
                     AND (SELECT discards.held_reason FROM discards WHERE discards.id =
                         json_extract(held.data, '$.discard_id')) IS NULL)
               ORDER BY held.id DESC LIMIT 1),
              documents.state_changed_at)
          ORDER BY at DESC, id DESC LIMIT 1),
         state_changed_at), NULL),
     state = 'routing',
     ",
    partly_delivered!(),
    ",
     (SELECT routings.state FROM routings WHERE routings.document_id = documents.id
      ORDER BY started_at DESC, id DESC LIMIT 1),
     state IN ('queued', 'held')
     AND EXISTS (SELECT 1 FROM copies
         WHERE copies.document_id = documents.id AND copies.state <> 'removed')
     AND EXISTS (SELECT 1 FROM routings
         WHERE routings.document_id = documents.id AND routings.state = 'undone'),
     (SELECT discards.id FROM discards
      WHERE discards.returned_at IS NULL AND discards.document_id = ",
    earlier!(),
    "),
     iif(held_reason = 'duplicate', coalesce((SELECT last_at FROM fingerprints
         WHERE fingerprints.fingerprint = documents.fingerprint), taken_at), NULL)"
);

impl Document {
    pub(super) fn read(row: &Row) -> rusqlite::Result<Self> {
        let partly_delivered = row.get(11)?;
        Ok(Self {
            id: row.get(0)?,
            queue_id: row.get(1)?,
            input_id: row.get(2)?,
            original_name: row.get(3)?,
            size: row.get::<_, i64>(4)?.unsigned_abs(),
            taken_at: row.get(5)?,
            hold: match (row.get(6)?, row.get(9)?, row.get(15)?) {
                (Some(earlier_id), ..) => Some(Hold::Duplicate(Duplicate {
                    earlier_id,
                    earlier_name: row.get(7)?,
                    earlier_queue_id: row.get(8)?,
                    earlier_discard_id: row.get(14)?,
                })),
                (None, Some(snapshot_at), _) => Some(Hold::Restored { snapshot_at }),
                (None, None, Some(last_at)) => Some(Hold::SeenBefore { last_at }),
                (None, None, None) => None,
            },
            routing: row.get(10)?,
            partly_delivered,
            undone: row.get::<_, bool>(13)? && !partly_delivered,
            last_outcome: row.get(12)?,
        })
    }
}

/// In two parts, so that each uses its own index. One whose original expired is no reason to
/// delete a source: it would be the last copy.
pub(super) const EARLIER_DOCUMENTS: &str = "
    SELECT id, fingerprint, 0 AS reappeared FROM documents
    WHERE source_path = ?1 AND source_size = ?2 AND source_mtime_ns = ?3
      AND source_deleted_at IS NULL AND state <> 'expired'
    UNION ALL
    SELECT id, fingerprint, 1 FROM documents
    WHERE source_path = ?1 AND source_size = ?2 AND source_mtime_ns = ?3
      AND source_deleted_at >= ?4 AND state <> 'expired'
    ORDER BY reappeared, id DESC";

/// Where a document is.
#[derive(Debug, PartialEq, Eq)]
pub enum Place {
    InQueue(Document),
    /// A person took it out of this queue, and did not return it.
    Discarded {
        queue_id: String,
        discard_id: String,
    },
    /// It left the queue of this id.
    Left(String),
}

/// How a source file looked: what tells a changed file from the same one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SourceVersion {
    pub size: u64,
    /// Nanoseconds since the Unix epoch.
    pub modified_ns: i64,
}

/// A file whose verified copy is in place, ready to become a document.
pub struct NewDocument<'a> {
    pub id: &'a str,
    /// The revision that gave the input and its queue.
    pub revision: i64,
    pub input_id: &'a str,
    pub queue_id: &'a str,
    pub original_name: &'a str,
    pub source_path: &'a str,
    pub source: SourceVersion,
    pub fingerprint: &'a str,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Taking {
    Taken,
    /// Another revision became active: the queue may not exist any more.
    RevisionChanged,
}

/// A document that a source was taken as.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Earlier {
    pub id: String,
    pub fingerprint: String,
    /// Whether the source was deleted since, and came back. Otherwise it is still to
    /// delete.
    pub reappeared: bool,
}

/// What a queue holds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Waiting {
    pub count: u64,
    /// How many of them are held.
    pub held: u64,
    /// How many of these are held since a restore.
    pub restored: u64,
    /// How many are partly delivered.
    pub partial: u64,
    /// When the oldest document was taken.
    pub oldest: Option<Timestamp>,
}

impl Store {
    pub fn documents_folder(&self) -> PathBuf {
        self.data_folder().join(DOCUMENTS_FOLDER)
    }

    /// Reserves the id of a document, whose file is named before its row exists.
    pub fn new_document_id(&self) -> Result<String, Error> {
        let mut database = self.database();
        let Database { connection, ids } = &mut *database;
        let transaction = write(connection)?;
        Ok(ids.next(&transaction)?)
    }

    /// Adds a document to its queue, with its journal events. It is held when an earlier
    /// document has the same content, or when the index of the fingerprints has it. It names
    /// the latest of these documents in the history, but a discarded one only when there is
    /// no other.
    pub fn take_document(&self, document: &NewDocument) -> Result<Taking, Error> {
        let mut database = self.database();
        let Database { connection, ids } = &mut *database;
        let transaction = write(connection)?;
        let revision_id: Option<String> = transaction
            .query_row(
                "SELECT id FROM config_revisions WHERE number = ?1
                 AND number = (SELECT MAX(number) FROM config_revisions)",
                [document.revision],
                |row| row.get(0),
            )
            .optional()?;
        let Some(revision_id) = revision_id else {
            return Ok(Taking::RevisionChanged);
        };
        let is_duplicate: bool = transaction.query_row(
            "SELECT EXISTS (SELECT 1 FROM documents WHERE fingerprint = ?1 AND state <> 'expired')
                 OR EXISTS (SELECT 1 FROM fingerprints WHERE fingerprint = ?1)",
            [document.fingerprint],
            |row| row.get(0),
        )?;
        let duplicate_of: Option<String> = transaction
            .query_row(
                concat!(
                    "SELECT id FROM documents WHERE ?2 AND fingerprint = ?1 ORDER BY ",
                    is_discarded!("documents"),
                    ", taken_at DESC, id DESC LIMIT 1"
                ),
                params![document.fingerprint, is_duplicate],
                |row| row.get(0),
            )
            .optional()?;
        let held_reason = is_duplicate.then_some(DUPLICATE);
        let state = if held_reason.is_some() {
            "held"
        } else {
            "queued"
        };
        let at = now();
        transaction.execute(
            "INSERT INTO documents
                 (id, state, queue_id, input_id, original_name, size, fingerprint, source_path,
                  source_size, source_mtime_ns, revision_id, taken_at, state_changed_at,
                  held_reason, duplicate_of)
             VALUES (?1, ?11, ?2, ?3, ?4, ?5, ?6, ?7, ?5, ?8, ?9, ?10, ?10, ?12, ?13)",
            params![
                document.id,
                document.queue_id,
                document.input_id,
                document.original_name,
                document.source.size.cast_signed(),
                document.fingerprint,
                document.source_path,
                document.source.modified_ns,
                revision_id,
                at,
                state,
                held_reason,
                duplicate_of,
            ],
        )?;
        let mut event = Event {
            kind: "document.taken",
            document_id: Some(document.id),
            routing_id: None,
            revision_id: Some(&revision_id),
            data: json!({
                "input_id": document.input_id,
                "queue_id": document.queue_id,
                "original_name": document.original_name,
                "size": document.source.size,
                "fingerprint": document.fingerprint,
                "state": state,
            }),
        };
        if is_duplicate {
            event.data["held_reason"] = DUPLICATE.into();
            event.data["duplicate_of"] = duplicate_of.as_deref().into();
        }
        record(&transaction, ids, &at, &Actor::intake(), &event)?;
        if is_duplicate {
            let event = Event {
                kind: "document.held",
                document_id: Some(document.id),
                routing_id: None,
                revision_id: None,
                data: json!({"reason": DUPLICATE, "duplicate_of": duplicate_of}),
            };
            record(&transaction, ids, &at, &Actor::intake(), &event)?;
        }
        transaction.commit()?;
        Ok(Taking::Taken)
    }

    /// The documents taken from this version of a source: first those whose source is
    /// still to delete, then those whose source was deleted since this time, the latest
    /// first. `None` leaves out the second kind.
    pub fn earlier_documents(
        &self,
        source_path: &str,
        source: SourceVersion,
        deleted_since: Option<Timestamp>,
    ) -> Result<Vec<Earlier>, Error> {
        let database = self.database();
        let mut statement = database.connection.prepare_cached(EARLIER_DOCUMENTS)?;
        let documents = statement
            .query_map(
                params![
                    source_path,
                    source.size.cast_signed(),
                    source.modified_ns,
                    deleted_since.map(stored_time),
                ],
                |row| {
                    Ok(Earlier {
                        id: row.get(0)?,
                        fingerprint: row.get(1)?,
                        reappeared: row.get(2)?,
                    })
                },
            )?
            .collect::<Result<_, _>>()?;
        Ok(documents)
    }

    pub fn record_source_deleted(&self, document_id: &str) -> Result<(), Error> {
        self.database().connection.execute(
            "UPDATE documents SET source_deleted_at = ?2
             WHERE id = ?1 AND source_deleted_at IS NULL",
            params![document_id, now()],
        )?;
        Ok(())
    }

    /// Records that a source came back and was deleted again. The time of the deletion
    /// moves on, so that a file brought back each day stays covered.
    pub fn record_source_reappeared(&self, document_id: &str, input_id: &str) -> Result<(), Error> {
        let mut database = self.database();
        let Database { connection, ids } = &mut *database;
        let transaction = write(connection)?;
        let at = now();
        transaction.execute(
            "UPDATE documents SET source_deleted_at = ?2 WHERE id = ?1",
            params![document_id, at],
        )?;
        let event = Event {
            kind: "document.source_reappeared",
            document_id: Some(document_id),
            routing_id: None,
            revision_id: None,
            data: json!({"input_id": input_id}),
        };
        record(&transaction, ids, &at, &Actor::intake(), &event)?;
        transaction.commit()?;
        Ok(())
    }

    /// Records, once per document, that its source could not be deleted.
    pub fn record_source_kept(
        &self,
        document_id: &str,
        input_id: &str,
        reason: &str,
    ) -> Result<(), Error> {
        let mut database = self.database();
        let Database { connection, ids } = &mut *database;
        let transaction = write(connection)?;
        let recorded: bool = transaction.query_row(
            "SELECT EXISTS (SELECT 1 FROM journal_events
                 WHERE document_id = ?1 AND kind = 'document.source_kept')",
            [document_id],
            |row| row.get(0),
        )?;
        if recorded {
            return Ok(());
        }
        let event = Event {
            kind: "document.source_kept",
            document_id: Some(document_id),
            routing_id: None,
            revision_id: None,
            data: json!({"input_id": input_id, "reason": reason}),
        };
        record(&transaction, ids, &now(), &Actor::intake(), &event)?;
        transaction.commit()?;
        Ok(())
    }

    /// What each queue holds; a queue without document is absent.
    pub fn waiting(&self) -> Result<BTreeMap<String, Waiting>, Error> {
        let database = self.database();
        let mut statement = database.connection.prepare_cached(&format!(
            "SELECT queue_id, COUNT(*), MIN(taken_at), SUM(state = 'held'),
                 COUNT(*) FILTER (WHERE held_reason = 'restored'),
                 COUNT(*) FILTER (WHERE {})
             FROM documents
             WHERE state IN {IN_QUEUE} GROUP BY queue_id",
            partly_delivered!()
        ))?;
        let waiting = statement
            .query_map([], |row| {
                let oldest: String = row.get(2)?;
                let waiting = Waiting {
                    count: row.get::<_, i64>(1)?.unsigned_abs(),
                    held: row.get::<_, i64>(3)?.unsigned_abs(),
                    restored: row.get::<_, i64>(4)?.unsigned_abs(),
                    partial: row.get::<_, i64>(5)?.unsigned_abs(),
                    oldest: oldest.parse().ok(),
                };
                Ok((row.get(0)?, waiting))
            })?
            .collect::<Result<_, _>>()?;
        Ok(waiting)
    }

    /// The documents of a queue, oldest first.
    pub fn documents(&self, queue_id: &str) -> Result<Vec<Document>, Error> {
        let database = self.database();
        let mut statement = database.connection.prepare_cached(&format!(
            "SELECT {COLUMNS} FROM documents
             WHERE queue_id = ?1 AND state IN {IN_QUEUE} ORDER BY taken_at, id"
        ))?;
        let documents = statement
            .query_map([queue_id], Document::read)?
            .collect::<Result<_, _>>()?;
        Ok(documents)
    }

    /// Where the document of this id is; `None` when there is no such document.
    pub fn find_document(&self, id: &str) -> Result<Option<Place>, Error> {
        let database = self.database();
        let place = database
            .connection
            .query_row(
                &format!(
                    "SELECT {COLUMNS}, state IN {IN_QUEUE} AS waits,
                         (SELECT discards.id FROM discards WHERE document_id = documents.id
                          AND returned_at IS NULL) AS discard_id
                     FROM documents WHERE id = ?1"
                ),
                [id],
                |row| {
                    let document = Document::read(row)?;
                    Ok(if row.get("waits")? {
                        Place::InQueue(document)
                    } else if let Some(discard_id) = row.get("discard_id")? {
                        Place::Discarded {
                            queue_id: document.queue_id,
                            discard_id,
                        }
                    } else {
                        Place::Left(document.queue_id)
                    })
                },
            )
            .optional()?;
        Ok(place)
    }

    /// An error for each queue, entry and destination that a document still needs and
    /// that `config` removes.
    pub fn removed_in_use(&self, config: &Config) -> Result<Vec<Finding>, Error> {
        let database = self.database();
        let active = self.read_active(&database.connection)?;
        Ok(removed_in_use(
            &database.connection,
            &self.reservations(),
            active.as_ref(),
            config,
        )?)
    }
}

pub(super) fn removed_in_use(
    connection: &Connection,
    reservations: &Reservations,
    active: Option<&Revision>,
    config: &Config,
) -> rusqlite::Result<Vec<Finding>> {
    let exists = |config: &Config, kind: &str, id: &str| match kind {
        "queue" => config.queues.iter().any(|queue| queue.id == id),
        "entry" => config.entries.iter().any(|entry| entry.id == id),
        _ => config.destinations.iter().any(|one| one.id == id),
    };
    let active = active.and_then(|active| active.config.as_ref().ok());
    // What the active revision lacks already is not removed: a document that came back may
    // have a copy there.
    let is_removed = |kind: &str, id: &str| {
        !exists(config, kind, id) && active.is_none_or(|active| exists(active, kind, id))
    };
    let needs = documents_needing(connection, reservations, IN_QUEUE)?;
    Ok(needs
        .iter()
        .filter(|((kind, id), _)| is_removed(kind, id))
        .map(|((kind, id), documents)| {
            let count = documents.len().to_string();
            let args = [("kind", *kind), ("id", id.as_str()), ("count", &count)];
            Finding::new(Code::StateInUse, "", None, &args)
        })
        .collect())
}
