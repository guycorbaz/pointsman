//! What the emails need of the database: the password of the mail server, which no
//! configuration holds, and the outbox, where an email waits from the opening of its incident
//! until the mail server accepts it.

use std::fmt;

use rusqlite::{OptionalExtension, Transaction, params};
use serde_json::json;

use super::ids::IdGenerator;
use super::incidents::IncidentKind;
use super::journal::{Event, record};
use super::routings::states;
use super::{Database, Error, Store, now, write};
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
    /// while no email waits after a failure.
    pub fn mail_backlog(&self) -> Result<Option<MailBacklog>, Error> {
        let database = self.database();
        let backlog = database
            .connection
            .prepare_cached(
                "SELECT (SELECT COUNT(*) FROM outbox WHERE sent_at IS NULL), last_failure
                 FROM outbox WHERE sent_at IS NULL AND last_failure IS NOT NULL
                 ORDER BY failed_at DESC, id DESC LIMIT 1",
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
    Ok(())
}
