//! The purges of the originals, the fingerprints and the journal.

use std::collections::{BTreeMap, BTreeSet};

use super::*;
use crate::routing::{DiscardAnswer, ReturnAnswer, Submission, UndoAnswer};
use crate::store::tests::add_file;
use crate::store::{
    ActivationError, CopyChoice, Decisions, Delivered, Original, Pause, RoutingState, SettledAs,
};

const ON: &str = "store.purge = true";
const DAY: Duration = Duration::from_hours(24);

/// The steps of the purges, in their order.
const PURGES: [Step; 7] = [
    Step::ExpireOriginal,
    Step::ListOriginals,
    Step::DeleteOriginal,
    Step::SyncOriginals,
    Step::PurgeFingerprints,
    Step::ForgetDocument,
    Step::PurgeEvents,
];

impl World {
    /// With a destination, the purges as told, and a clock that begins at the real time, as
    /// the store writes it.
    fn purging(settings: &str) -> Self {
        let mut world = Self::empty(&Timestamp::now().to_string());
        fs::create_dir(world.root.path().join("archive")).unwrap();
        world.set(settings);
        world.tick();
        world
    }

    fn configured(&self, settings: &str) -> String {
        let folder = self.root.path().join("archive");
        format!(
            "schema = 1\n{settings}\n[[destination]]\nid = \"archive\"\npath = \"{}\"\n\
             [[queue]]\nid = \"inbox\"\nlabel = \"Inbox\"\n[[entry]]\nid = \"all\"\n\
             queue = \"inbox\"\nlabel = \"All\"\ndescription = \"All\"\n\
             route = [{{ copy = \"archive\" }}, {{ release = true }}]\n",
            folder.display()
        )
    }

    fn set(&self, settings: &str) {
        let person = PersonActor::local().into();
        self.store
            .activate_confirmed(&self.configured(settings), Source::Import, None, &person)
            .unwrap();
    }

    /// Lets days pass while the process runs, then ticks: the nights in between are one.
    fn pass(&mut self, days: u32) {
        self.clock.pass(DAY * days);
        self.tick();
    }

    fn now(&self) -> Timestamp {
        self.clock.0.lock().unwrap().clock
    }

    /// Has the store write the time of the clock of this world.
    fn follow_clock(&self) {
        shift_clock(self.now().duration_since(Timestamp::now()));
    }

    /// The clock of the whole machine is set to this time.
    fn set_clock(&mut self, at: Timestamp) {
        self.clock.set(at);
        self.follow_clock();
        self.tick();
    }

    /// Lets days pass on the whole machine, one night after the other.
    fn live(&mut self, days: u32) {
        for _ in 0..days {
            self.clock.pass(DAY);
            self.follow_clock();
            self.tick();
        }
    }

    /// Adds a document with the fingerprint of its content.
    fn take(&self, content: &str) -> String {
        add_file(&self.store, &format!("{SECRET}.txt"), content.as_bytes())
    }

    /// Routes a document of the queue, and returns its routing.
    fn route(&mut self, document: &str) -> String {
        let active = self.store.active().unwrap().unwrap();
        let entry = &active.config.as_ref().unwrap().entries[0];
        let decisions = Decisions {
            confirm_hold: true,
            ..Decisions::default()
        };
        let desk = self.executor.desk();
        let person = PersonActor::local();
        let Submission::Taken(ticket) = desk
            .submit(document, entry, decisions, person, None)
            .unwrap()
        else {
            panic!("not taken");
        };
        self.executor.tick();
        let detail = self.store.routing(&ticket.routing_id).unwrap().unwrap();
        assert_eq!(detail.routing.state, RoutingState::Done);
        ticket.routing_id
    }

    fn routed(&mut self, content: &str) -> String {
        let id = self.take(content);
        self.route(&id);
        id
    }

    fn discard(&self, document: &str) -> String {
        let desk = self.executor.desk();
        let choices = leave(&self.store.copies(document).unwrap());
        let answer = desk
            .discard_document(
                document,
                &choices,
                &BTreeSet::new(),
                &BTreeSet::new(),
                &PersonActor::local(),
            )
            .unwrap();
        match answer {
            DiscardAnswer::Discarded(id) => id,
            other => panic!("{other:?}"),
        }
    }

    fn discarded(&self, content: &str) -> String {
        let id = self.take(content);
        self.discard(&id);
        id
    }

    fn undo(&self, routing: &str) -> UndoAnswer {
        undo(&self.store, &self.executor.desk(), routing)
    }

    fn state(&self, document: &str) -> String {
        let sql = format!("SELECT state FROM documents WHERE id = '{document}'");
        self.query(&sql).pop().unwrap_or_else(|| "gone".to_owned())
    }

    fn has_file(&self, document: &str) -> bool {
        self.store.documents_folder().join(document).exists()
    }

    /// The state of a document, checked to tell the truth about its file.
    fn outcome(&self, document: &str) -> String {
        let state = self.state(document);
        let is_kept = !matches!(state.as_str(), "expired" | "gone");
        assert_eq!(self.has_file(document), is_kept, "{state}");
        state
    }

    fn purges(&self) -> Vec<Value> {
        self.events("purge.done")
    }

    fn incidents(&self) -> Vec<IncidentKind> {
        let incidents = self.store.open_incidents().unwrap();
        incidents.iter().map(|incident| incident.kind).collect()
    }

    fn execute(&self, sql: &str) {
        raw(&self.data()).execute_batch(sql).unwrap();
    }

    fn count(&self, table: &str) -> i64 {
        self.query(&format!("SELECT COUNT(*) FROM {table}"))[0]
    }

    fn is_held(&self, document: &str) -> bool {
        self.state(document) == "held"
    }

    /// Whether the database is whole.
    fn check_references(&self) {
        let broken = raw(&self.data()).query_row("PRAGMA foreign_key_check", [], |_| Ok(()));
        assert!(matches!(broken, Err(rusqlite::Error::QueryReturnedNoRows)));
    }

    /// As if everything about a document had ended this many days ago.
    fn age(&self, document: &str, days: i64) {
        let now = self.clock.0.lock().unwrap().clock;
        let at = now - SignedDuration::from_hours(24 * days);
        self.execute(&format!(
            "DELETE FROM journal_events WHERE document_id = '{document}';
             UPDATE documents SET state_changed_at = '{at:.3}' WHERE id = '{document}';
             UPDATE fingerprints SET last_at = '{at:.3}' WHERE fingerprint =
                 (SELECT fingerprint FROM documents WHERE id = '{document}');
             UPDATE discards SET discarded_at = '{at:.3}' WHERE document_id = '{document}';
             UPDATE routings SET started_at = '{at:.3}', ended_at = '{at:.3}'
                 WHERE document_id = '{document}'"
        ));
    }
}

fn undo(store: &Store, desk: &Desk, routing: &str) -> UndoAnswer {
    let document = store.routing(routing).unwrap().unwrap();
    let copies = store.copies(&document.routing.document_id).unwrap();
    let choices = leave(&copies);
    let announced = copies.into_iter().map(|copy| copy.id).collect();
    desk.undo(routing, &choices, &announced, &PersonActor::local())
        .unwrap()
}

/// Every copy stays where it is.
fn leave(copies: &[Delivered]) -> BTreeMap<String, CopyChoice> {
    let ids = copies.iter().map(|copy| copy.id.clone());
    ids.map(|id| (id, CopyChoice::Leave)).collect()
}

fn done(kind: &str, removed: u64) -> Value {
    json!({"kind": kind, "removed": removed})
}

/// Fails at this step until it is repaired.
fn fails_at(step: Step) -> impl Fn(Step) -> io::Result<()> {
    move |now| match now == step {
        true => Err(io::Error::other("broken")),
        false => Ok(()),
    }
}

#[test]
fn nothing_is_deleted_while_the_purges_are_off() {
    let off = "store.retention_days = 7\nstore.fingerprint_days = 8\njournal.retention_days = 7";
    for settings in ["", off] {
        let mut world = World::purging(settings);
        let documents = [world.routed("a"), world.discarded("b"), world.take("c")];
        for id in &documents {
            world.age(id, 800);
        }
        let fingerprints = world.count("fingerprints");
        let events = world.count("journal_events");
        for _ in 0..3 {
            world.pass(300);
        }
        let states = documents.each_ref().map(|id| world.outcome(id));
        assert_eq!(states, ["routed", "discarded", "queued"]);
        assert_eq!(world.count("fingerprints"), fingerprints);
        let snapshots = world.kinds().len() as i64 - 1;
        assert_eq!(world.count("journal_events"), events + snapshots);
    }
}

#[test]
fn an_original_is_deleted_after_its_period_and_its_document_stays_in_the_history() {
    let mut world = World::purging(ON);
    let documents = [world.routed("a"), world.discarded("b"), world.take("c")];
    world.pass(89);
    for (id, state) in documents.iter().zip(["routed", "discarded", "queued"]) {
        assert_eq!(world.outcome(id), state);
    }
    assert!(world.purges().is_empty());

    world.pass(2);
    for (id, state) in documents.iter().zip(["expired", "expired", "queued"]) {
        assert_eq!(world.outcome(id), state);
    }
    assert_eq!(world.purges(), [done("originals", 2)]);
    assert_eq!(world.store.history(None, 10).unwrap().len(), 2);

    // The next night has nothing to do, and says nothing.
    world.pass(1);
    assert_eq!(world.purges().len(), 1);
    assert!(world.incidents().is_empty());
}

/// A person went on without a copy that nothing tells of, so nobody needs the original for it.
#[test]
fn a_copy_that_nothing_tells_of_keeps_no_original() {
    let mut world = World::purging(ON);
    let ids = [world.routed("a"), world.routed("b")];
    let sql = "UPDATE steps SET state = 'uncertain', chosen_folder = 'x', base_path = '/' WHERE routing_id IN
                   (SELECT id FROM routings WHERE document_id =";
    world.execute(&format!("{sql} '{}')", ids[0]));
    let sql = sql.replace("uncertain", "removing");
    world.execute(&format!("{sql} '{}')", ids[1]));
    world.pass(91);
    let states = ids.each_ref().map(|id| world.outcome(id));
    assert_eq!(states, ["expired", "routed"]);
}

#[test]
fn an_administrator_sets_the_period_of_the_originals() {
    let mut world = World::purging(&format!("{ON}\nstore.retention_days = 7"));
    let id = world.routed("a");
    world.pass(6);
    assert_eq!(world.outcome(&id), "routed");
    world.pass(2);
    assert_eq!(world.outcome(&id), "expired");
}

#[test]
fn a_purge_waits_for_a_night() {
    let mut world = World::purging("");
    let id = world.routed("a");
    world.age(&id, 100);
    world.pass(1);
    // Neither when the purges are turned on, nor when their time moves over the present one.
    world.set(ON);
    for _ in 0..3 {
        world.tick();
    }
    let now = world.clock.0.lock().unwrap().clock;
    let past = zurich().to_datetime(now - SignedDuration::from_mins(2));
    world.set(&format!(
        "{ON}\nsnapshot.at = \"{}\"",
        past.strftime("%H:%M")
    ));
    world.tick();
    // Nor at a start, even when the last night was missed.
    world.clock.pass(DAY);
    world.restart();
    world.tick();
    assert_eq!(world.outcome(&id), "routed");

    world.pass(1);
    assert_eq!(world.outcome(&id), "expired");
}

#[test]
fn a_clock_that_is_wrong_for_less_than_a_day_deletes_nothing() {
    let hour = Duration::from_hours(1);
    let far = SignedDuration::from_hours(24 * 2000);
    for is_restarted in [false, true] {
        let mut world = World::purging(ON);
        let id = world.routed("a");
        world.pass(2);
        let jump = |world: &World, by: SignedDuration| {
            let now = world.clock.0.lock().unwrap().clock;
            world.clock.set(now + by);
        };
        for way in [far, SignedDuration::ZERO - far] {
            jump(&world, way);
            for _ in 0..23 {
                if is_restarted {
                    world.restart();
                }
                world.tick();
                world.clock.pass(hour);
            }
            world.tick();
            assert_eq!(world.outcome(&id), "routed", "{way}");
            jump(&world, SignedDuration::ZERO - way);
            world.tick();
        }
        assert!(!world.purges().contains(&done("originals", 1)));
        // Right again for a day, it counts as before.
        world.pass(1);
        world.pass(90);
        assert_eq!(world.outcome(&id), "expired");
    }
}

#[test]
fn a_clock_that_is_wrong_from_the_start_is_not_believed_before_a_day() {
    let mut world = World::purging(ON);
    let id = world.routed("a");
    world
        .clock
        .set(Timestamp::now() + SignedDuration::from_hours(24 * 2000));
    world.restart();
    world.tick();
    world.clock.pass(Duration::from_hours(23));
    world.tick();
    assert_eq!(world.outcome(&id), "routed");
    assert_eq!(world.count("meta"), 0);
}

/// A machine without a battery for its clock starts in 1970, and knows the time a little later.
fn start_in_1970(world: &mut World, work: impl Fn(&mut World) -> [String; 2]) -> [String; 2] {
    let now = world.now();
    world.clock.set("1970-01-01T00:00:10Z".parse().unwrap());
    world.follow_clock();
    world.restart();
    world.tick();
    let documents = work(world);
    for id in &documents {
        let told: Vec<String> = world.query(&format!(
            "SELECT at FROM journal_events WHERE document_id = '{id}'"
        ));
        assert!(told.iter().all(|at| at.starts_with("1970")), "{told:?}");
    }
    world.clock.pass(Duration::from_mins(5));
    world.follow_clock();
    world.tick();
    world.set_clock(now + SignedDuration::from_mins(10));
    documents
}

#[test]
fn what_ends_while_the_clock_is_behind_is_kept_for_the_full_periods() {
    for is_restarted in [false, true] {
        let mut world = World::purging(ON);
        // Beyond the last time found right, as it is written once in an hour.
        world.clock.pass(DAY);
        world.follow_clock();
        world.tick();
        world.clock.pass(Duration::from_mins(50));
        world.follow_clock();
        world.take("later");
        let documents = start_in_1970(&mut world, |world| {
            for unavailable in [Some("gone"), None, Some("gone")] {
                world.store.record_availability("a", unavailable).unwrap();
            }
            [world.routed("a"), world.discarded("b")]
        });
        if is_restarted {
            world.restart();
            world.tick();
        }
        let states = |world: &World| documents.each_ref().map(|id| world.outcome(id));
        assert_eq!(states(&world), ["routed", "discarded"]);
        world.live(89);
        assert_eq!(states(&world), ["routed", "discarded"]);
        world.live(3);
        assert_eq!(states(&world), ["expired", "expired"]);
        // The history and the content are known for a year.
        world.live(272);
        assert_eq!(states(&world), ["expired", "expired"]);
        assert_eq!(world.events("input.unavailable").len(), 2);
        assert_eq!(world.count("fingerprints"), 2);
        world.live(4);
        assert_eq!(states(&world), ["gone", "gone"]);
        assert_eq!(world.events("input.unavailable").len(), 1);
        assert_eq!(world.count("fingerprints"), 0);
    }
}

#[test]
fn the_last_event_tells_the_time_before_the_clock_is_first_found_right() {
    let mut world = World::purging(ON);
    let documents = start_in_1970(&mut world, |world| {
        [world.routed("a"), world.discarded("b")]
    });
    assert!(world.store.confirmed_clock().unwrap().is_none());
    world.live(92);
    assert!(documents.iter().all(|id| world.outcome(id) == "expired"));
    assert_eq!(world.count("fingerprints"), 2);
}

#[test]
fn the_clock_is_also_checked_while_the_purges_are_off() {
    let off = "snapshot.enabled = false";
    let mut world = World::purging(off);
    // Nothing happens for longer than the originals are kept.
    world.live(100);
    let documents = start_in_1970(&mut world, |world| {
        [world.routed("a"), world.discarded("b")]
    });
    world.set(&format!("{ON}\n{off}"));
    world.live(89);
    for (id, state) in documents.iter().zip(["routed", "discarded"]) {
        assert_eq!(world.outcome(id), state);
    }
    world.live(3);
    assert!(documents.iter().all(|id| world.outcome(id) == "expired"));
}

#[test]
fn a_time_that_was_found_right_too_late_goes_back_with_the_clock() {
    let mut world = World::purging(ON);
    let now = world.now();
    let days = |number: i64| SignedDuration::from_hours(24 * number);
    // For two days, the clock is more than a year ahead.
    world.set_clock(now + days(400));
    world.live(2);
    assert!(world.store.confirmed_clock().unwrap().unwrap() > now + days(400));
    world.set_clock(now + days(2));
    world.live(5);
    let confirmed = world.store.confirmed_clock().unwrap().unwrap();
    assert!(confirmed <= world.now() && world.now() - confirmed < days(1));
    let id = world.routed("a");
    // Ahead again, for a moment after a start.
    world.restart();
    world.tick();
    world.set_clock(now + days(107));
    assert_eq!(world.outcome(&id), "routed");
}

#[test]
fn a_time_that_was_found_right_too_late_is_not_believed_once_the_clock_is_corrected() {
    let mut world = World::purging(ON);
    let now = world.now();
    let days = |number: i64| SignedDuration::from_hours(24 * number);
    world.set_clock(now + days(400));
    world.live(2);
    world.set_clock(now + days(2));
    let id = world.routed("a");
    // Ahead again before a day is over. The document was dated by the ids that are ahead.
    let begun = now.to_string();
    world.execute(&format!(
        "DELETE FROM journal_events WHERE document_id = '{id}';
         UPDATE documents SET state_changed_at = '{begun}'"
    ));
    world.set_clock(now + days(107));
    assert_eq!(world.outcome(&id), "routed");
}

#[test]
fn a_clock_that_is_behind_for_a_moment_takes_nothing_back() {
    let mut world = World::purging(ON);
    world.live(2);
    let confirmed = world.store.confirmed_clock().unwrap();
    world.set_clock(world.now() - SignedDuration::from_hours(24 * 30));
    for _ in 0..23 {
        world.clock.pass(Duration::from_hours(1));
        world.follow_clock();
        world.tick();
        assert_eq!(world.store.confirmed_clock().unwrap(), confirmed);
    }
}

#[test]
fn what_ended_while_the_clock_was_ahead_counts_from_its_correction() {
    let mut world = World::purging(ON);
    let now = world.now();
    let days = |number: i64| SignedDuration::from_hours(24 * number);
    world.set_clock(now + days(4000));
    let ahead = [world.routed("a"), world.discarded("b")];
    world.set_clock(now);
    // Its id comes after those.
    let after = world.routed("c");
    for unavailable in [Some("gone"), None, Some("gone")] {
        world.store.record_availability("a", unavailable).unwrap();
    }
    let all = [&ahead[0], &ahead[1], &after];
    let states = |world: &World| all.map(|id| world.outcome(id));
    // The page says it at once.
    let (_, _, original) = world.store.original(&ahead[0]).unwrap().unwrap();
    assert!(original.end(90).unwrap().duration_since(now) < days(91));
    world.live(1);
    world.live(1);
    let log = world.log.text();
    assert!(log.contains("dated later than now"), "{log}");
    world.live(87);
    assert_eq!(states(&world), ["routed", "discarded", "routed"]);
    world.live(5);
    assert_eq!(states(&world), ["expired"; 3]);
    world.live(280);
    assert_eq!(world.count("fingerprints"), 0);
    // Their events are dated ten years ahead, and stay so; the others go.
    assert_eq!(states(&world), ["expired", "expired", "gone"]);
    assert_eq!(world.events("input.unavailable").len(), 1);
}

#[test]
fn a_restart_keeps_the_time_that_was_found_right() {
    let mut world = World::purging(ON);
    let id = world.routed("a");
    world.pass(89);
    // Never a whole day after a start: the database knows enough.
    for _ in 0..4 {
        world.restart();
        world.tick();
        world.clock.pass(Duration::from_hours(23));
        world.tick();
    }
    assert_eq!(world.outcome(&id), "expired");
}

#[test]
fn the_purges_run_whatever_becomes_of_the_snapshot() {
    let off = format!("{ON}\nsnapshot.enabled = false");
    // Skipped for lack of space, failed, off, and broken off by a panic.
    for case in 0..4 {
        let mut world = World::purging(if case == 2 { &off } else { ON });
        let id = world.routed("a");
        let written = world.kinds().len();
        match case {
            0 => world.files.set_free_space(0),
            1 => world.before(fails_at(Step::CopyDatabase)),
            _ => {}
        }
        world.clock.pass(DAY * 91);
        if case == 3 {
            world.before(|step| match step {
                Step::CopyDatabase => panic!("stopped"),
                _ => Ok(()),
            });
            assert!(catch_unwind(AssertUnwindSafe(|| world.tick())).is_err());
            world.plan = Arc::new(Mutex::new(Box::new(|_| Ok(()))));
            world.jobs.hook = Box::new(|_| Ok(()));
            world.jobs.reset();
        }
        world.tick();
        assert_eq!(world.outcome(&id), "expired", "{case}");
        assert_eq!(world.purges(), [done("originals", 1)]);
        let kinds = world.kinds().split_off(written);
        let expected: &[&str] = if case == 2 { &[] } else { &["snapshot.failed"] };
        assert_eq!(kinds, expected, "{case}");
    }
}

#[test]
fn the_snapshot_of_the_night_still_has_what_is_purged_after_it() {
    let mut world = World::purging(ON);
    let id = world.routed("a");
    world.pass(91);
    assert_eq!(world.outcome(&id), "expired");
    assert_eq!(world.contents("snapshot"), ["a"]);
}

#[test]
fn a_purge_that_fails_has_one_incident_until_one_succeeds() {
    for step in PURGES {
        let mut world = World::purging(&format!("{ON}\njournal.retention_days = 90"));
        let documents = [world.routed("a"), world.discarded("b")];
        world.before(fails_at(step));
        world.pass(91);
        assert_eq!(world.incidents(), [IncidentKind::PurgeFailed], "{step:?}");
        // While a deleted file might come back, its document stays in the history.
        let may_forget = [Step::PurgeFingerprints, Step::PurgeEvents].contains(&step);
        for id in &documents {
            assert_eq!(world.state(id) == "gone", may_forget, "{step:?}");
        }
        world.pass(1);
        assert_eq!(world.events("incident.opened").len(), 1);

        world.repair();
        world.pass(1);
        assert!(world.incidents().is_empty(), "{step:?}");
        assert_eq!(world.events("incident.resolved").len(), 1);
        for id in &documents {
            assert_eq!(world.outcome(id), "gone", "{step:?}");
        }
        world.check_references();
    }
}

#[test]
fn a_purge_that_is_turned_off_closes_its_incident() {
    let mut world = World::purging(ON);
    world.routed("a");
    world.before(fails_at(Step::DeleteOriginal));
    world.pass(91);
    assert_eq!(world.incidents(), [IncidentKind::PurgeFailed]);
    world.set("");
    assert!(world.incidents().is_empty());
}

#[test]
fn a_file_that_cannot_be_deleted_does_not_keep_the_others() {
    let mut world = World::purging(ON);
    let documents = [world.routed("a"), world.routed("b"), world.discarded("c")];
    let is_first = Mutex::new(true);
    world.before(move |step| {
        if step == Step::DeleteOriginal && std::mem::take(&mut *is_first.lock().unwrap()) {
            return Err(io::Error::other("broken"));
        }
        Ok(())
    });
    world.pass(91);
    let left = documents.iter().filter(|id| world.has_file(id)).count();
    assert_eq!(left, 1);
    // Whatever is left on the disk, no page offers it any more.
    for id in &documents {
        assert_eq!(world.state(id), "expired");
    }
    assert_eq!(world.purges(), [done("originals", 2)]);
    world.pass(1);
    assert!(documents.iter().all(|id| !world.has_file(id)));
    assert_eq!(world.purges()[1..], [done("originals", 1)]);
    assert!(world.incidents().is_empty());
}

/// Everything that may go goes at the end, wherever the process stopped first.
#[test]
fn the_next_purge_ends_the_one_that_a_stop_cut_short() {
    for step in PURGES {
        for is_second in [false, true] {
            let mut world = World::purging(&format!("{ON}\njournal.retention_days = 90"));
            let old = [world.routed("a"), world.discarded("b")];
            let waiting = world.take("c");
            let count = Mutex::new(0);
            world.before(move |now| {
                if now == step {
                    let mut count = count.lock().unwrap();
                    *count += 1;
                    assert!(*count <= i32::from(is_second), "stopped");
                }
                Ok(())
            });
            world.clock.pass(DAY * 91);
            let is_stopped = catch_unwind(AssertUnwindSafe(|| world.tick())).is_err();
            // Some steps come once in a night.
            assert!(is_stopped || is_second, "{step:?}");
            for id in old.iter().chain([&waiting]) {
                let is_offered = !["expired", "gone"].contains(&world.state(id).as_str());
                assert!(!is_offered || world.has_file(id), "{step:?}");
                assert!(world.state(id) != "gone" || !world.has_file(id));
            }
            world.check_references();
            world.plan = Arc::new(Mutex::new(Box::new(|_| Ok(()))));
            world.restart();
            world.tick();
            world.pass(1);
            assert_eq!(world.outcome(&waiting), "queued");
            assert!(old.iter().all(|id| world.outcome(id) == "gone"), "{step:?}");
            assert!(world.incidents().is_empty());
            world.check_references();
        }
    }
}

#[test]
fn a_purge_ends_soon_when_the_process_stops() {
    for step in PURGES {
        let mut world = World::purging(ON);
        let documents = [world.routed("a"), world.routed("b")];
        let stopping = world.jobs.stopping.clone();
        world.before(move |now| {
            if now == step {
                stopping.store(true, Ordering::Relaxed);
            }
            Ok(())
        });
        world.pass(91);
        assert!(world.incidents().is_empty());
        let expired = documents.iter().filter(|id| world.state(id) == "expired");
        if step == Step::ExpireOriginal {
            assert_eq!(expired.count(), 1);
            assert!(world.has_file(&documents[0]));
        }
        world.jobs.stopping.store(false, Ordering::Relaxed);
        world.repair();
        world.pass(1);
        for id in &documents {
            assert_eq!(world.outcome(id), "expired", "{step:?}");
        }
    }
}

#[test]
fn a_document_that_something_works_on_keeps_its_original() {
    let mut world = World::purging(ON);
    let documents = [world.routed("a"), world.routed("b"), world.routed("c")];
    let (desk, store) = (world.executor.desk(), world.store.clone());
    let reserved = desk.reserve(&documents[0]);
    assert!(reserved.is_some());
    // Intake is about to delete the source of this one.
    let relied_on = store.rely_on_original(&documents[1]).unwrap();
    assert!(relied_on.is_some());
    world.pass(91);
    let states = documents.each_ref().map(|id| world.outcome(id));
    assert_eq!(states, ["routed", "routed", "expired"]);
    assert!(store.rely_on_original(&documents[2]).unwrap().is_none());
    assert!(world.incidents().is_empty());

    drop((reserved, relied_on));
    world.pass(1);
    for id in &documents {
        assert_eq!(world.outcome(id), "expired");
    }
}

#[test]
fn an_undo_during_the_purge_of_its_document_changes_nothing() {
    let mut world = World::purging(ON);
    let document = world.take("a");
    let routing = world.route(&document);
    let answers = Arc::new(Mutex::new(Vec::new()));
    let (desk, store) = (world.executor.desk(), world.store.clone());
    let (told, tried) = (answers.clone(), routing.clone());
    // The state tells it already, the file is still there.
    world.before(move |step| {
        if step == Step::DeleteOriginal {
            told.lock().unwrap().push(undo(&store, &desk, &tried));
        }
        Ok(())
    });
    world.pass(91);
    let answers = std::mem::take(&mut *answers.lock().unwrap());
    assert!(matches!(answers[..], [UndoAnswer::OutOfDate]));
    assert_eq!(world.count("undos"), 0);
    assert_eq!(world.outcome(&document), "expired");
    assert!(matches!(world.undo(&routing), UndoAnswer::OutOfDate));
    assert_eq!(world.outcome(&document), "expired");
    let detail = world.store.routing(&routing).unwrap().unwrap();
    assert!(!detail.routing.can_undo);
}

#[test]
fn an_undo_just_before_the_purge_of_its_document_keeps_the_original() {
    let mut world = World::purging(ON);
    let document = world.take("a");
    let routing = world.route(&document);
    let answers = Arc::new(Mutex::new(Vec::new()));
    let (desk, store, told) = (world.executor.desk(), world.store.clone(), answers.clone());
    // The purge has already chosen the document.
    world.before(move |step| {
        if step == Step::ExpireOriginal {
            told.lock().unwrap().push(undo(&store, &desk, &routing));
        }
        Ok(())
    });
    world.pass(91);
    assert!(matches!(answers.lock().unwrap()[..], [UndoAnswer::Ended]));
    assert_eq!(world.outcome(&document), "queued");
    assert!(world.purges().is_empty());
}

#[test]
fn an_expired_document_does_not_return() {
    let mut world = World::purging(ON);
    let document = world.take("a");
    let discard = world.discard(&document);
    world.pass(91);
    let desk = world.executor.desk();
    let answer = desk.return_document(&discard, &PersonActor::local());
    assert_eq!(answer.unwrap(), ReturnAnswer::Expired);
    assert_eq!(world.outcome(&document), "expired");
}

#[test]
fn another_configuration_ends_a_purge() {
    let mut world = World::purging(ON);
    let documents = [world.routed("a"), world.routed("b")];
    let (store, off) = (world.store.clone(), world.configured(""));
    let is_first = Mutex::new(true);
    world.before(move |step| {
        if step == Step::ExpireOriginal && !std::mem::take(&mut *is_first.lock().unwrap()) {
            let person = PersonActor::local().into();
            store
                .activate_revision(&off, Source::Import, None, &person)
                .unwrap();
        }
        Ok(())
    });
    world.pass(91);
    let states = documents.each_ref().map(|id| world.outcome(id));
    assert_eq!(states, ["expired", "routed"]);
    world.pass(1);
    assert_eq!(world.outcome(&documents[1]), "routed");
}

#[test]
fn a_fingerprint_holds_the_same_content_until_its_period_is_over() {
    let settings = format!("{ON}\nstore.retention_days = 7\nstore.fingerprint_days = 30");
    let mut world = World::purging(&settings);
    let (kept, undone) = (world.take("a"), world.take("b"));
    world.route(&kept);
    let routing = world.route(&undone);
    assert!(matches!(world.undo(&routing), UndoAnswer::Ended));
    let discarded = world.discarded("c");
    world.pass(29);
    assert_eq!(world.outcome(&discarded), "expired");
    assert!(world.is_held(&world.take("c")));
    assert_eq!(world.outcome(&kept), "expired");
    let again = world.take("a");
    assert!(world.is_held(&again));
    world.discard(&again);
    world.age(&again, 0);

    // The second one counts again since its discard, and the undone one waits.
    world.pass(29);
    assert!(world.purges().contains(&done("originals", 1)));
    assert_eq!(world.outcome(&undone), "queued");
    for content in ["a", "b"] {
        assert!(world.is_held(&world.take(content)), "{content}");
    }
}

#[test]
fn a_content_is_new_again_once_its_fingerprint_is_purged() {
    let settings = format!("{ON}\nstore.retention_days = 7\nstore.fingerprint_days = 30");
    let mut world = World::purging(&settings);
    let expired = world.routed("a");
    let waiting = world.take("b");
    world.pass(31);
    assert_eq!(world.outcome(&expired), "expired");
    assert_eq!(
        world.purges(),
        [done("originals", 1), done("fingerprints", 1)]
    );
    assert!(!world.is_held(&world.take("a")));
    // One that waits counts by itself, whatever its age.
    let again = world.take("b");
    assert!(world.is_held(&again));
    assert_eq!(world.outcome(&waiting), "queued");
}

#[test]
fn a_fingerprint_stays_as_long_as_the_original() {
    let settings = format!("{ON}\nstore.retention_days = 30\nstore.fingerprint_days = 31");
    let mut world = World::purging(&settings);
    let id = world.routed("a");
    // Something still works on the document.
    let desk = world.executor.desk();
    let reserved = desk.reserve(&id);
    world.pass(40);
    assert_eq!(world.outcome(&id), "routed");
    assert_eq!(world.count("fingerprints"), 1);
    assert!(world.purges().is_empty());
    drop(reserved);
    world.pass(1);
    assert_eq!(world.outcome(&id), "expired");
    assert_eq!(world.count("fingerprints"), 0);
}

#[test]
fn the_history_of_a_document_goes_with_its_last_event() {
    let mut world = World::purging(ON);
    let (first, second) = (world.take("a"), world.take("b"));
    let routing = world.route(&first);
    assert!(matches!(world.undo(&routing), UndoAnswer::Ended));
    world.discard(&first);
    // A copy that stayed asks for a correction there, which would keep the document.
    for incident in world.store.open_incidents().unwrap() {
        let desk = world.executor.desk();
        desk.settle_incident(&incident.id, SettledAs::KeptThere, &PersonActor::local())
            .unwrap();
    }
    world.route(&second);
    let copy = world.take("b");
    let waiting = world.take("c");
    // Each was moved twice, and sent back once.
    for id in [&first, &second, &waiting] {
        world.execute(&format!(
            "INSERT INTO moves VALUES
                 ('1-{id}', '{id}', 'inbox', 'mail', 'a', 'A', 'person', 'local', 'T', 'T',
                     'person', 'local'),
                 ('2-{id}', '{id}', 'inbox', 'mail', 'a', 'A', 'person', 'local', 'T', NULL,
                     NULL, NULL)"
        ));
    }
    let of_document = |world: &World, id: &str| -> i64 {
        let sql = format!("SELECT COUNT(*) FROM journal_events WHERE document_id = '{id}'");
        world.query(&sql)[0]
    };
    let events = of_document(&world, &first) + of_document(&world, &second);
    world.pass(364);
    assert_eq!(world.outcome(&first), "expired");
    assert_eq!(
        of_document(&world, &first) + of_document(&world, &second),
        events
    );
    world.pass(2);
    for id in [&first, &second] {
        assert_eq!(world.outcome(id), "gone");
        assert_eq!(of_document(&world, id), 0);
    }
    for table in ["routings", "steps", "undos", "discards"] {
        assert_eq!(world.count(table), 0, "{table}");
    }
    let moved: Vec<String> = world.query("SELECT document_id FROM moves");
    assert_eq!(moved, [waiting.as_str(), &waiting]);
    // The content of the second one waits again.
    assert_eq!(world.count("fingerprints"), 1);
    assert!(world.store.history(None, 10).unwrap().is_empty());
    world.check_references();
    let purges = world.purges();
    let journal = purges.iter().find(|purge| purge["kind"] == "journal");
    assert!(journal.unwrap()["removed"].as_i64().unwrap() > events);

    // Those that wait keep their events, however old. One has lost the name of the other.
    assert_eq!(
        (world.state(&copy), world.state(&waiting)),
        ("held".into(), "queued".into())
    );
    assert!(of_document(&world, &copy) > 0 && of_document(&world, &waiting) > 0);
    let documents = world.store.documents("inbox").unwrap();
    assert!(matches!(documents[0].hold, Some(Hold::SeenBefore { .. })));
    // The duplicate can still be routed, and the revisions stay.
    world.route(&copy);
    assert_eq!(world.count("config_revisions"), 1);
}

#[test]
fn an_open_incident_keeps_the_history_of_its_document() {
    let mut world = World::purging(ON);
    let id = world.routed("a");
    world.pass(91);
    assert_eq!(world.outcome(&id), "expired");
    world.execute(&format!(
        "INSERT INTO incidents (id, kind, document_id, routing_id, opened_at)
         SELECT 'open', 'copy_not_taken', document_id, id, started_at FROM routings
         WHERE document_id = '{id}'"
    ));
    world.pass(300);
    assert_eq!(world.outcome(&id), "expired");
    let kinds: Vec<String> = world.query(&format!(
        "SELECT kind FROM journal_events WHERE document_id = '{id}' ORDER BY id"
    ));
    assert_eq!(kinds[0], "document.taken");
    let now = world.clock.0.lock().unwrap().clock;
    world.execute(&format!(
        "UPDATE incidents SET closed_at = '{now:.3}', closed_actor_kind = 'person',
             closed_actor_id = 'local' WHERE id = 'open'"
    ));
    world.pass(1);
    assert_eq!(world.outcome(&id), "gone");
    world.check_references();
}

#[test]
fn the_events_that_pointsman_reads_back_survive_the_purge() {
    let mut world = World::purging(ON);
    let full = Pause::LowSpace { free_mb: 1 };
    let news = |world: &World, all: &[(&str, Option<&str>)]| {
        for (input, unavailable) in all {
            world
                .store
                .record_availability(input, *unavailable)
                .unwrap();
        }
        world.store.record_pause(full).unwrap();
    };
    news(
        &world,
        &[("a", Some("gone")), ("a", None), ("b", Some("gone"))],
    );
    world.take("waits");
    world.pass(1);
    let before = world.history();
    assert!(before.last_ok.is_some() && before.beginning.is_some());
    world.files.set_free_space(0);
    world.pass(1);
    let failed = world.history();
    assert_eq!(failed.last_ok, before.last_ok);

    // No snapshot any more, and no other event.
    world.set(&format!("{ON}\nsnapshot.enabled = false"));
    let events = world.count("journal_events");
    world.pass(400);
    assert!(world.count("journal_events") < events);
    let history = world.history();
    assert_eq!(history.last_ok, before.last_ok);
    assert_eq!(history.beginning, before.beginning);
    assert_eq!(history.failure, failed.failure);
    assert_eq!(
        world.events("input.unavailable"),
        [json!({"input_id": "b", "reason": "gone"})]
    );
    assert_eq!(world.events("input.available"), [json!({"input_id": "a"})]);
    // So the same news are not told again.
    news(&world, &[("a", None), ("b", Some("gone"))]);
    assert_eq!(world.events("intake.paused").len(), 1);
    assert_eq!(world.events("input.unavailable").len(), 1);
    assert_eq!(world.events("input.available").len(), 1);
}

#[test]
fn a_restore_keeps_expired_documents_expired() {
    let mut world = World::purging(ON);
    let expired = [world.routed("a"), world.discarded("b")];
    world.pass(91);
    let waiting = world.take("c");
    world.pass(1);
    assert_eq!(
        names(&world.data().join("snapshot/documents")),
        [waiting.as_str()]
    );
    assert_eq!(world.kinds().last().unwrap(), "snapshot.written");

    assert_eq!(world.restore(), Some(1));
    for id in &expired {
        assert_eq!(world.outcome(id), "expired");
    }
    assert!(world.is_held(&waiting));
    assert_eq!(world.store.history(None, 10).unwrap().len(), 2);
    // And the same content is still held.
    assert!(world.is_held(&world.take("a")));
    let (_, _, original) = world.store.original(&expired[0]).unwrap().unwrap();
    assert_eq!(original, Original::Expired);
}

#[test]
fn a_restore_from_before_the_purge_brings_the_originals_back_until_the_next_one() {
    let mut world = World::purging(ON);
    let documents = [world.routed("a"), world.discarded("b")];
    // The snapshot of this night comes before its purge.
    world.pass(91);
    let states = |world: &World| documents.each_ref().map(|id| world.outcome(id));
    assert_eq!(states(&world), ["expired", "expired"]);

    assert_eq!(world.restore(), Some(0));
    world.tick();
    assert_eq!(states(&world), ["routed", "discarded"]);
    for id in &documents {
        let (_, _, original) = world.store.original(id).unwrap().unwrap();
        assert!(matches!(original, Original::Since(_)), "{original:?}");
    }
    world.pass(1);
    assert_eq!(states(&world), ["expired", "expired"]);
    assert!(world.is_held(&world.take("a")));
}

#[test]
fn a_configuration_that_deletes_earlier_waits_for_a_confirmation() {
    let world = World::purging("");
    let id = world.take("a");
    world.discard(&id);
    world.age(&id, 800);
    let person = PersonActor::local().into();
    let activate = |settings: &str| {
        let text = world.configured(settings);
        match world
            .store
            .activate_revision(&text, Source::Cli, None, &person)
        {
            Ok(_) => None,
            Err(ActivationError::Unconfirmed(warning)) => Some(warning),
            Err(error) => panic!("{error:?}"),
        }
    };
    let revisions = || world.count("config_revisions");
    let warning = activate(ON).unwrap();
    assert_eq!((warning.originals, warning.is_on), (1, false));
    assert_eq!(revisions(), 1);
    world.set(ON);
    for shorter in [
        "store.retention_days = 80",
        "store.fingerprint_days = 300",
        "journal.retention_days = 300",
    ] {
        let warning = activate(&format!("{ON}\n{shorter}")).unwrap();
        assert_eq!((warning.originals, warning.is_on), (1, true), "{shorter}");
        assert_eq!(revisions(), 2);
    }
    // Longer, unrelated or off: nothing is asked.
    let longer = format!("{ON}\nstore.retention_days = 100\njournal.retention_days = 400");
    for settings in [longer.as_str(), "store.retention_days = 7", ""] {
        assert_eq!(activate(settings), None, "{settings}");
    }
}
