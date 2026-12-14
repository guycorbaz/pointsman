//! The journal: every event commits in the transaction of the change it reports.

use rusqlite::{OptionalExtension, Transaction, params};
use serde_json::{Value, json};

use super::ids::IdGenerator;
use super::{Database, Error, Store, now, write};
use crate::auth::Actor;

/// An event, without the time and the author every event has.
pub struct Event<'a> {
    pub kind: &'a str,
    pub document_id: Option<&'a str>,
    pub routing_id: Option<&'a str>,
    pub revision_id: Option<&'a str>,
    pub data: Value,
}

pub fn record(
    transaction: &Transaction,
    ids: &mut IdGenerator,
    at: &str,
    actor: &Actor,
    event: &Event,
) -> rusqlite::Result<()> {
    transaction.execute(
        "INSERT INTO journal_events
             (id, at, kind, actor_kind, actor_id, document_id, routing_id, revision_id, data)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
        params![
            ids.next(transaction)?,
            at,
            event.kind,
            actor.kind().as_str(),
            actor.id(),
            event.document_id,
            event.routing_id,
            event.revision_id,
            event.data.to_string(),
        ],
    )?;
    Ok(())
}

/// Why intake takes nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pause {
    LowSpace { free_mb: u64 },
    ConfigInvalid,
}

impl Pause {
    fn reason(self) -> &'static str {
        match self {
            Self::LowSpace { .. } => "low_space",
            Self::ConfigInvalid => "config_invalid",
        }
    }
}

impl Store {
    /// Records that an input became unavailable, for `reason`, or available again
    /// with `None`. Does nothing when the journal already says so.
    pub fn record_availability(
        &self,
        input_id: &str,
        unavailable: Option<&str>,
    ) -> Result<(), Error> {
        let (kind, data) = match unavailable {
            Some(reason) => (
                "input.unavailable",
                json!({"input_id": input_id, "reason": reason}),
            ),
            None => ("input.available", json!({"input_id": input_id})),
        };
        self.record_transition(
            ["input.unavailable", "input.available"],
            kind,
            ("$.input_id", input_id),
            data,
        )
    }

    /// Records that intake stops for this cause. Does nothing when the journal
    /// already says so.
    pub fn record_pause(&self, pause: Pause) -> Result<(), Error> {
        let mut data = json!({"reason": pause.reason()});
        if let Pause::LowSpace { free_mb } = pause {
            data["free_mb"] = free_mb.into();
        }
        self.record_transition(PAUSES, PAUSES[0], ("$.reason", pause.reason()), data)
    }

    /// Records that this cause of a pause ended, whatever the free space it holds.
    pub fn record_resumption(&self, pause: Pause) -> Result<(), Error> {
        let data = json!({"reason": pause.reason()});
        self.record_transition(PAUSES, PAUSES[1], ("$.reason", pause.reason()), data)
    }

    /// Writes `kind`, one of a pair of opposite kinds whose first one is the
    /// exception, unless the last event of the pair about the same `subject` says
    /// the same. So a restart repeats no event and forgets no end.
    fn record_transition(
        &self,
        pair: [&str; 2],
        kind: &str,
        subject: (&str, &str),
        data: Value,
    ) -> Result<(), Error> {
        let mut database = self.database();
        let Database { connection, ids } = &mut *database;
        let transaction = write(connection)?;
        let last: Option<String> = transaction
            .query_row(
                "SELECT kind FROM journal_events
                 WHERE kind IN (?1, ?2) AND json_extract(data, ?3) = ?4
                 ORDER BY id DESC LIMIT 1",
                params![pair[0], pair[1], subject.0, subject.1],
                |row| row.get(0),
            )
            .optional()?;
        if last.as_deref().unwrap_or(pair[1]) == kind {
            return Ok(());
        }
        let event = Event {
            kind,
            document_id: None,
            routing_id: None,
            revision_id: None,
            data,
        };
        record(&transaction, ids, &now(), &Actor::intake(), &event)?;
        transaction.commit()?;
        Ok(())
    }
}

pub(super) const PAUSES: [&str; 2] = ["intake.paused", "intake.resumed"];
