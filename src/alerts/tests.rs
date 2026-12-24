//! The emails about incidents, from the opening of an incident to the mail server and the
//! journal, against a mail server that runs inside the test.

use std::path::Path;

use jiff::Timestamp;
use rusqlite::Connection;
use tempfile::TempDir;

use super::testing::{FakeServer, Mode, Received};
use super::*;
use crate::auth::{ConfigActor, PersonActor};
use crate::config::Security;
use crate::intake::tests::{Fake, Log};
use crate::store::tests::raw;
use crate::store::{MailBacklog, SnapshotFailure, SnapshotOutcome, Source};

mod arrival;
mod digest;

const PASSWORD: &str = "hunter2 & co";

struct Bench {
    folder: TempDir,
    store: Arc<Store>,
    monitor: Monitor,
    server: FakeServer,
    alerts: Alerts,
}

fn local() -> ConfigActor {
    PersonActor::local().into()
}

impl Bench {
    /// With a mail server that takes every email, and the kinds that send one by default.
    fn new() -> Self {
        let bench = Self::without_server();
        bench.configure("");
        bench
    }

    /// With a configuration that names no mail server.
    fn without_server() -> Self {
        let folder = tempfile::tempdir().unwrap();
        let store = Arc::new(Store::open(folder.path()).unwrap());
        let files = Fake::with_free_space(1 << 40);
        let monitor = Monitor::new(folder.path().to_owned(), files);
        let bench = Self {
            alerts: Alerts::without_digest(store.clone(), monitor.clone()),
            monitor,
            server: FakeServer::start(Security::Starttls),
            folder,
            store,
        };
        bench.activate("schema = 1\n");
        bench
    }

    fn activate(&self, text: &str) {
        let source = Source::Import;
        let added = self.store.activate_revision(text, source, None, &local());
        added.unwrap();
    }

    /// The table of the mail server of the test.
    fn smtp(&self) -> String {
        format!(
            "[smtp]\nhost = \"127.0.0.1\"\nport = {}\nsender = \"pointsman@example.org\"\n\
             recipient = \"admin@example.org\"\n",
            self.server.port
        )
    }

    /// Activates a configuration with the mail server and these other lines.
    fn configure(&self, rest: &str) {
        let (top, tables) = rest
            .split_once("[")
            .map_or((rest, String::new()), |(top, tables)| {
                (top, format!("[{tables}"))
            });
        self.activate(&format!("schema = 1\n{top}{}{tables}", self.smtp()));
    }

    /// The snapshot fails, as often as the nights go by.
    fn fail_snapshot(&self) {
        let failed = SnapshotOutcome::Failed(SnapshotFailure::IoError);
        self.store
            .record_snapshot(failed, Timestamp::now())
            .unwrap();
    }

    /// The next snapshot succeeds, which closes the incident.
    fn write_snapshot(&self) {
        let written = SnapshotOutcome::Written {
            documents: 0,
            seconds: 1,
        };
        self.store
            .record_snapshot(written, Timestamp::now())
            .unwrap();
    }

    /// Pointsman stops and starts again.
    fn restart(&mut self) {
        let store = Arc::new(Store::open(self.folder.path()).unwrap());
        self.alerts = Alerts::without_digest(store.clone(), self.monitor.clone());
        self.store = store;
    }

    fn tick(&mut self) {
        self.alerts.tick();
    }

    /// A minute later.
    fn tick_after_the_wait(&mut self) {
        self.alerts.failed = None;
        self.alerts.tick();
    }

    fn received(&self) -> Vec<Received> {
        self.server.received()
    }

    fn number(&self, sql: &str) -> i64 {
        number(self.folder.path(), sql)
    }

    fn waiting(&self) -> i64 {
        self.number("SELECT COUNT(*) FROM outbox WHERE sent_at IS NULL")
    }

    fn events(&self, kind: &str) -> Vec<serde_json::Value> {
        raw(self.folder.path())
            .prepare("SELECT data FROM journal_events WHERE kind = ?1 ORDER BY id")
            .unwrap()
            .query_map([kind], |row| row.get::<_, String>(0))
            .unwrap()
            .map(|data| serde_json::from_str(&data.unwrap()).unwrap())
            .collect()
    }
}

fn number(folder: &Path, sql: &str) -> i64 {
    raw(folder).query_row(sql, [], |row| row.get(0)).unwrap()
}

/// Every value of every table but the one of the password, as text.
fn everything_but_the_password(connection: &Connection) -> String {
    let tables: Vec<String> = connection
        .prepare("SELECT name FROM sqlite_schema WHERE type = 'table' ORDER BY name")
        .unwrap()
        .query_map([], |row| row.get(0))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap();
    assert!(tables.contains(&"mail_password".to_owned()));
    let mut text = String::new();
    for table in tables.iter().filter(|table| *table != "mail_password") {
        let mut statement = connection
            .prepare(&format!("SELECT * FROM {table}"))
            .unwrap();
        let columns = statement.column_count();
        let mut rows = statement.query([]).unwrap();
        while let Some(row) = rows.next().unwrap() {
            for column in 0..columns {
                let value: rusqlite::types::Value = row.get(column).unwrap();
                text += &format!("{value:?}\n");
            }
        }
    }
    text
}

#[test]
fn an_incident_of_a_chosen_kind_sends_one_email_and_never_a_second() {
    let mut bench = Bench::new();
    // The same problem, seen night after night.
    for _ in 0..3 {
        bench.fail_snapshot();
    }
    assert_eq!(bench.waiting(), 1);
    for _ in 0..3 {
        bench.tick();
        bench.fail_snapshot();
    }
    let received = bench.received();
    assert_eq!(received.len(), 1);
    assert_eq!(received[0].from, "pointsman@example.org");
    assert_eq!(received[0].to, ["admin@example.org"]);
    assert!(received[0].was_encrypted);
    assert!(received[0].data.contains("the nightly snapshot failed"));
    assert_eq!(bench.waiting(), 0);
    assert_eq!(bench.number("SELECT COUNT(*) FROM outbox"), 1);

    // The journal tells when the email left, for which incident and of which kind.
    let opened = bench.events("incident.opened");
    let sent = bench.events("alert.sent");
    assert_eq!((opened.len(), sent.len()), (1, 1));
    assert_eq!(sent[0]["incident_id"], opened[0]["incident_id"]);
    assert_eq!(sent[0]["kind"], "snapshot_failed");
    assert_eq!(sent[0]["email"], "incident");
    let times = "SELECT (SELECT at FROM journal_events WHERE kind = 'alert.sent')
                     = (SELECT sent_at FROM outbox)
                 AND (SELECT at FROM journal_events WHERE kind = 'alert.sent')
                     >= (SELECT at FROM journal_events WHERE kind = 'incident.opened')
                 AND (SELECT actor_kind || ':' || actor_id FROM journal_events
                     WHERE kind = 'alert.sent') = 'system:alerts'";
    assert_eq!(bench.number(times), 1);

    // The incident closes and opens again: it is another incident, with its own email.
    bench.write_snapshot();
    bench.fail_snapshot();
    bench.tick();
    assert_eq!(bench.received().len(), 2);
}

#[test]
fn a_kind_that_was_not_chosen_sends_nothing_even_when_it_is_chosen_later() {
    let mut bench = Bench::without_server();
    bench.configure("[alerts]\nkinds = [\"route_not_completed\"]\n");
    bench.fail_snapshot();
    assert_eq!(bench.number("SELECT COUNT(*) FROM incidents"), 1);
    assert_eq!(bench.number("SELECT COUNT(*) FROM outbox"), 0);
    bench.tick();

    // Chosen while the incident is open: the settings at its opening decided.
    bench.configure("");
    bench.fail_snapshot();
    bench.tick();
    assert_eq!(bench.number("SELECT COUNT(*) FROM outbox"), 0);
    assert!(bench.received().is_empty());
    assert_eq!(bench.server.connections(), 0);

    // The next incident of this kind sends its email.
    bench.write_snapshot();
    bench.fail_snapshot();
    bench.tick();
    assert_eq!(bench.received().len(), 1);
}

#[test]
fn without_a_mail_server_nothing_is_sent_and_nothing_waits() {
    let mut bench = Bench::without_server();
    bench.fail_snapshot();
    assert_eq!(bench.number("SELECT COUNT(*) FROM incidents"), 1);
    assert_eq!(bench.number("SELECT COUNT(*) FROM outbox"), 0);
    bench.tick();
    assert_eq!(bench.server.connections(), 0);
    assert_eq!(bench.store.mail_backlog().unwrap(), None);
    assert_eq!(send_test(&bench.store).unwrap(), Test::NoServer);
}

#[test]
fn an_email_waits_while_the_server_is_down_and_leaves_once_after_a_restart() {
    let mut bench = Bench::new();
    bench.server.set(Mode::Down);
    bench.fail_snapshot();
    bench.tick();
    let down = MailBacklog {
        waiting: 1,
        failure: MailFailure::ConnectionRefused,
    };
    assert_eq!(bench.store.mail_backlog().unwrap(), Some(down));
    // Within the minute, the server is left alone.
    for _ in 0..3 {
        bench.tick();
    }
    assert_eq!(bench.server.connections(), 1);
    // Minute after minute.
    bench.tick_after_the_wait();
    bench.tick_after_the_wait();
    assert_eq!(bench.server.connections(), 3);
    assert_eq!(bench.number("SELECT attempts FROM outbox"), 3);
    assert!(bench.events("alert.sent").is_empty());

    // Pointsman stops and starts again: the email is still to send, and is tried at once.
    bench.restart();
    bench.server.set(Mode::Silent);
    bench.tick();
    let silent = MailBacklog {
        waiting: 1,
        failure: MailFailure::NoAnswer,
    };
    assert_eq!(bench.store.mail_backlog().unwrap(), Some(silent));

    bench.server.set(Mode::Accept);
    bench.tick_after_the_wait();
    bench.tick_after_the_wait();
    assert_eq!(bench.received().len(), 1);
    assert_eq!(bench.store.mail_backlog().unwrap(), None);
    assert_eq!(bench.events("alert.sent").len(), 1);
    assert_eq!(bench.number("SELECT attempts FROM outbox"), 4);
}

#[test]
fn the_reason_shown_is_the_one_of_the_last_attempt_and_counts_every_waiting_email() {
    let mut bench = Bench::without_server();
    bench.configure("[alerts]\nkinds = [\"snapshot_failed\", \"purge_failed\"]\n");
    bench.server.set(Mode::RefuseMessage);
    bench.fail_snapshot();
    bench.tick();
    // A second incident, whose email is not even tried while the server refuses.
    raw(bench.folder.path())
        .execute_batch(
            "INSERT INTO incidents (id, kind, opened_at)
                 VALUES ('second', 'purge_failed', '2099-01-01T08:00:00.000Z');
             INSERT INTO outbox (id, incident_id, kind, created_at)
                 VALUES ('second', 'second', 'purge_failed', '2099-01-01T08:00:00.000Z');",
        )
        .unwrap();
    for _ in 0..2 {
        bench.tick();
    }
    assert_eq!(bench.server.connections(), 1);
    assert_eq!(bench.waiting(), 2);
    let refused = MailBacklog {
        waiting: 2,
        failure: MailFailure::MessageRefused,
    };
    assert_eq!(bench.store.mail_backlog().unwrap(), Some(refused));
    bench.server.set(Mode::Accept);
    bench.tick_after_the_wait();
    let received = bench.received();
    assert_eq!(received.len(), 2);
    // The oldest first.
    assert!(received[0].data.contains("the nightly snapshot failed"));
    assert!(!received[1].data.contains("the nightly snapshot failed"));
    assert_eq!(bench.store.mail_backlog().unwrap(), None);
}

#[test]
fn an_incident_that_closes_before_its_email_left_sends_nothing() {
    let mut bench = Bench::new();
    bench.server.set(Mode::Down);
    bench.fail_snapshot();
    bench.tick();
    assert_eq!(bench.waiting(), 1);
    bench.write_snapshot();
    assert_eq!(bench.number("SELECT COUNT(*) FROM outbox"), 0);
    assert_eq!(bench.store.mail_backlog().unwrap(), None);
    bench.server.set(Mode::Accept);
    bench.tick_after_the_wait();
    assert!(bench.received().is_empty());
    assert!(bench.events("alert.sent").is_empty());
}

#[test]
fn a_kind_turned_off_while_its_email_waits_changes_nothing_for_this_email() {
    let mut bench = Bench::new();
    bench.server.set(Mode::Down);
    bench.fail_snapshot();
    bench.tick();
    bench.configure("[alerts]\nkinds = []\n");
    assert_eq!(bench.waiting(), 1);
    bench.server.set(Mode::Accept);
    bench.tick_after_the_wait();
    assert_eq!(bench.received().len(), 1);
}

#[test]
fn the_emails_that_wait_are_dropped_when_the_mail_server_leaves_the_configuration() {
    let mut bench = Bench::new();
    bench.server.set(Mode::Down);
    bench.fail_snapshot();
    bench.tick();
    assert_eq!(bench.waiting(), 1);
    bench.activate("schema = 1\nstore.min_free_mb = 2000\n");
    assert_eq!(bench.number("SELECT COUNT(*) FROM outbox"), 0);
    assert_eq!(bench.store.mail_backlog().unwrap(), None);
    // Set again: nothing waits, and nothing leaves.
    bench.configure("");
    bench.server.set(Mode::Accept);
    bench.fail_snapshot();
    bench.tick_after_the_wait();
    assert!(bench.received().is_empty());
    assert_eq!(
        bench.number("SELECT COUNT(*) FROM incidents WHERE closed_at IS NULL"),
        1
    );
}

#[test]
fn an_email_is_in_the_chosen_language_and_links_to_the_incidents_page_without_an_identifier() {
    let mut bench = Bench::without_server();
    bench.configure("address = \"https://pointsman.example.org/\"\n");
    bench.fail_snapshot();
    bench.tick();
    bench.write_snapshot();
    bench.configure("address = \"https://pointsman.example.org/\"\n[alerts]\nlanguage = \"fr\"\n");
    bench.fail_snapshot();
    bench.tick();
    bench.write_snapshot();
    // Without the address, no link.
    bench.configure("[alerts]\nlanguage = \"fr\"\n");
    bench.fail_snapshot();
    bench.tick();

    let received = bench.received();
    assert_eq!(received.len(), 3);
    let (english, french, plain) = (&received[0].data, &received[1].data, &received[2].data);
    assert!(
        english.contains("Pointsman opened an incident"),
        "{english}"
    );
    assert!(!french.contains("Pointsman opened an incident"), "{french}");
    assert!(
        french.contains("Pointsman a ouvert un incident"),
        "{french}"
    );
    for email in [english, french] {
        assert_eq!(email.matches("http").count(), 1, "{email}");
        assert!(
            email.contains("https://pointsman.example.org/incidents\n"),
            "{email}"
        );
    }
    assert!(!plain.contains("http"), "{plain}");
    let ids: Vec<String> = raw(bench.folder.path())
        .prepare("SELECT id FROM incidents UNION SELECT id FROM outbox")
        .unwrap()
        .query_map([], |row| row.get(0))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap();
    assert_eq!(ids.len(), 6);
    for email in [english, french, plain] {
        assert!(ids.iter().all(|id| !email.contains(id)), "{email}");
    }
}

#[test]
fn a_test_email_tells_what_the_server_did_and_leaves_nothing_behind() {
    let bench = Bench::without_server();
    bench.configure("address = \"https://pointsman.example.org\"\n");
    assert_eq!(send_test(&bench.store).unwrap(), Test::Sent);
    let received = bench.received();
    assert_eq!(received.len(), 1);
    assert!(received[0].data.contains("Subject: Pointsman: test email"));
    assert!(
        received[0]
            .data
            .contains("https://pointsman.example.org/\n")
    );
    assert!(!received[0].data.contains("/incidents"));

    for (mode, failure) in [
        (Mode::RefuseMessage, MailFailure::MessageRefused),
        (Mode::Down, MailFailure::ConnectionRefused),
        (Mode::Silent, MailFailure::NoAnswer),
        (Mode::NoEncryption, MailFailure::EncryptionRefused),
    ] {
        bench.server.set(mode);
        assert_eq!(send_test(&bench.store).unwrap(), Test::Failed(failure));
    }
    // A refused test email is no incident, and nothing waits.
    for table in ["incidents", "outbox"] {
        assert_eq!(bench.number(&format!("SELECT COUNT(*) FROM {table}")), 0);
    }
    assert!(bench.events("alert.sent").is_empty());
    assert_eq!(bench.received().len(), 1);
}

#[test]
fn the_password_signs_in_and_is_nowhere_but_in_its_table() {
    let (log, _guard) = Log::capture();
    let mut bench = Bench::without_server();
    bench.server.expect_sign_in("mailer", PASSWORD);
    let user = format!("{}user = \"mailer\"\n", bench.smtp());
    bench.activate(&format!("schema = 1\n{user}"));
    assert!(!bench.store.has_mail_password().unwrap());
    assert_eq!(bench.store.mail_password().unwrap(), None);

    // Without the password, with a wrong one, then with the right one.
    assert_eq!(
        send_test(&bench.store).unwrap(),
        Test::Failed(MailFailure::SignInRefused)
    );
    assert_eq!(bench.server.connections(), 0);
    // Tests that run beside this one, without a log, may have turned these lines off.
    tracing::callsite::rebuild_interest_cache();
    bench.store.set_mail_password("wrong", &local()).unwrap();
    bench.fail_snapshot();
    bench.tick();
    let refused = bench.store.mail_backlog().unwrap().unwrap();
    assert_eq!(refused.failure, MailFailure::SignInRefused);
    bench.store.set_mail_password(PASSWORD, &local()).unwrap();
    assert!(bench.store.has_mail_password().unwrap());
    assert_eq!(bench.number("SELECT COUNT(*) FROM mail_password"), 1);
    bench.tick_after_the_wait();
    assert_eq!(send_test(&bench.store).unwrap(), Test::Sent);
    let received = bench.received();
    assert_eq!(received.len(), 2);
    assert!(
        received
            .iter()
            .all(|it| it.user.as_deref() == Some("mailer"))
    );

    // More revisions, and a snapshot, with the password stored.
    bench.activate(&format!("schema = 1\nstore.min_free_mb = 3000\n{user}"));
    bench.write_snapshot();
    let password = bench.store.mail_password().unwrap().unwrap();
    assert_eq!(password.expose(), PASSWORD);
    assert!(!format!("{password:?}").contains(PASSWORD));
    let export = bench.store.active().unwrap().unwrap().toml.clone();
    assert!(export.contains("user = \"mailer\""));
    let database = everything_but_the_password(&raw(bench.folder.path()));
    assert!(database.contains("alert.sent") && database.contains("revision.activated"));
    for text in [&export, &database, &log.text()] {
        for secret in [PASSWORD, "hunter2", "wrong"] {
            assert!(!text.contains(secret), "{text}");
        }
    }
    for email in &received {
        assert!(!email.data.contains("hunter2"));
    }
    assert!(
        log.text()
            .contains("the password of the mail server was set")
    );
    assert!(log.text().contains("sign_in_refused"));

    assert!(bench.store.remove_mail_password().unwrap());
    assert!(!bench.store.remove_mail_password().unwrap());
    assert!(!bench.store.has_mail_password().unwrap());
}

#[test]
fn a_snapshot_keeps_the_password_and_a_restore_drops_the_emails_that_wait() {
    let mut bench = Bench::new();
    bench.store.set_mail_password(PASSWORD, &local()).unwrap();
    // One email that left, and one that waits.
    bench.fail_snapshot();
    bench.tick();
    bench.write_snapshot();
    bench.server.set(Mode::Down);
    bench.fail_snapshot();
    bench.tick();
    assert_eq!((bench.waiting(), bench.received().len()), (1, 1));

    let restored = tempfile::tempdir().unwrap();
    let copy = restored.path().join(crate::store::DATABASE_FILE);
    bench.store.copy_database(&copy, Timestamp::now()).unwrap();
    let store = Store::open(restored.path()).unwrap();
    assert_eq!(number(restored.path(), "SELECT COUNT(*) FROM outbox"), 2);
    store.hold_after_restore().unwrap().unwrap();
    // It may have left after the snapshot: it is not sent again.
    let left = "SELECT COUNT(*) FROM outbox WHERE sent_at IS NOT NULL";
    assert_eq!(number(restored.path(), left), 1);
    assert_eq!(number(restored.path(), "SELECT COUNT(*) FROM outbox"), 1);
    assert_eq!(store.mail_backlog().unwrap(), None);
    let password = store.mail_password().unwrap().unwrap();
    assert_eq!(password.expose(), PASSWORD);
    // The database in use keeps what waits.
    assert_eq!(bench.waiting(), 1);
}

#[test]
fn the_look_for_emails_goes_on_while_the_configuration_cannot_be_used() {
    let mut bench = Bench::new();
    bench.server.set(Mode::Down);
    bench.fail_snapshot();
    bench.tick();
    raw(bench.folder.path())
        .execute("UPDATE config_revisions SET toml = 'schema = 2'", [])
        .unwrap();
    bench.restart();
    bench.server.set(Mode::Accept);
    bench.tick();
    // Nothing can be sent, and nothing is lost.
    assert_eq!(bench.waiting(), 1);
    assert!(bench.received().is_empty());
    // An incident that opens now has no settings to send an email with.
    bench.write_snapshot();
    bench.fail_snapshot();
    assert_eq!(bench.waiting(), 0);
}
