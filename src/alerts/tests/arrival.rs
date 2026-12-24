//! The email about new documents: when it leaves, what it counts, and what holds it back.

use jiff::SignedDuration;

use super::*;
use crate::store::tests::{add_document, add_duplicate, leave_queue, shift_clock};

const QUEUE: &str = "[[queue]]\nid = \"inbox\"\nlabel = \"Inbox\"\n";

impl Bench {
    /// With the mail server, the queue `inbox` and these lines of `[alerts]`.
    fn with_queue(alerts: &str) -> Self {
        let bench = Self::without_server();
        bench.set_alerts(alerts);
        bench
    }

    fn set_alerts(&self, alerts: &str) {
        self.configure(&format!("[alerts]\n{alerts}{QUEUE}"));
    }

    /// Takes this many files as one intake cycle does, and ends the cycle.
    fn arrive(&self, number: usize) -> Vec<String> {
        let ids = (0..number)
            .map(|_| add_document(&self.store, "scan.pdf", b"x"))
            .collect();
        self.end_cycle();
        ids
    }

    /// What intake does at the end of a cycle that took a document.
    fn end_cycle(&self) {
        let active = self.store.active().unwrap().unwrap();
        let config = active.config.as_ref().unwrap();
        let announces = config.smtp.is_some() && config.alerts.arrival;
        self.store.note_arrival(announces).unwrap();
    }

    /// Pointsman stops and starts again.
    fn restart(&mut self) {
        let store = Arc::new(Store::open(self.folder.path()).unwrap());
        self.alerts = Alerts::new(store.clone());
        self.store = store;
    }

    /// Whether new documents are noted as to announce.
    fn is_noted(&self) -> bool {
        self.number("SELECT noted_at IS NOT NULL FROM arrivals") == 1
    }

    /// The emails about new documents that the server took.
    fn arrivals(&self) -> Vec<String> {
        let emails = self.received().into_iter().map(|email| email.data);
        emails
            .filter(|email| email.contains("Subject: Pointsman: new documents wait"))
            .collect()
    }
}

/// This many minutes after the start of the test.
fn after(minutes: i64) {
    shift_clock(SignedDuration::from_mins(minutes));
}

#[test]
fn new_documents_send_one_email_with_the_count_of_all_that_wait() {
    // No mail server yet: what arrives now is never announced.
    let mut bench = Bench::without_server();
    bench.activate(&format!("schema = 1\n{QUEUE}"));
    bench.arrive(2);
    assert!(!bench.is_noted());
    // A configuration that names no arrival setting has the arrival email on.
    bench.configure(QUEUE);
    bench.tick();
    assert!(bench.received().is_empty());

    bench.arrive(1);
    assert!(bench.is_noted());
    for _ in 0..3 {
        bench.tick();
    }
    let received = bench.received();
    assert_eq!(received.len(), 1);
    assert_eq!(received[0].to, ["admin@example.org"]);
    assert!(received[0].was_encrypted);
    let email = &received[0].data;
    assert!(email.contains("Subject: Pointsman: new documents wait"));
    assert!(email.contains("New documents arrived. 3 documents wait in Pointsman."));
    // No address of Pointsman, no link; and no name in any case.
    assert!(!email.contains("http"), "{email}");
    assert!(!email.contains("scan"), "{email}");
    assert!(!email.to_lowercase().contains("inbox"), "{email}");

    // The journal tells that the email left, and the count that it told.
    let sent = bench.events("alert.sent");
    assert_eq!(sent, [serde_json::json!({"email": "arrival", "count": 3})]);
    let recorded = "SELECT COUNT(*) FROM journal_events WHERE kind = 'alert.sent'
                    AND actor_kind || ':' || actor_id = 'system:alerts'
                    AND document_id IS NULL AND at = (SELECT sent_at FROM arrivals)";
    assert_eq!(bench.number(recorded), 1);
    assert!(!bench.is_noted());
    // The outbox of the incidents has no part in it.
    assert_eq!(bench.number("SELECT COUNT(*) FROM outbox"), 0);
}

#[test]
fn one_document_is_told_in_the_singular_and_in_french() {
    let mut bench = Bench::with_queue("language = \"fr\"\n");
    bench.arrive(1);
    bench.tick();
    let received = bench.received();
    assert_eq!(received.len(), 1);
    let email = &received[0].data;
    assert!(
        email.contains("Un document attend dans Pointsman."),
        "{email}"
    );
}

#[test]
fn the_arrival_email_turned_off_sends_nothing_also_after_it_is_turned_on() {
    let mut bench = Bench::with_queue("arrival = false\n");
    bench.arrive(1);
    bench.tick();
    assert!(!bench.is_noted());
    bench.set_alerts("");
    bench.tick();
    assert!(bench.received().is_empty());
    // What arrives from now on is announced, with the count of all that wait.
    bench.arrive(1);
    bench.tick();
    let emails = bench.arrivals();
    assert_eq!(emails.len(), 1);
    assert!(emails[0].contains("2 documents wait in Pointsman."));

    // Turned off while documents wait for the end of the pause: they are never announced.
    bench.arrive(1);
    assert!(bench.is_noted());
    bench.set_alerts("arrival = false\n");
    assert!(!bench.is_noted());
    bench.set_alerts("");
    after(61);
    bench.tick();
    assert_eq!(bench.arrivals().len(), 1);
}

#[test]
fn what_arrives_during_the_pause_is_announced_by_one_email_at_its_end() {
    let mut bench = Bench::with_queue("");
    bench.arrive(1);
    bench.tick();
    assert_eq!(bench.arrivals().len(), 1);
    // Five files, in five cycles: no email, whatever arrives.
    for _ in 0..5 {
        bench.arrive(1);
        bench.tick();
    }
    after(59);
    bench.tick();
    assert_eq!(bench.arrivals().len(), 1);
    assert!(bench.is_noted());

    after(61);
    for _ in 0..3 {
        bench.tick();
    }
    let emails = bench.arrivals();
    assert_eq!(emails.len(), 2);
    assert!(emails[1].contains("6 documents wait in Pointsman."));
    assert_eq!(bench.events("alert.sent")[1]["count"], 6);
    // The pause starts again.
    bench.arrive(1);
    after(120);
    bench.tick();
    assert_eq!(bench.arrivals().len(), 2);
    after(122);
    bench.tick();
    assert_eq!(bench.arrivals().len(), 3);
}

#[test]
fn the_pause_is_the_one_that_the_administrator_set() {
    let mut bench = Bench::with_queue("arrival_pause = 5\n");
    bench.arrive(1);
    bench.tick();
    bench.arrive(1);
    after(4);
    bench.tick();
    assert_eq!(bench.arrivals().len(), 1);
    after(6);
    bench.tick();
    assert_eq!(bench.arrivals().len(), 2);
}

#[test]
fn no_email_leaves_when_none_of_the_new_documents_still_waits() {
    let mut bench = Bench::with_queue("");
    bench.arrive(2);
    bench.tick();
    assert_eq!(bench.arrivals().len(), 1);
    // Two new ones, routed before the pause ends, while the two older ones wait.
    for id in bench.arrive(2) {
        leave_queue(bench.folder.path(), &id);
    }
    assert!(bench.is_noted());
    after(61);
    bench.tick();
    assert_eq!(bench.arrivals().len(), 1);
    assert!(!bench.is_noted());
    after(600);
    bench.tick();
    assert_eq!(bench.arrivals().len(), 1);
    // The pause is over: the next document is announced at once.
    bench.arrive(1);
    bench.tick();
    let emails = bench.arrivals();
    assert_eq!(emails.len(), 2);
    assert!(emails[1].contains("3 documents wait in Pointsman."));
}

#[test]
fn a_document_held_as_a_duplicate_is_announced_as_a_new_one() {
    let mut bench = Bench::with_queue("");
    let first = bench.arrive(1);
    bench.tick();
    after(61);
    add_duplicate(&bench.store, "scan.pdf", b"x", &first[0]);
    bench.end_cycle();
    assert_eq!(
        bench.number("SELECT COUNT(*) FROM documents WHERE state = 'held'"),
        1
    );
    bench.tick();
    let emails = bench.arrivals();
    assert_eq!(emails.len(), 2);
    assert!(emails[1].contains("2 documents wait in Pointsman."));
}

#[test]
fn an_arrival_noted_during_the_pause_leaves_at_its_end_after_a_restart() {
    let mut bench = Bench::with_queue("");
    bench.arrive(1);
    bench.tick();
    bench.arrive(2);
    bench.restart();
    bench.tick();
    assert_eq!(bench.arrivals().len(), 1);
    after(61);
    bench.tick();
    let emails = bench.arrivals();
    assert_eq!(emails.len(), 2);
    assert!(emails[1].contains("3 documents wait in Pointsman."));
}

#[test]
fn an_arrival_email_waits_while_the_server_is_down_and_leaves_once() {
    let mut bench = Bench::with_queue("");
    bench.server.set(Mode::Down);
    bench.arrive(1);
    bench.tick();
    let down = |waiting| MailBacklog {
        waiting,
        failure: MailFailure::ConnectionRefused,
    };
    assert_eq!(bench.store.mail_backlog().unwrap(), Some(down(1)));
    // Within the minute, the server is left alone; then minute after minute.
    for _ in 0..3 {
        bench.tick();
    }
    assert_eq!(bench.server.connections(), 1);
    bench.tick_after_the_wait();
    assert_eq!(bench.server.connections(), 2);
    assert!(bench.events("alert.sent").is_empty());
    // An email about an incident waits beside it: the notice counts both.
    bench.fail_snapshot();
    bench.tick_after_the_wait();
    assert_eq!(bench.store.mail_backlog().unwrap(), Some(down(2)));

    // Also after a restart. One more document arrives meanwhile.
    bench.restart();
    bench.arrive(1);
    bench.server.set(Mode::Accept);
    for _ in 0..3 {
        bench.tick();
    }
    let emails = bench.arrivals();
    assert_eq!(emails.len(), 1);
    assert!(emails[0].contains("2 documents wait in Pointsman."));
    assert_eq!(bench.received().len(), 2);
    assert_eq!(bench.store.mail_backlog().unwrap(), None);
    assert_eq!(bench.events("alert.sent").len(), 2);
    assert_eq!(
        bench.number("SELECT last_failure IS NULL AND failed_at IS NULL FROM arrivals"),
        1
    );
}

#[test]
fn an_arrival_is_dropped_when_the_mail_server_leaves_and_after_a_restore() {
    let mut bench = Bench::with_queue("");
    bench.server.set(Mode::Down);
    bench.arrive(1);
    bench.tick();
    assert!(bench.is_noted());

    // The copy of a snapshot: the email may have left since.
    let restored = tempfile::tempdir().unwrap();
    let copy = restored.path().join(crate::store::DATABASE_FILE);
    bench.store.copy_database(&copy, Timestamp::now()).unwrap();
    let store = Store::open(restored.path()).unwrap();
    let noted = "SELECT noted_at IS NOT NULL FROM arrivals";
    assert_eq!(number(restored.path(), noted), 1);
    store.hold_after_restore().unwrap().unwrap();
    assert_eq!(number(restored.path(), noted), 0);
    assert_eq!(store.mail_backlog().unwrap(), None);
    assert!(bench.is_noted());

    // The mail server leaves the configuration, and comes back.
    bench.activate(&format!("schema = 1\n{QUEUE}"));
    assert!(!bench.is_noted());
    assert_eq!(bench.store.mail_backlog().unwrap(), None);
    bench.set_alerts("");
    bench.server.set(Mode::Accept);
    bench.tick_after_the_wait();
    assert!(bench.received().is_empty());
}

#[test]
fn an_arrival_waits_while_the_configuration_cannot_be_used() {
    let mut bench = Bench::with_queue("");
    bench.arrive(1);
    raw(bench.folder.path())
        .execute("UPDATE config_revisions SET toml = 'schema = 2'", [])
        .unwrap();
    bench.restart();
    bench.tick();
    assert!(bench.received().is_empty());
    assert!(bench.is_noted());
}
