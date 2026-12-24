//! The digest: when it leaves, what it counts, and what holds it back. The clock is the one
//! of the test: the task and the store read the same one.

use jiff::civil::DateTime;
use serde_json::json;

use super::*;
use crate::intake::{InputStatus, Reason};
use crate::store::tests::{add_document, add_duplicate, clock, shift_clock};

/// A queue and an input, both named as nothing in an email may be.
const PLACES: &str = "[[queue]]\nid = \"inbox\"\nlabel = \"secret\"\n\
                      [[input]]\nid = \"scans\"\nlabel = \"secret\"\npath = \"/srv/secret\"\n\
                      queue = \"inbox\"\n";

fn zurich() -> TimeZone {
    TimeZone::get("Europe/Zurich").unwrap()
}

/// Sets the clock to this time of the clocks of Zurich. 2026-12-21 is a Monday.
fn set_time(time: &str) {
    let time: DateTime = time.parse().unwrap();
    set_clock(zurich().to_timestamp(time).unwrap());
}

fn set_clock(time: Timestamp) {
    shift_clock(time.duration_since(Timestamp::now()));
}

impl Bench {
    /// Started at this time with a mail server, the places and these lines of `[alerts]`.
    fn started(time: &str, alerts: &str) -> Self {
        set_time(time);
        let mut bench = Self::without_server();
        bench.watch_the_clock();
        bench.set_digest(alerts);
        bench
    }

    /// The task reads the days and the time of the digest on the clock of the test.
    fn watch_the_clock(&mut self) {
        let (store, monitor) = (self.store.clone(), self.monitor.clone());
        self.alerts = Alerts::with(store, monitor, Box::new(clock), zurich());
    }

    fn set_digest(&self, alerts: &str) {
        self.configure(&format!("[alerts]\n{alerts}{PLACES}"));
    }

    /// Pointsman stops, and starts again at this time.
    fn start_again(&mut self, time: &str) {
        set_time(time);
        self.restart();
        self.watch_the_clock();
    }

    /// Looks several times, as the task does every second.
    fn look(&mut self) {
        for _ in 0..3 {
            self.tick();
        }
    }

    /// The digests that the server took.
    fn digests(&self) -> Vec<String> {
        let emails = self.received().into_iter().map(|email| email.data);
        emails
            .filter(|email| email.contains("Subject: Pointsman: what waits"))
            .collect()
    }

    fn has_failure(&self) -> bool {
        self.number("SELECT last_failure IS NOT NULL FROM digests") == 1
    }
}

#[test]
fn a_chosen_day_at_the_chosen_time_sends_one_digest() {
    // Without another choice: Monday and Thursday at 07:00.
    let mut bench = Bench::started("2026-12-21T06:58:00", "");
    bench.look();
    assert!(bench.received().is_empty());

    set_time("2026-12-21T07:00:05");
    bench.look();
    let received = bench.received();
    assert_eq!(received.len(), 1);
    assert_eq!(received[0].to, ["admin@example.org"]);
    assert!(received[0].was_encrypted);
    assert_eq!(bench.digests().len(), 1);
    // The journal tells that the digest left, and what it told.
    let nothing = json!({
        "email": "digest", "waiting": 0, "held": 0, "not_taken": {}, "incidents": {},
    });
    assert_eq!(bench.events("alert.sent"), std::slice::from_ref(&nothing));
    let recorded = "SELECT COUNT(*) FROM journal_events WHERE kind = 'alert.sent'
                    AND actor_kind || ':' || actor_id = 'system:alerts'
                    AND document_id IS NULL AND routing_id IS NULL";
    assert_eq!(bench.number(recorded), 1);
    // The mark is the digest time itself, not the time of the sending.
    let handled = "SELECT handled_at = '2026-12-21T06:00:00.000Z' FROM digests";
    assert_eq!(bench.number(handled), 1);
    assert_eq!(bench.number("SELECT COUNT(*) FROM outbox"), 0);

    // The rest of the day, and the days that are not chosen, send nothing.
    for time in [
        "2026-12-21T23:59:00",
        "2026-12-22T07:00:05",
        "2026-12-23T07:00:05",
        "2026-12-24T06:59:00",
    ] {
        set_time(time);
        bench.look();
        assert_eq!(bench.digests().len(), 1, "{time}");
    }
    // Thursday at 07:00 does.
    set_time("2026-12-24T07:00:00");
    bench.look();
    assert_eq!(bench.digests().len(), 2);
    assert_eq!(bench.events("alert.sent"), [nothing.clone(), nothing]);
    // A clock that is set back over a digest time sends nothing again.
    set_time("2026-12-24T06:00:00");
    bench.look();
    set_time("2026-12-24T07:01:00");
    bench.look();
    assert_eq!(bench.digests().len(), 2);
}

#[test]
fn other_days_and_another_time_are_followed() {
    let alerts = "digest_days = [\"wed\", \"sun\"]\ndigest_at = \"16:30\"\n";
    let mut bench = Bench::started("2026-12-21T06:58:00", alerts);
    // Not at the times of the defaults.
    for time in ["2026-12-21T07:00:05", "2026-12-23T16:29:00"] {
        set_time(time);
        bench.look();
        assert!(bench.received().is_empty(), "{time}");
    }
    set_time("2026-12-23T16:30:01");
    bench.look();
    assert_eq!(bench.digests().len(), 1);
    set_time("2026-12-24T16:30:01");
    bench.look();
    assert_eq!(bench.digests().len(), 1);
    set_time("2026-12-27T16:31:00");
    bench.look();
    assert_eq!(bench.digests().len(), 2);
}

#[test]
fn no_day_and_no_mail_server_send_no_digest() {
    let mut bench = Bench::started("2026-12-21T06:58:00", "digest_days = []\n");
    for time in ["2026-12-21T07:00:05", "2026-12-24T07:00:05"] {
        set_time(time);
        bench.look();
    }
    assert!(bench.received().is_empty());
    assert_eq!(bench.server.connections(), 0);

    // Days, but no mail server.
    bench.activate(&format!("schema = 1\n{PLACES}"));
    set_time("2026-12-28T07:00:05");
    bench.look();
    assert_eq!(bench.server.connections(), 0);
    // The mail server comes: the digest times that passed without it give nothing.
    set_time("2026-12-29T10:00:00");
    bench.set_digest("");
    bench.look();
    assert!(bench.received().is_empty());
    assert_eq!(bench.store.mail_backlog().unwrap(), None);
    set_time("2026-12-31T07:00:05");
    bench.look();
    assert_eq!(bench.digests().len(), 1);
}

#[test]
fn a_digest_tells_the_counts_and_no_name_and_no_age() {
    let mut bench = Bench::started("2026-12-21T06:00:00", "kinds = []\nlanguage = \"en\"\n");
    let first = add_document(&bench.store, "secret.pdf", b"x");
    add_document(&bench.store, "secret-2.pdf", b"y");
    // Held, and among those that wait.
    add_duplicate(&bench.store, "secret-3.pdf", b"x", &first);
    let mut status = InputStatus::default();
    status.count(Reason::Waiting, 2);
    status.count(Reason::Ignored, 1);
    bench.monitor.set_status("scans", status);
    // An input that the configuration does not name is not on the overview either.
    let mut gone = InputStatus::default();
    gone.count(Reason::Empty, 7);
    bench.monitor.set_status("removed", gone);
    bench.fail_snapshot();

    set_time("2026-12-21T07:00:05");
    bench.look();
    let digests = bench.digests();
    assert_eq!(digests.len(), 1);
    let digest = &digests[0];
    for line in [
        "This is what waits in Pointsman at this moment.",
        "3 documents wait. One of them is held.",
        "3 files are in the input folders and were not taken:",
        "- 2 waiting until unchanged for long enough",
        "- 1 with an ignored name",
        "One incident is open:",
        "- 1: the nightly snapshot failed",
    ] {
        assert!(digest.contains(line), "{line}\n{digest}");
    }
    // No name of a document, a queue, an input or a folder; no link without the address.
    let (_, body) = digest.split_once("This is what waits").unwrap();
    let lower = body.to_lowercase();
    for name in ["secret", "inbox", "scans", "/srv", ".pdf", "http"] {
        assert!(!lower.contains(name), "{name}\n{digest}");
    }
    // No age and no time of a document: the only times are those of the email itself.
    for word in ["oldest", "since", "ago", "hour", "minute", "day"] {
        assert!(!lower.contains(word), "{word}\n{digest}");
    }
    assert!(!digest.contains(" 7 "), "{digest}");

    let sent = bench.events("alert.sent");
    let expected = json!({
        "email": "digest", "waiting": 3, "held": 1,
        "not_taken": {"waiting": 2, "ignored": 1},
        "incidents": {"snapshot_failed": 1},
    });
    assert_eq!(sent, [expected]);
    // The counts are those of the store, which the overview shows.
    let waiting = bench.store.waiting().unwrap();
    assert_eq!((waiting["inbox"].count, waiting["inbox"].held), (3, 1));
    assert_eq!(bench.store.open_incidents().unwrap().len(), 1);
}

#[test]
fn a_digest_is_also_sent_when_nothing_waits_and_says_so() {
    let alerts = "language = \"fr\"\n";
    let mut bench = Bench::started("2026-12-21T06:58:00", alerts);
    bench.configure(&format!(
        "address = \"https://pointsman.example.org/\"\n[alerts]\n{alerts}{PLACES}"
    ));
    set_time("2026-12-21T07:00:05");
    bench.look();
    let digests = bench.received();
    assert_eq!(digests.len(), 1);
    let digest = &digests[0].data;
    assert!(digest.contains("Pointsman : ce qui attend"), "{digest}");
    assert!(digest.contains("Rien n'attend dans Pointsman"), "{digest}");
    // One link, to the overview, without identifier.
    let links: Vec<&str> = digest
        .split_whitespace()
        .filter(|word| word.starts_with("http"))
        .collect();
    assert_eq!(links, ["https://pointsman.example.org/"]);
}

#[test]
fn a_stop_over_several_digest_times_gives_one_digest() {
    let mut bench = Bench::started("2026-12-21T06:58:00", "");
    add_document(&bench.store, "scan.pdf", b"x");
    // Stopped over Monday and Thursday, and over the Monday after.
    bench.start_again("2026-12-29T10:00:00");
    add_document(&bench.store, "scan.pdf", b"y");
    bench.look();
    let digests = bench.digests();
    assert_eq!(digests.len(), 1);
    // With the counts of the moment at which it leaves.
    assert!(digests[0].contains("2 documents wait."), "{}", digests[0]);
    // Another start changes nothing.
    bench.start_again("2026-12-29T11:00:00");
    bench.look();
    assert_eq!(bench.digests().len(), 1);
    set_time("2026-12-31T07:00:05");
    bench.look();
    assert_eq!(bench.digests().len(), 2);
}

#[test]
fn one_digest_waits_for_a_mail_server_that_is_down() {
    let mut bench = Bench::started("2026-12-21T06:58:00", "");
    bench.server.set(Mode::Down);
    bench.look();
    assert_eq!(bench.store.mail_backlog().unwrap(), None);

    set_time("2026-12-21T07:00:05");
    bench.look();
    // One attempt a minute, and the notice counts the digest.
    assert_eq!(bench.server.connections(), 1);
    let backlog = MailBacklog {
        waiting: 1,
        failure: MailFailure::ConnectionRefused,
    };
    assert_eq!(bench.store.mail_backlog().unwrap(), Some(backlog));
    bench.tick_after_the_wait();
    assert_eq!(bench.server.connections(), 2);
    // A second digest time passes, and a restart: still one digest waits.
    bench.start_again("2026-12-24T08:00:00");
    bench.server.set(Mode::Down);
    bench.tick();
    assert_eq!(bench.store.mail_backlog().unwrap(), Some(backlog));
    assert!(bench.events("alert.sent").is_empty());

    add_document(&bench.store, "scan.pdf", b"x");
    bench.server.set(Mode::Accept);
    bench.tick_after_the_wait();
    bench.look();
    let digests = bench.digests();
    assert_eq!(digests.len(), 1);
    assert!(digests[0].contains("One document waits."), "{}", digests[0]);
    assert_eq!(bench.store.mail_backlog().unwrap(), None);
    assert!(!bench.has_failure());
    assert_eq!(bench.events("alert.sent").len(), 1);
}

#[test]
fn no_digest_is_sent_for_a_time_before_its_settings() {
    // Monday at 08:00: the digest time of this day lies before the start.
    let mut bench = Bench::started("2026-12-21T08:00:00", "");
    bench.look();
    assert!(bench.received().is_empty());

    // Tuesday at 09:00, the days change to one whose time has passed today.
    set_time("2026-12-22T09:00:00");
    bench.set_digest("digest_days = [\"tue\"]\n");
    bench.look();
    assert!(bench.received().is_empty());
    // So does the time, to one that has passed today.
    bench.set_digest("digest_days = [\"tue\"]\ndigest_at = \"08:30\"\n");
    bench.look();
    assert!(bench.received().is_empty());
    // A time that is still to come today is followed.
    bench.set_digest("digest_days = [\"tue\"]\ndigest_at = \"09:30\"\n");
    set_time("2026-12-22T09:30:02");
    bench.look();
    assert_eq!(bench.digests().len(), 1);

    // A change of another setting moves nothing: the next digest leaves in its time.
    set_time("2026-12-29T09:00:00");
    bench.set_digest("digest_days = [\"tue\"]\ndigest_at = \"09:30\"\narrival = false\n");
    let handled = "SELECT handled_at = '2026-12-22T08:30:00.000Z' FROM digests";
    assert_eq!(bench.number(handled), 1);
    set_time("2026-12-29T09:31:00");
    bench.look();
    assert_eq!(bench.digests().len(), 2);
}

#[test]
fn a_change_of_the_settings_drops_a_digest_that_waits() {
    let mut bench = Bench::started("2026-12-21T06:58:00", "");
    bench.server.set(Mode::Down);
    set_time("2026-12-21T07:00:05");
    bench.tick();
    assert!(bench.has_failure());
    // No day any more: nothing waits, and nothing leaves once the server is back.
    bench.set_digest("digest_days = []\n");
    assert!(!bench.has_failure());
    assert_eq!(bench.store.mail_backlog().unwrap(), None);
    bench.server.set(Mode::Accept);
    bench.tick_after_the_wait();
    bench.set_digest("");
    bench.look();
    assert!(bench.received().is_empty());
}

#[test]
fn a_digest_that_waits_is_dropped_after_a_restore() {
    let mut bench = Bench::started("2026-12-21T06:58:00", "");
    bench.server.set(Mode::Down);
    set_time("2026-12-21T07:00:05");
    bench.tick();
    assert!(bench.has_failure());

    // The copy of a snapshot, started three days later: no digest for the past.
    let restored = tempfile::tempdir().unwrap();
    let copy = restored.path().join(crate::store::DATABASE_FILE);
    bench.store.copy_database(&copy, Timestamp::now()).unwrap();
    set_time("2026-12-24T08:00:00");
    let store = Arc::new(Store::open(restored.path()).unwrap());
    store.hold_after_restore().unwrap().unwrap();
    assert_eq!(store.mail_backlog().unwrap(), None);
    bench.store = store.clone();
    bench.alerts = Alerts::with(store, bench.monitor.clone(), Box::new(clock), zurich());
    bench.server.set(Mode::Accept);
    bench.look();
    assert!(bench.received().is_empty());
    set_time("2026-12-28T07:00:05");
    bench.look();
    assert_eq!(bench.digests().len(), 1);
}

#[test]
fn a_time_that_the_clocks_skip_or_repeat_sends_one_digest() {
    // On 2027-03-28 the clocks of Zurich go from 02:00 to 03:00: 02:30 does not exist.
    let alerts = "digest_days = [\"sun\"]\ndigest_at = \"02:30\"\n";
    let mut bench = Bench::started("2027-03-27T12:00:00", alerts);
    set_time("2027-03-28T03:10:00");
    bench.look();
    assert!(bench.received().is_empty());
    // As much later as the clocks skip.
    for time in ["2027-03-28T03:30:01", "2027-03-28T04:30:01"] {
        set_time(time);
        bench.look();
        assert_eq!(bench.digests().len(), 1, "{time}");
    }

    // The Sundays of the summer give one digest, at the first look.
    set_time("2027-10-30T12:00:00");
    bench.look();
    assert_eq!(bench.digests().len(), 2);
    // On 2027-10-31 they show 02:30 twice: the first one counts.
    for (time, digests) in [
        ("2027-10-31T00:29:00Z", 2),
        ("2027-10-31T00:30:01Z", 3),
        ("2027-10-31T01:29:00Z", 3),
        ("2027-10-31T01:30:01Z", 3),
        ("2027-10-31T12:00:00Z", 3),
    ] {
        set_clock(time.parse().unwrap());
        bench.look();
        assert_eq!(bench.digests().len(), digests, "{time}");
    }
}

#[test]
fn a_digest_waits_while_the_configuration_cannot_be_used() {
    let mut bench = Bench::started("2026-12-21T06:58:00", "");
    raw(bench.folder.path())
        .execute("UPDATE config_revisions SET toml = 'schema = 2'", [])
        .unwrap();
    bench.start_again("2026-12-21T07:00:05");
    bench.look();
    assert!(bench.received().is_empty());
    assert_eq!(bench.store.mail_backlog().unwrap(), None);
}

#[test]
fn a_digest_due_at_the_start_waits_until_intake_looked_at_the_inputs() {
    let mut bench = Bench::started("2026-12-21T06:58:00", "");
    set_time("2026-12-21T07:00:05");
    // As after a start: intake did not look at the input yet.
    bench.alerts.settled = Some(Instant::now() + Duration::from_secs(3600));
    bench.look();
    assert!(bench.digests().is_empty());

    let mut status = InputStatus::default();
    status.count(Reason::UnreadableName, 2);
    bench.monitor.set_status("scans", status);
    bench.look();
    let digests = bench.digests();
    assert_eq!(digests.len(), 1);
    assert!(digests[0].contains("2 files"), "{}", digests[0]);

    // An input that intake never reaches holds the digest back for a time only.
    let mut bench = Bench::started("2026-12-21T06:58:00", "");
    set_time("2026-12-21T07:00:05");
    bench.alerts.settled = Some(Instant::now());
    bench.look();
    assert_eq!(bench.digests().len(), 1);
}
