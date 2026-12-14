//! What the pages show of the routings, and of the discards beside them.

use rusqlite::{OptionalExtension, Row, params};
use serde_json::Value;

use super::discards::{self, Discard};
use super::routings::{CopyState, RoutingState, Spot, StepState};
use super::undos::{CAN_UNDO, LastUndo, UndoState, last_undo};
use super::{Error, Store};

/// A routing, as a list shows it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Routing {
    pub id: String,
    pub document_id: String,
    pub document_name: String,
    pub queue_id: String,
    pub entry_label: String,
    /// The folder that a person chose with this entry.
    pub folder: Option<String>,
    pub state: RoutingState,
    /// Why it did not end well, and the destination concerned.
    pub reason: Option<String>,
    pub reason_spot: Option<Spot>,
    pub actor_id: String,
    /// UTC, RFC 3339.
    pub started_at: String,
    pub ended_at: Option<String>,
    /// The person who confirmed the hold of the document with this choice.
    pub confirmed_by: Option<String>,
    /// Whether a destination has a copy that this routing made or found.
    pub left_copies: bool,
    /// Whether a destination already had its copy from an earlier routing.
    pub only_missing: bool,
    /// Whether it is the latest completed routing of a document that is still routed.
    pub can_undo: bool,
    /// How its last undo ended, or that it runs.
    pub undo: Option<UndoState>,
}

/// What the history lists.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum HistoryItem {
    Routing(Routing),
    Discard(Discard),
}

impl HistoryItem {
    pub fn id(&self) -> &str {
        match self {
            Self::Routing(routing) => &routing.id,
            Self::Discard(discard) => &discard.id,
        }
    }

    pub fn queue_id(&self) -> &str {
        match self {
            Self::Routing(routing) => &routing.queue_id,
            Self::Discard(discard) => &discard.queue_id,
        }
    }

    pub fn document_id(&self) -> &str {
        match self {
            Self::Routing(routing) => &routing.document_id,
            Self::Discard(discard) => &discard.document_id,
        }
    }

    /// Its place in the history: the time, then the id.
    fn place(&self) -> (&str, &str) {
        match self {
            Self::Routing(routing) => (&routing.started_at, &routing.id),
            Self::Discard(discard) => (&discard.discarded_at, &discard.id),
        }
    }
}

/// A routing with all that is known about it.
#[derive(Debug)]
pub struct Detail {
    pub routing: Routing,
    pub lines: Vec<Line>,
    /// The earlier copies that the person left or had removed with this choice.
    pub decided: Vec<Decided>,
    pub undo: Option<LastUndo>,
    /// The data of the journal event that ended it, or null.
    pub end: Value,
}

/// One destination of a routing.
#[derive(Clone, Debug)]
pub struct Line {
    pub spot: Spot,
    pub consumer: String,
    pub step: StepState,
    pub copy: Option<LineCopy>,
    /// The state of the copy from an earlier routing that this one counted on.
    pub earlier: Option<CopyState>,
}

/// The copy that a routing made or found.
#[derive(Clone, Debug)]
pub struct LineCopy {
    pub id: String,
    pub final_name: String,
    pub already_present: bool,
    pub state: CopyState,
    /// The person who had it removed.
    pub removed_by: Option<String>,
}

/// A copy of an earlier routing, at a destination that the route leaves out.
#[derive(Clone, Debug)]
pub struct Decided {
    pub spot: Spot,
    pub is_removed: bool,
}

/// The place that stopped a routing or an undo, when one did.
pub(super) fn reason_spot(destination_id: Option<String>, folder: Option<String>) -> Option<Spot> {
    let destination_id = destination_id?;
    Some(Spot {
        destination_id,
        folder,
    })
}

/// What `Routing::read` reads, in its order.
fn columns() -> String {
    format!("{COLUMNS}, {CAN_UNDO}")
}

const COLUMNS: &str = "routings.id, routings.document_id,
    (SELECT original_name FROM documents WHERE documents.id = routings.document_id),
    queue_id, entry_label, state, reason, reason_destination_id, actor_id, started_at, ended_at,
    (SELECT event.actor_id FROM journal_events AS event
     WHERE event.document_id = routings.document_id AND event.kind = 'document.confirmed'
       AND event.at = started_at),
    EXISTS (SELECT 1 FROM copies WHERE copies.routing_id = routings.id
        AND copies.state <> 'removed'),
    EXISTS (SELECT 1 FROM steps WHERE steps.routing_id = routings.id
        AND steps.state = 'skipped'),
    (SELECT undos.state FROM undos WHERE undos.routing_id = routings.id
     ORDER BY undos.id DESC LIMIT 1), reason_chosen_folder,
    (SELECT max(steps.chosen_folder) FROM steps WHERE steps.routing_id = routings.id)";

impl Routing {
    fn read(row: &Row) -> rusqlite::Result<Self> {
        Ok(Self {
            id: row.get(0)?,
            document_id: row.get(1)?,
            document_name: row.get(2)?,
            queue_id: row.get(3)?,
            entry_label: row.get(4)?,
            state: row.get(5)?,
            reason: row.get(6)?,
            reason_spot: reason_spot(row.get(7)?, row.get(15)?),
            actor_id: row.get(8)?,
            started_at: row.get(9)?,
            ended_at: row.get(10)?,
            confirmed_by: row.get(11)?,
            left_copies: row.get(12)?,
            only_missing: row.get(13)?,
            undo: row.get(14)?,
            folder: row.get(16)?,
            can_undo: row.get(17)?,
        })
    }
}

impl Store {
    pub fn routing(&self, id: &str) -> Result<Option<Detail>, Error> {
        let database = self.database();
        let connection = &database.connection;
        let routing = connection
            .query_row(
                &format!("SELECT {} FROM routings WHERE id = ?1", columns()),
                [id],
                Routing::read,
            )
            .optional()?;
        let Some(routing) = routing else {
            return Ok(None);
        };
        let lines = connection
            .prepare_cached(
                "SELECT steps.destination_id, steps.consumer, steps.state, copies.id,
                     copies.final_name, already_present, copies.state,
                     (SELECT actor_id FROM journal_events
                      WHERE journal_events.routing_id = steps.routing_id
                        AND kind = 'copy.removed' AND actor_kind = 'person'
                        AND json_extract(data, '$.confirmed_by_person')
                        AND json_extract(data, '$.copy_id') = copies.id),
                     iif(steps.state = 'skipped', (SELECT earlier.state FROM copies AS earlier
                      WHERE earlier.document_id = ?2
                        AND earlier.destination_id = steps.destination_id
                        AND earlier.chosen_folder IS steps.chosen_folder
                        AND earlier.state <> 'removed'
                      ORDER BY earlier.published_at DESC, earlier.id DESC LIMIT 1), NULL),
                     steps.chosen_folder
                 FROM steps LEFT JOIN copies ON copies.step_id = steps.id
                 WHERE steps.routing_id = ?1 AND action = 'copy' ORDER BY position",
            )?
            .query_map([id, &routing.document_id], |row| {
                let copy: Option<String> = row.get(3)?;
                Ok(Line {
                    spot: Spot {
                        destination_id: row.get(0)?,
                        folder: row.get(9)?,
                    },
                    consumer: row.get(1)?,
                    step: row.get(2)?,
                    copy: match copy {
                        Some(id) => Some(LineCopy {
                            id,
                            final_name: row.get(4)?,
                            already_present: row.get(5)?,
                            state: row.get(6)?,
                            removed_by: row.get(7)?,
                        }),
                        None => None,
                    },
                    earlier: row.get(8)?,
                })
            })?
            .collect::<Result<_, _>>()?;
        let end: Option<String> = connection
            .query_row(
                "SELECT data FROM journal_events WHERE routing_id = ?1 AND kind IN
                     ('routing.done', 'routing.refused', 'routing.failed', 'routing.incomplete')",
                [id],
                |row| row.get(0),
            )
            .optional()?;
        // Only choices with another entry: a removal on its own runs between routings.
        let decided = connection
            .prepare_cached(
                "SELECT json_extract(data, '$.destination_id'), kind = 'copy.removed',
                     json_extract(data, '$.chosen_folder')
                 FROM journal_events
                 WHERE document_id = ?1 AND at >= ?2 AND at <= ?3 AND routing_id <> ?4
                   AND (kind = 'copy.left' OR kind = 'copy.removed'
                       AND json_extract(data, '$.confirmed_by_person'))
                 ORDER BY id",
            )?
            .query_map(
                params![
                    routing.document_id,
                    routing.started_at,
                    routing.ended_at.as_ref().unwrap_or(&routing.started_at),
                    id,
                ],
                |row| {
                    Ok(Decided {
                        spot: Spot {
                            destination_id: row.get(0)?,
                            folder: row.get(2)?,
                        },
                        is_removed: row.get(1)?,
                    })
                },
            )?
            .collect::<Result<_, _>>()?;
        Ok(Some(Detail {
            undo: last_undo(connection, id)?,
            routing,
            lines,
            decided,
            end: end
                .and_then(|data| serde_json::from_str(&data).ok())
                .unwrap_or_default(),
        }))
    }

    /// The last routing of a document.
    pub fn last_routing(&self, document_id: &str) -> Result<Option<Routing>, Error> {
        self.last_routing_where(document_id, "TRUE")
    }

    /// The last routing of a document that was undone.
    pub fn last_undone_routing(&self, document_id: &str) -> Result<Option<Routing>, Error> {
        self.last_routing_where(document_id, "state = 'undone'")
    }

    /// The last routing of a document that was refused, failed or was cut short.
    pub fn last_uncompleted_routing(&self, document_id: &str) -> Result<Option<Routing>, Error> {
        self.last_routing_where(document_id, "state IN ('refused', 'failed', 'incomplete')")
    }

    fn last_routing_where(
        &self,
        document_id: &str,
        condition: &str,
    ) -> Result<Option<Routing>, Error> {
        let database = self.database();
        let routing = database
            .connection
            .query_row(
                &format!(
                    "SELECT {} FROM routings WHERE document_id = ?1 AND {condition}
                     ORDER BY started_at DESC, id DESC LIMIT 1",
                    columns()
                ),
                [document_id],
                Routing::read,
            )
            .optional()?;
        Ok(routing)
    }

    /// At most this many routings and discards, the latest first, of those before the one of
    /// the id `before` when there is one.
    pub fn history(&self, before: Option<&str>, limit: usize) -> Result<Vec<HistoryItem>, Error> {
        let database = self.database();
        let connection = &database.connection;
        let before: Option<(String, String)> = match before {
            None => None,
            Some(id) => {
                let place = connection
                    .query_row(
                        "SELECT started_at, id FROM routings WHERE id = ?1
                         UNION ALL SELECT discarded_at, id FROM discards WHERE id = ?1",
                        [id],
                        |row| Ok((row.get(0)?, row.get(1)?)),
                    )
                    .optional()?;
                if place.is_none() {
                    return Ok(Vec::new());
                }
                place
            }
        };
        let (at, id) = before.unzip();
        // As many of each kind: the ones to list are among them.
        let mut items: Vec<HistoryItem> = connection
            .prepare_cached(&format!(
                "SELECT {} FROM routings WHERE ?1 IS NULL OR (started_at, id) < (?1, ?2)
                 ORDER BY started_at DESC, id DESC LIMIT ?3",
                columns()
            ))?
            .query_map(params![at, id, limit as i64], |row| {
                Routing::read(row).map(HistoryItem::Routing)
            })?
            .collect::<Result<_, _>>()?;
        let mut discards = connection.prepare_cached(&format!(
            "SELECT {} FROM discards WHERE ?1 IS NULL OR (discarded_at, id) < (?1, ?2)
             ORDER BY discarded_at DESC, id DESC LIMIT ?3",
            discards::COLUMNS
        ))?;
        for discard in discards.query_map(params![at, id, limit as i64], Discard::read)? {
            items.push(HistoryItem::Discard(discard?));
        }
        items.sort_by(|one, other| other.place().cmp(&one.place()));
        items.truncate(limit);
        Ok(items)
    }
}
