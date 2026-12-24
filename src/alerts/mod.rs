//! The emails: one for each incident of a kind that the administrator chose, and one that
//! tells how many documents wait when new ones arrived. An email about an incident waits in
//! the outbox of the database from the opening of its incident; the one about new documents
//! is written when it leaves, at most once per pause. This task sends what is due, again
//! every minute, until the mail server accepts it.

mod message;
mod send;
#[cfg(test)]
pub mod testing;
#[cfg(test)]
mod tests;

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use crate::config::{Config, SmtpSettings};
use crate::store::{Error, MailFailure, MailPassword, Store};
use crate::task::Work;
use message::{Content, Subject};

/// How long the task waits after a failure before it tries again.
const RETRY: Duration = Duration::from_secs(60);

pub struct Alerts {
    store: Arc<Store>,
    stopping: Arc<AtomicBool>,
    /// When the mail server last failed to take an email.
    failed: Option<Instant>,
    retry: Duration,
    /// The last look could not read or write the database.
    failing: bool,
}

impl Work for Alerts {
    const NAME: &'static str = "alerts";

    fn tick(&mut self) {
        // A server that just failed is left alone until the next minute.
        if self.failed.is_some_and(|at| at.elapsed() < self.retry) {
            return;
        }
        let result = self.send_waiting();
        // Once, not at every look while it lasts.
        if let Err(error) = &result
            && !self.failing
        {
            tracing::error!(%error, "the sending of the emails failed");
        }
        self.failing = result.is_err();
    }

    fn reset(&mut self) {}

    fn stopping(&self) -> &Arc<AtomicBool> {
        &self.stopping
    }
}

impl Alerts {
    pub fn new(store: Arc<Store>) -> Self {
        Self {
            store,
            stopping: Arc::default(),
            failed: None,
            retry: RETRY,
            failing: false,
        }
    }

    /// Sends the emails that wait, the oldest first, and stops at the first one that the
    /// mail server does not take: the others would fare no better. No lock of the database
    /// is held while the server is talked to.
    fn send_waiting(&mut self) -> Result<(), Error> {
        self.failed = None;
        let waiting = self.store.waiting_emails()?;
        if waiting.is_empty() && !self.store.is_arrival_noted()? {
            return Ok(());
        }
        let active = self.store.active()?;
        let config = active.as_ref().and_then(|it| it.config.as_ref().ok());
        // Without a mail server nothing waits: an unusable configuration is what remains.
        let Some((config, smtp)) = config.and_then(|it| Some((it, it.smtp.as_ref()?))) else {
            return Ok(());
        };
        let password = self.store.mail_password()?;
        for email in waiting {
            if self.stopping.load(Ordering::Relaxed) {
                break;
            }
            // Its incident may have closed since the list was read.
            if !self.store.is_email_waiting(&email.id)? {
                continue;
            }
            let text = message::write(&Content {
                subject: Subject::Incident(email.kind),
                count: 1,
                language: config.alerts.language,
                address: config.address.as_deref(),
            });
            match send::send(smtp, password.as_ref(), &text) {
                Ok(()) => {
                    // At once: a stop between the two would send the email again.
                    if self.store.record_email_sent(&email.id)? {
                        tracing::info!(email_id = email.id, "an email was sent");
                    } else {
                        // Its incident closed, or the mail server left the configuration,
                        // while the server took the email: nothing is left to record.
                        tracing::warn!(email_id = email.id, "an email left without a record");
                    }
                }
                Err(failure) => {
                    self.store.record_email_failure(&email.id, failure)?;
                    tracing::warn!(
                        email_id = email.id,
                        reason = failure.as_str(),
                        "the mail server did not take an email"
                    );
                    self.failed = Some(Instant::now());
                    break;
                }
            }
        }
        // After the incidents, and not behind a server that just failed.
        if self.failed.is_none() && !self.stopping.load(Ordering::Relaxed) {
            self.send_arrival(config, smtp, password.as_ref())?;
        }
        Ok(())
    }

    /// Sends the email about new documents when one is due: new documents were noted, the
    /// pause since the last such email is over, and one of them still waits. The email
    /// tells how many documents wait at this moment, the older ones included.
    fn send_arrival(
        &mut self,
        config: &Config,
        smtp: &SmtpSettings,
        password: Option<&MailPassword>,
    ) -> Result<(), Error> {
        let alerts = &config.alerts;
        let pause = alerts.arrival.then_some(alerts.arrival_pause);
        let Some(arrival) = self.store.due_arrival(pause)? else {
            return Ok(());
        };
        let text = message::write(&Content {
            subject: Subject::Arrival,
            count: arrival.waiting,
            language: alerts.language,
            address: config.address.as_deref(),
        });
        match send::send(smtp, password, &text) {
            Ok(()) => {
                // At once, as for an incident.
                if self.store.record_arrival_sent(&arrival)? {
                    tracing::info!(waiting = arrival.waiting, "an arrival email was sent");
                } else {
                    // The mail server or the arrival email left the configuration meanwhile.
                    tracing::warn!("an arrival email left without a record");
                }
            }
            Err(failure) => {
                self.store.record_arrival_failure(failure)?;
                tracing::warn!(
                    reason = failure.as_str(),
                    "the mail server did not take the arrival email"
                );
                self.failed = Some(Instant::now());
            }
        }
        Ok(())
    }
}

/// What became of a test email.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Test {
    Sent,
    /// The configuration has no mail server.
    NoServer,
    Failed(MailFailure),
}

/// Sends a test email with the saved settings, outside the outbox: nothing of it remains,
/// and a failure opens no incident. It blocks for as long as the mail server may take.
pub fn send_test(store: &Store) -> Result<Test, Error> {
    let active = store.active()?;
    let config = active.as_ref().and_then(|it| it.config.as_ref().ok());
    let Some((config, smtp)) = config.and_then(|it| Some((it, it.smtp.as_ref()?))) else {
        return Ok(Test::NoServer);
    };
    let password = store.mail_password()?;
    let text = message::write(&Content {
        subject: Subject::Test,
        count: 1,
        language: config.alerts.language,
        address: config.address.as_deref(),
    });
    Ok(match send::send(smtp, password.as_ref(), &text) {
        Ok(()) => Test::Sent,
        Err(failure) => {
            tracing::warn!(reason = failure.as_str(), "the test email was not sent");
            Test::Failed(failure)
        }
    })
}
