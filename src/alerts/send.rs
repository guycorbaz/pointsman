//! The one place that talks to the outside: it hands an email to the configured mail server,
//! and to nothing else (INV-13). The connection is always encrypted, and the certificate of
//! the server is checked against the authorities known to the system: no setting skips the
//! check or trusts another authority.

use std::error::Error as _;
use std::io;
use std::time::{Duration, Instant};

use lettre::message::Mailbox;
use lettre::message::header::ContentType;
use lettre::transport::smtp::authentication::{Credentials, Mechanism};
use lettre::transport::smtp::client::{SmtpConnection, TlsParameters};
use lettre::transport::smtp::extension::ClientId;
use lettre::{Address, Message};

use super::message::Text;
use crate::config::{Security, SmtpSettings};
use crate::store::{MailFailure, MailPassword};

/// How long the whole exchange with the mail server may last.
#[cfg(not(test))]
const LIMIT: Duration = Duration::from_secs(30);
#[cfg(test)]
pub const LIMIT: Duration = Duration::from_secs(3);

/// What a step of the exchange has left. The system gives up a step with no time at all.
struct Deadline(Instant);

impl Deadline {
    fn left(&self) -> Result<Duration, MailFailure> {
        let left = self.0.saturating_duration_since(Instant::now());
        if left.is_zero() {
            Err(MailFailure::NoAnswer)
        } else {
            Ok(left)
        }
    }
}

/// Sends one email, and returns why the mail server did not take it: one of a closed list.
/// What the server answered is dropped here, because it may quote an address.
pub fn send(
    smtp: &SmtpSettings,
    password: Option<&MailPassword>,
    text: &Text,
) -> Result<(), MailFailure> {
    let deadline = Deadline(Instant::now() + LIMIT);
    let message = message(smtp, text).ok_or(MailFailure::Other)?;
    let credentials = match (&smtp.user, password) {
        (Some(user), Some(password)) => {
            Some(Credentials::new(user.clone(), password.expose().to_owned()))
        }
        // The server would refuse the user name alone.
        (Some(_), None) => return Err(MailFailure::SignInRefused),
        (None, _) => None,
    };
    let tls = tls_parameters(&smtp.host).ok_or(MailFailure::EncryptionRefused)?;
    let port = u16::try_from(smtp.port).map_err(|_| MailFailure::Other)?;
    let hello = ClientId::default();

    // Encrypted from the first byte, or in clear until the server offers the encryption.
    let wrapper = (smtp.security == Security::Tls).then_some(&tls);
    let server = (smtp.host.as_str(), port);
    let mut connection =
        SmtpConnection::connect(server, Some(deadline.left()?), &hello, wrapper, None)
            .map_err(|error| failure(&error, MailFailure::ConnectionRefused))?;
    let step = |connection: &mut SmtpConnection| {
        let limit = Some(deadline.left()?);
        connection
            .set_timeout(limit)
            .map_err(|_| MailFailure::Other)
    };
    if smtp.security == Security::Starttls {
        step(&mut connection)?;
        connection
            .starttls(&tls, &hello)
            .map_err(|error| failure(&error, MailFailure::EncryptionRefused))?;
    }
    // Whatever happened above, nothing more is said in clear.
    if !connection.is_encrypted() {
        connection.abort();
        return Err(MailFailure::EncryptionRefused);
    }
    if let Some(credentials) = credentials {
        step(&mut connection)?;
        connection
            .auth(&[Mechanism::Plain, Mechanism::Login], &credentials)
            .map_err(|error| failure(&error, MailFailure::SignInRefused))?;
    }
    step(&mut connection)?;
    connection
        .send(message.envelope(), &message.formatted())
        .map_err(|error| failure(&error, MailFailure::MessageRefused))?;
    // The server has the email: how the connection ends changes nothing.
    let _ = connection.quit();
    Ok(())
}

/// The email as the mail server receives it: plain text, from the sender to the one
/// recipient.
fn message(smtp: &SmtpSettings, text: &Text) -> Option<Message> {
    let mailbox = |address: &str| Some(Mailbox::new(None, address.parse::<Address>().ok()?));
    Message::builder()
        .from(mailbox(&smtp.sender)?)
        .to(mailbox(&smtp.recipient)?)
        .subject(text.subject.as_str())
        .header(ContentType::TEXT_PLAIN)
        .body(text.body.clone())
        .ok()
}

/// How the certificate of the server is checked: against the authorities known to the
/// system, for the name of the server.
fn tls_parameters(host: &str) -> Option<TlsParameters> {
    let builder = TlsParameters::builder(host.to_owned());
    // The mail server of a test has a certificate that only the tests know.
    #[cfg(test)]
    let builder = builder.add_root_certificate(super::testing::trusted_certificate());
    builder.build_rustls().ok()
}

/// Why a step failed: no answer in time whatever the step, a refused encryption wherever a
/// certificate is checked, and otherwise what the step itself stands for.
fn failure(error: &lettre::transport::smtp::Error, of_step: MailFailure) -> MailFailure {
    let mut source = error.source();
    while let Some(cause) = source {
        if let Some(cause) = cause.downcast_ref::<io::Error>() {
            match cause.kind() {
                // A read that times out says that it would block.
                io::ErrorKind::TimedOut | io::ErrorKind::WouldBlock => {
                    return MailFailure::NoAnswer;
                }
                // What the encryption refuses: a certificate, or an answer in clear.
                io::ErrorKind::InvalidData => return MailFailure::EncryptionRefused,
                _ => {}
            }
        }
        source = cause.source();
    }
    if error.is_tls() {
        MailFailure::EncryptionRefused
    } else {
        of_step
    }
}

#[cfg(test)]
mod tests {
    use std::net::TcpListener;

    use super::super::testing::{FakeServer, Mode, settings};
    use super::*;

    fn text() -> Text {
        Text {
            subject: "Subject of the test".to_owned(),
            body: "Body of the test\n".to_owned(),
        }
    }

    fn password(text: &str) -> Option<MailPassword> {
        Some(MailPassword::for_test(text))
    }

    #[test]
    fn an_email_reaches_the_server_over_both_kinds_of_encryption() {
        for security in [Security::Starttls, Security::Tls] {
            let server = FakeServer::start(security);
            let smtp = settings(&server);
            assert_eq!(send(&smtp, None, &text()), Ok(()), "{security:?}");
            let received = server.received();
            assert_eq!(received.len(), 1);
            assert_eq!(received[0].from, "pointsman@example.org");
            assert_eq!(received[0].to, ["admin@example.org"]);
            assert!(received[0].data.contains("Subject: Subject of the test"));
            assert!(received[0].data.contains("Body of the test"));
            assert!(received[0].was_encrypted);
            assert_eq!(received[0].user, None);
        }
    }

    #[test]
    fn the_user_name_and_the_password_sign_in() {
        let server = FakeServer::start(Security::Starttls);
        server.expect_sign_in("mailer", "a pass word");
        let mut smtp = settings(&server);
        smtp.user = Some("mailer".to_owned());
        assert_eq!(
            send(&smtp, password("a pass word").as_ref(), &text()),
            Ok(())
        );
        assert_eq!(server.received()[0].user.as_deref(), Some("mailer"));

        let wrong = send(&smtp, password("another").as_ref(), &text());
        assert_eq!(wrong, Err(MailFailure::SignInRefused));
        // Nothing is tried with half of the pair.
        assert_eq!(send(&smtp, None, &text()), Err(MailFailure::SignInRefused));
        assert_eq!(server.received().len(), 1);
    }

    #[test]
    fn each_refusal_is_one_of_the_list() {
        let server = FakeServer::start(Security::Starttls);
        let smtp = settings(&server);
        server.set(Mode::RefuseMessage);
        assert_eq!(send(&smtp, None, &text()), Err(MailFailure::MessageRefused));
        server.set(Mode::Down);
        assert_eq!(
            send(&smtp, None, &text()),
            Err(MailFailure::ConnectionRefused)
        );
        server.set(Mode::Silent);
        let started = Instant::now();
        assert_eq!(send(&smtp, None, &text()), Err(MailFailure::NoAnswer));
        assert!(started.elapsed() < LIMIT * 2);
        assert!(server.received().is_empty());

        // Nobody listens there.
        let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let mut closed = smtp.clone();
        closed.port = listener.local_addr().unwrap().port().into();
        drop(listener);
        assert_eq!(
            send(&closed, None, &text()),
            Err(MailFailure::ConnectionRefused)
        );
    }

    #[test]
    fn nothing_is_sent_without_encryption() {
        // A server that offers none.
        let server = FakeServer::start(Security::Starttls);
        server.set(Mode::NoEncryption);
        let smtp = settings(&server);
        assert_eq!(
            send(&smtp, None, &text()),
            Err(MailFailure::EncryptionRefused)
        );
        assert!(server.received().is_empty());
        assert!(
            server
                .heard_in_clear()
                .iter()
                .all(|line| !line.contains("MAIL"))
        );
    }

    #[test]
    fn a_certificate_that_no_known_authority_signed_is_refused() {
        for security in [Security::Starttls, Security::Tls] {
            let server = FakeServer::start_self_signed(security);
            let smtp = settings(&server);
            assert_eq!(
                send(&smtp, None, &text()),
                Err(MailFailure::EncryptionRefused),
                "{security:?}"
            );
            assert!(server.received().is_empty());
        }
    }

    #[test]
    fn a_certificate_for_another_name_is_refused() {
        let server = FakeServer::start(Security::Tls);
        let mut smtp = settings(&server);
        // The same server under a name that its certificate does not hold.
        smtp.host = "localhost".to_owned();
        assert_eq!(
            send(&smtp, None, &text()),
            Err(MailFailure::EncryptionRefused)
        );
        assert!(server.received().is_empty());
    }
}
