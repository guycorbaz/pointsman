//! What the emails need of the database: the password of the mail server, which no
//! configuration holds, the outbox, where an email waits from the opening of its incident
//! until the mail server accepts it, the one row that says whether new documents are to
//! announce, and the one row that says which digest time was last handled.

use std::fmt;

use jiff::{SignedDuration, Timestamp};
use rusqlite::{OptionalExtension, Transaction, params};
use serde_json::{Value, json};

use super::documents::IN_QUEUE;
use super::ids::IdGenerator;
use super::incidents::IncidentKind;
use super::journal::{Event, record};
use super::routings::states;
use super::{Database, Error, Store, clock, now, stored_time, write};
use crate::auth::{Actor, ConfigActor};
use crate::config;

states!(
    /// Why the mail server did not take an email: one of a closed list, never its own words,
    /// which may quote an address.
    MailFailure {
        /// Nothing came within the time limit.
        NoAnswer "no_answer",
        /// No connection: wrong name or port, or the server is down.
        ConnectionRefused "connection_refused",
        /// No encryption, or a certificate that no authority known to the system signed.
        EncryptionRefused "encryption_refused",
        SignInRefused "sign_in_refused",
        /// The server refused the sender, the recipient or the message.
        MessageRefused "message_refused",
        Other "other",
    }
);

impl MailFailure {
    pub const ALL: [Self; 6] = [
        Self::NoAnswer,
        Self::ConnectionRefused,
        Self::EncryptionRefused,
        Self::SignInRefused,
        Self::MessageRefused,
        Self::Other,
    ];
}

/// The password of the mail server. It shows in no log and on no page.
#[derive(Clone, PartialEq, Eq)]
pub struct MailPassword(String);

impl MailPassword {
    #[cfg(test)]
    pub fn for_test(password: &str) -> Self {
        Self(password.to_owned())
    }

    /// The password itself, for the mail server only.
    pub fn expose(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for MailPassword {
    fn fmt(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        formatter.write_str("MailPassword(…)")
    }
}

/// An email that the mail server did not accept yet.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WaitingEmail {
    pub id: String,
    /// The kind of its incident: all that the email tells.
    pub kind: IncidentKind,
}

/// The emails that wait since a sending failed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MailBacklog {
    pub waiting: u64,
    /// Why the last attempt failed.
    pub failure: MailFailure,
}

/// An arrival email to send now.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DueArrival {
    /// When the documents were counted, as stored: a cycle that ended later keeps its note.
    pub at: String,
    /// The id of the last event of the journal when they were counted: the mark of what
    /// the email announces.
    pub last: Option<String>,
    /// How many documents wait, the older ones included: all that the email tells.
    pub waiting: u64,
}

/// What a digest tells of the incidents: how many are open, per kind.
pub type IncidentCounts = Vec<(IncidentKind, u64)>;

impl Store {
    /// Stores the password of the mail server, in place of the one that was there.
    pub fn set_mail_password(&self, password: &str, actor: &ConfigActor) -> Result<(), Error> {
        let actor = actor.actor();
        self.database().connection.execute(
            "INSERT OR REPLACE INTO mail_password (id, password, actor_kind, actor_id, set_at)
             VALUES (1, ?1, ?2, ?3, ?4)",
            params![password, actor.kind().as_str(), actor.id(), now()],
        )?;
        tracing::info!("the password of the mail server was set");
        Ok(())
    }

    /// Removes the password of the mail server, and returns whether there was one.
    pub fn remove_mail_password(&self) -> Result<bool, Error> {
        let database = self.database();
        let removed = database
            .connection
            .execute("DELETE FROM mail_password", [])?;
        if removed > 0 {
            tracing::info!("the password of the mail server was removed");
        }
        Ok(removed > 0)
    }

    pub fn has_mail_password(&self) -> Result<bool, Error> {
        let database = self.database();
        let has = database.connection.query_row(
            "SELECT EXISTS (SELECT 1 FROM mail_password)",
            [],
            |row| row.get(0),
        )?;
        Ok(has)
    }

    /// The password, for the code that talks to the mail server and for nothing else.
    pub fn mail_password(&self) -> Result<Option<MailPassword>, Error> {
        let database = self.database();
        let password = database
            .connection
            .query_row("SELECT password FROM mail_password", [], |row| row.get(0))
            .optional()?;
        Ok(password.map(MailPassword))
    }

    /// The emails to send, the oldest first.
    pub fn waiting_emails(&self) -> Result<Vec<WaitingEmail>, Error> {
        let database = self.database();
        let emails = database
            .connection
            .prepare_cached(
                "SELECT id, kind FROM outbox WHERE sent_at IS NULL ORDER BY created_at, id",
            )?
            .query_map([], |row| {
                Ok(WaitingEmail {
                    id: row.get(0)?,
                    kind: row.get(1)?,
                })
            })?
            .collect::<Result<_, _>>()?;
        Ok(emails)
    }

    /// Whether this email is still to send: its incident may have closed meanwhile.
    pub fn is_email_waiting(&self, id: &str) -> Result<bool, Error> {
        let database = self.database();
        let is_waiting = database.connection.query_row(
            "SELECT EXISTS (SELECT 1 FROM outbox WHERE id = ?1 AND sent_at IS NULL)",
            [id],
            |row| row.get(0),
        )?;
        Ok(is_waiting)
    }

    /// Records that the mail server accepted an email, with the event that the journal
    /// keeps of it. Returns `false` when the email was no longer to send.
    pub fn record_email_sent(&self, id: &str) -> Result<bool, Error> {
        let mut database = self.database();
        let Database { connection, ids } = &mut *database;
        let transaction = write(connection)?;
        type Sent = (String, String, Option<String>, Option<String>);
        let sent: Option<Sent> = transaction
            .query_row(
                "SELECT incident_id, outbox.kind, document_id, routing_id FROM outbox
                 JOIN incidents ON incidents.id = incident_id
                 WHERE outbox.id = ?1 AND sent_at IS NULL",
                [id],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)),
            )
            .optional()?;
        let Some((incident_id, kind, document_id, routing_id)) = sent else {
            return Ok(false);
        };
        let at = now();
        transaction.execute("UPDATE outbox SET sent_at = ?2 WHERE id = ?1", [id, &at])?;
        let event = Event {
            kind: "alert.sent",
            document_id: document_id.as_deref(),
            routing_id: routing_id.as_deref(),
            revision_id: None,
            data: json!({"email": "incident", "incident_id": incident_id, "kind": kind}),
        };
        record(&transaction, ids, &at, &Actor::alerts(), &event)?;
        transaction.commit()?;
        Ok(true)
    }

    /// Records that the mail server did not take an email, which goes on waiting. Only the
    /// row keeps the reason: the journal would grow by one event a minute.
    pub fn record_email_failure(&self, id: &str, failure: MailFailure) -> Result<(), Error> {
        self.database().connection.execute(
            "UPDATE outbox SET attempts = attempts + 1, last_failure = ?2, failed_at = ?3
             WHERE id = ?1 AND sent_at IS NULL",
            params![id, failure.as_str(), now()],
        )?;
        Ok(())
    }

    /// How many emails wait since a sending failed, and why the last attempt failed; `None`
    /// while no email waits after a failure. An arrival email and a digest each count once
    /// their own sending failed: before that they are not late.
    pub fn mail_backlog(&self) -> Result<Option<MailBacklog>, Error> {
        let database = self.database();
        let backlog = database
            .connection
            .prepare_cached(
                "WITH failed (last_failure, failed_at, id) AS (
                     SELECT last_failure, failed_at, id FROM outbox
                     WHERE sent_at IS NULL AND last_failure IS NOT NULL
                     UNION ALL
                     SELECT last_failure, failed_at, '' FROM arrivals
                     WHERE noted_at IS NOT NULL AND last_failure IS NOT NULL
                     UNION ALL
                     SELECT last_failure, failed_at, '' FROM digests
                     WHERE last_failure IS NOT NULL
                 )
                 SELECT (SELECT COUNT(*) FROM outbox WHERE sent_at IS NULL)
                     + (SELECT COUNT(*) FROM arrivals
                        WHERE noted_at IS NOT NULL AND last_failure IS NOT NULL)
                     + (SELECT COUNT(*) FROM digests WHERE last_failure IS NOT NULL),
                     last_failure
                 FROM failed ORDER BY failed_at DESC, id DESC LIMIT 1",
            )?
            .query_row([], |row| {
                Ok(MailBacklog {
                    waiting: row.get::<_, i64>(0)?.unsigned_abs(),
                    failure: row.get(1)?,
                })
            })
            .optional()?;
        Ok(backlog)
    }

    /// Notes, at the end of an intake cycle that took documents, that new documents are to
    /// announce. When no email may tell of them, they count as announced instead: turning
    /// the arrival email on later, or setting a mail server, announces none of them.
    pub fn note_arrival(&self, announces: bool) -> Result<(), Error> {
        let database = self.database();
        if announces {
            database
                .connection
                .execute("UPDATE arrivals SET noted_at = ?1", [now()])?;
        } else {
            drop_arrival(&database.connection)?;
        }
        Ok(())
    }

    /// Whether new documents are to announce, now or after the pause.
    pub fn is_arrival_noted(&self) -> Result<bool, Error> {
        let database = self.database();
        let is_noted = database.connection.query_row(
            "SELECT EXISTS (SELECT 1 FROM arrivals WHERE noted_at IS NOT NULL)",
            [],
            |row| row.get(0),
        )?;
        Ok(is_noted)
    }

    /// The arrival email to send now, if one is. `pause` is the time in minutes that must
    /// lie between two arrival emails, or `None` when the arrival email is off: what was
    /// noted is then dropped. No email is due either when none of the documents taken since
    /// the last arrival email still waits, even while older ones do.
    pub fn due_arrival(&self, pause: Option<i64>) -> Result<Option<DueArrival>, Error> {
        let mut database = self.database();
        let transaction = write(&mut database.connection)?;
        type State = (Option<String>, Option<String>, Option<String>);
        let (noted_at, sent_at, announced_after): State = transaction.query_row(
            "SELECT noted_at, sent_at, announced_after FROM arrivals",
            [],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        )?;
        if noted_at.is_none() {
            return Ok(None);
        }
        let now = clock();
        let at = stored_time(now);
        let Some(pause) = pause else {
            drop_arrival(&transaction)?;
            transaction.commit()?;
            return Ok(None);
        };
        // On stored times, so that the pause holds over a restart. A time that cannot be
        // read holds nothing back.
        let last: Option<Timestamp> = sent_at.and_then(|sent_at| sent_at.parse().ok());
        if last.is_some_and(|last| now < last + SignedDuration::from_mins(pause)) {
            return Ok(None);
        }
        // By the ids of the events, which follow the order of the writes and never repeat:
        // two times can be equal, and the id of a document is made before its copy.
        let (new, waiting): (i64, i64) = transaction.query_row(
            &format!(
                "SELECT COUNT(*) FILTER (WHERE EXISTS (
                     SELECT 1 FROM journal_events AS taken
                     WHERE taken.document_id = documents.id AND taken.kind = 'document.taken'
                       AND (?1 IS NULL OR taken.id > ?1))),
                     COUNT(*)
                 FROM documents WHERE state IN {IN_QUEUE}"
            ),
            [&announced_after],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )?;
        if new == 0 {
            // They were all routed or discarded meanwhile: nothing is left to tell.
            drop_arrival(&transaction)?;
            transaction.commit()?;
            return Ok(None);
        }
        let last =
            transaction.query_row("SELECT MAX(id) FROM journal_events", [], |row| row.get(0))?;
        Ok(Some(DueArrival {
            at,
            last,
            waiting: waiting.unsigned_abs(),
        }))
    }

    /// Records that the mail server accepted an arrival email, with the event that the
    /// journal keeps of it: the pause starts, and the documents counted are announced.
    /// Returns `false` when nothing was to announce any more.
    pub fn record_arrival_sent(&self, arrival: &DueArrival) -> Result<bool, Error> {
        let mut database = self.database();
        let Database { connection, ids } = &mut *database;
        let transaction = write(connection)?;
        let at = now();
        // A cycle that ended after the count keeps its note: its documents may be new still.
        let recorded = transaction.execute(
            "UPDATE arrivals SET sent_at = ?1, announced_after = ?3, last_failure = NULL,
                 failed_at = NULL, noted_at = CASE WHEN noted_at >= ?2 THEN noted_at END
             WHERE noted_at IS NOT NULL",
            params![at, arrival.at, arrival.last],
        )?;
        if recorded == 0 {
            return Ok(false);
        }
        let event = Event {
            kind: "alert.sent",
            document_id: None,
            routing_id: None,
            revision_id: None,
            data: json!({"email": "arrival", "count": arrival.waiting}),
        };
        record(&transaction, ids, &at, &Actor::alerts(), &event)?;
        transaction.commit()?;
        Ok(true)
    }

    /// Records that the mail server did not take the arrival email, which stays to send.
    /// Only the row keeps the reason, as for the emails of the outbox.
    pub fn record_arrival_failure(&self, failure: MailFailure) -> Result<(), Error> {
        self.database().connection.execute(
            "UPDATE arrivals SET last_failure = ?1, failed_at = ?2 WHERE noted_at IS NOT NULL",
            params![failure.as_str(), now()],
        )?;
        Ok(())
    }

    /// Whether a digest is due for this digest time: none was handled for it, or for a
    /// later one. A mark that cannot be read holds nothing back.
    pub fn is_digest_due(&self, time: Timestamp) -> Result<bool, Error> {
        let database = self.database();
        let handled: String =
            database
                .connection
                .query_row("SELECT handled_at FROM digests", [], |row| row.get(0))?;
        Ok(handled
            .parse::<Timestamp>()
            .map_or(true, |handled| time > handled))
    }

    /// How many incidents are open, per kind.
    pub fn open_incidents_by_kind(&self) -> Result<IncidentCounts, Error> {
        let database = self.database();
        let counts = database
            .connection
            .prepare_cached(
                "SELECT kind, COUNT(*) FROM incidents WHERE closed_at IS NULL GROUP BY kind",
            )?
            .query_map([], |row| {
                Ok((row.get(0)?, row.get::<_, i64>(1)?.unsigned_abs()))
            })?
            .collect::<Result<_, _>>()?;
        Ok(counts)
    }

    /// Records that the mail server accepted the digest of this digest time, with the event
    /// that the journal keeps of it and the counts that the digest told. Returns `false`
    /// when this time was handled meanwhile: the settings changed, or a snapshot came back.
    pub fn record_digest_sent(&self, time: Timestamp, counts: Value) -> Result<bool, Error> {
        let mut database = self.database();
        let Database { connection, ids } = &mut *database;
        let transaction = write(connection)?;
        // Both are texts of one format, whose order is the order of the times.
        let recorded = transaction.execute(
            "UPDATE digests SET handled_at = ?1, last_failure = NULL, failed_at = NULL
             WHERE handled_at < ?1",
            [stored_time(time)],
        )?;
        if recorded == 0 {
            return Ok(false);
        }
        let mut data = json!({"email": "digest"});
        if let (Some(data), Value::Object(counts)) = (data.as_object_mut(), counts) {
            data.extend(counts);
        }
        let event = Event {
            kind: "alert.sent",
            document_id: None,
            routing_id: None,
            revision_id: None,
            data,
        };
        record(&transaction, ids, &now(), &Actor::alerts(), &event)?;
        transaction.commit()?;
        Ok(true)
    }

    /// Records that the mail server did not take the digest of this digest time, which
    /// stays to send. Only the row keeps the reason, as for the emails of the outbox.
    pub fn record_digest_failure(
        &self,
        time: Timestamp,
        failure: MailFailure,
    ) -> Result<(), Error> {
        self.database().connection.execute(
            "UPDATE digests SET last_failure = ?2, failed_at = ?3 WHERE handled_at < ?1",
            params![stored_time(time), failure.as_str(), now()],
        )?;
        Ok(())
    }
}

/// Writes the email of an incident that opens, when the configuration active in this
/// transaction has a mail server and sends an email for this kind. What the configuration
/// says later changes nothing for this incident.
pub(super) fn enqueue(
    transaction: &Transaction,
    ids: &mut IdGenerator,
    at: &str,
    incident_id: &str,
    kind: IncidentKind,
) -> rusqlite::Result<()> {
    let active: Option<String> = transaction
        .query_row(
            "SELECT toml FROM config_revisions ORDER BY number DESC LIMIT 1",
            [],
            |row| row.get(0),
        )
        .optional()?;
    // No folder is needed to read these settings. An unusable configuration sends nothing.
    let config = active.and_then(|toml| config::parse_toml(&toml, &[]).ok());
    let sends = config.is_some_and(|checked| {
        let config = checked.config;
        config.smtp.is_some() && config.alerts.sends(kind.as_str())
    });
    if sends {
        transaction.execute(
            "INSERT INTO outbox (id, incident_id, kind, created_at) VALUES (?1, ?2, ?3, ?4)",
            params![ids.next(transaction)?, incident_id, kind.as_str(), at],
        )?;
    }
    Ok(())
}

/// Drops the email of an incident that closes before the mail server accepted it.
pub(super) fn cancel(transaction: &Transaction, incident_id: &str) -> rusqlite::Result<()> {
    transaction.execute(
        "DELETE FROM outbox WHERE incident_id = ?1 AND sent_at IS NULL",
        [incident_id],
    )?;
    Ok(())
}

/// Drops every email that waits: the mail server left the configuration, or the database
/// comes from a snapshot and its emails may have left already.
pub(super) fn drop_waiting(transaction: &Transaction) -> rusqlite::Result<()> {
    transaction.execute("DELETE FROM outbox WHERE sent_at IS NULL", [])?;
    drop_arrival(transaction)?;
    drop_digest(transaction)
}

/// Marks the present as the last digest time that was handled: no digest leaves for a time
/// before now. The days or the time of the digest changed, a mail server arrived or left,
/// or the database comes from a snapshot.
pub(super) fn drop_digest(connection: &rusqlite::Connection) -> rusqlite::Result<()> {
    connection.execute(
        "UPDATE digests SET handled_at = ?1, last_failure = NULL, failed_at = NULL",
        [now()],
    )?;
    Ok(())
}

/// Drops the arrival email that may be due: the documents taken so far are never
/// announced. The time of the last arrival email stays, and so does the pause.
pub(super) fn drop_arrival(connection: &rusqlite::Connection) -> rusqlite::Result<()> {
    connection.execute(
        "UPDATE arrivals SET noted_at = NULL, last_failure = NULL, failed_at = NULL,
             announced_after = (SELECT MAX(id) FROM journal_events)",
        [],
    )?;
    Ok(())
}
