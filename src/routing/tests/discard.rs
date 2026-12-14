//! Discarding a waiting document, and its return.

use std::collections::BTreeSet;

use super::undo::{ALLOWED, correction, kill, owned, revive};
use super::*;
use crate::store::tests::add_document;
use crate::store::{CopyOutcome, Discard, Document, Duplicate, Hold, IncidentKind, UndoneCopy};

impl World {
    pub(super) fn discard_with(
        &self,
        document: &str,
        choices: &[(&str, CopyChoice)],
    ) -> DiscardAnswer {
        let copies = self.store.copies(document).unwrap();
        let choice = |copy: &Delivered| {
            let (_, choice) = choices
                .iter()
                .find(|(id, _)| copy.destination_id == **id && copy.state != CopyState::Removed)?;
            Some((copy.id.clone(), *choice))
        };
        let choices = copies.iter().filter_map(choice).collect();
        let announced = copies.iter().map(|copy| copy.id.clone()).collect();
        let desk = self.executor.desk();
        // As the page sends it: it names the steps that may have delivered.
        let unconfirmed = match desk.survey_discard(document).unwrap() {
            Ok((_, uncertain)) => uncertain.into_iter().map(|step| step.id).collect(),
            Err(_) => BTreeSet::new(),
        };
        let person = PersonActor::local();
        desk.discard_document(document, &choices, &announced, &unconfirmed, &person)
            .unwrap()
    }

    /// Discards a document to the end, and returns the discard with the outcome of each copy.
    fn discarded(
        &self,
        document: &str,
        choices: &[(&str, CopyChoice)],
    ) -> (String, Vec<(String, CopyOutcome)>) {
        let answer = self.discard_with(document, choices);
        let DiscardAnswer::Discarded(id) = answer else {
            panic!("{answer:?}");
        };
        assert_eq!(self.state(document), "discarded");
        assert_eq!(self.original(document), CONTENT);
        let outcome = |copy: UndoneCopy| (copy.spot.destination_id, copy.outcome);
        let outcomes = self.store.discard_outcomes(&id).unwrap().into_iter();
        (id, outcomes.map(outcome).collect())
    }

    fn give_back(&self, discard: &str) -> ReturnAnswer {
        let desk = self.executor.desk();
        desk.return_document(discard, &PersonActor::local())
            .unwrap()
    }

    /// Returns a document to its queue, and what the queue tells of it.
    fn returned(&self, discard: &str) -> Document {
        assert_eq!(self.give_back(discard), ReturnAnswer::Returned);
        let Discard {
            document_id,
            returned,
            ..
        } = self.store.discard(discard).unwrap().unwrap();
        assert_eq!(returned.unwrap().actor_id, "local");
        self.queued(&document_id)
    }

    fn original(&self, document: &str) -> Vec<u8> {
        fs::read(self.store.documents_folder().join(document)).unwrap()
    }

    fn count(&self, query: &str) -> i64 {
        let database = raw(self.store.data_folder());
        database.query_row(query, [], |row| row.get(0)).unwrap()
    }
}

/// A failed routing would remove the copy where it is allowed.
fn partly_deliver_then_allow(world: &mut World) -> String {
    let document = world.partly_deliver();
    world
        .activate(&world.configuration(ALLOWED, "", ""))
        .unwrap();
    document
}

const REMOVE_ONE: [(&str, CopyChoice); 1] = [("one", CopyChoice::Remove)];

#[test]
fn a_document_without_copies_is_discarded_and_comes_back() {
    let mut world = World::new();
    let document = world.document();
    let person = PersonActor::local();
    world.store.claim(&document, person.actor()).unwrap();
    let before = world.queued(&document);
    let (discard, outcomes) = world.discarded(&document, &[]);
    assert!(outcomes.is_empty());
    assert!(world.store.waiting().unwrap().is_empty());
    assert_eq!(world.count("SELECT COUNT(*) FROM claims"), 0);
    // No destination was even looked at.
    assert!(world.files.calls.lock().unwrap().is_empty());
    let told = json!({"discard_id": discard, "queue_id": "inbox", "held_reason": null,
        "copies": []});
    assert_eq!(world.events("document.discarded"), [told]);
    let chosen = world.choose(&document, "both", Decisions::default()).0;
    assert_eq!(chosen, Outcome::NotStarted(NotStarted::NotQueued));
    assert_eq!(world.state(&document), "discarded");

    assert_eq!(world.returned(&discard), before);
    let told = json!({"discard_id": discard, "queue_id": "inbox", "state": "queued",
        "held_reason": null, "duplicate_of": null});
    assert_eq!(world.events("document.returned"), [told]);
    // Once each.
    assert_eq!(world.give_back(&discard), ReturnAnswer::OutOfDate);
    assert_eq!(world.give_back("unknown"), ReturnAnswer::OutOfDate);
    assert_eq!(world.events("document.returned").len(), 1);

    // It can be routed, and discarded again, as any other.
    let (again, _) = world.discarded(&document, &[]);
    assert_ne!(again, discard);
    world.returned(&again);
    let routed = world.route(&document, "both").routing;
    assert_eq!(routed.state, RoutingState::Done);
    let answer = world.discard_with(&document, &[]);
    assert!(matches!(answer, DiscardAnswer::OutOfDate), "{answer:?}");
}

#[test]
fn a_document_comes_back_with_the_hold_that_it_had() {
    let world = World::new();
    let first = world.document();
    let second = world.document();
    let hold = world.queued(&second).hold;
    assert!(matches!(hold, Some(Hold::Duplicate(_))));
    let (discard, _) = world.discarded(&second, &[]);
    assert_eq!(world.returned(&discard).hold, hold);
    let told = &world.events("document.returned")[0];
    assert_eq!(told["state"], "held");
    assert_eq!(told["held_reason"], "duplicate");
    assert_eq!(told["duplicate_of"], first.as_str());

    // Held after two restores: the time is the one of the restore that held it.
    let held = |id: &str, hour: u32| {
        format!(
            "UPDATE documents SET state = 'held', held_reason = 'restored', duplicate_of = NULL,
                 state_changed_at = '2026-12-12T0{hour}:00:00.000Z' WHERE id = '{id}';
             INSERT INTO journal_events (id, at, kind, actor_kind, actor_id, document_id, data)
                 VALUES ('0197a000-0000-7000-8000-00000000{hour}001', '2026-12-12T0{hour}:00:00.000Z',
                     'document.held', 'system', 'restore', '{id}', '{{\"reason\":\"restored\"}}');
             INSERT INTO journal_events (id, at, kind, actor_kind, actor_id, data)
                 VALUES ('0197a000-0000-7000-8000-00000000{hour}002', '2026-12-12T0{hour}:00:00.000Z',
                     'system.restored', 'system', 'restore',
                     '{{\"snapshot_at\":\"2026-12-1{hour}T02:00:00Z\",\"held\":1}}');"
        )
    };
    let other = world.document();
    raw(world.store.data_folder())
        .execute_batch(&(held(&first, 1) + &held(&other, 2)))
        .unwrap();
    for id in [&first, &other] {
        let hold = world.queued(id).hold;
        assert!(matches!(hold, Some(Hold::Restored { .. })), "{hold:?}");
        for _ in 0..2 {
            let (discard, _) = world.discarded(id, &[]);
            assert_eq!(world.returned(&discard).hold, hold);
        }
    }
}

#[test]
fn a_discard_treats_each_copy_as_the_person_chose() {
    let mut world = World::new();
    let (document, failed) = delivered_to_two(&mut world);
    world.activate(&world.configuration("", "", "")).unwrap();
    let survey = world.executor.desk().survey_discard(&document).unwrap();
    let (copies, uncertain) = survey.unwrap();
    assert_eq!((copies.len(), uncertain.len()), (2, 0));
    let before = world.everything();
    let answer = world.discard_with(&document, &REMOVE_ONE);
    assert!(matches!(answer, DiscardAnswer::Undecided(_)), "{answer:?}");
    assert_eq!(world.everything(), before);

    let choices = [("one", CopyChoice::Remove), ("two", CopyChoice::Leave)];
    let (discard, outcomes) = world.discarded(&document, &choices);
    let expected = owned(&[("one", CopyOutcome::Removed), ("two", CopyOutcome::Left)]);
    assert_eq!(outcomes, expected);
    assert!(world.names("one").is_empty());
    assert_eq!(world.names("two"), [NAME]);
    // Nobody has to route it any more.
    assert_eq!(world.incidents(), [correction("two")]);
    let opened = world.incident_events("incident.opened", IncidentKind::CorrectionNeeded);
    assert_eq!(opened.len(), 1);
    assert_eq!(world.events("copy.left").len(), 1);
    let incident = &world.store.open_incidents().unwrap()[0];
    assert_eq!(incident.routing_id, Some(failed));
    assert!(!incident.document.as_ref().unwrap().is_queued);
    // The copy that stayed is delivered, once the document is back.
    world.returned(&discard);
    assert_eq!(world.incidents(), [correction("two")]);
}

#[test]
fn a_copy_that_cannot_be_removed_keeps_the_document_in_its_queue() {
    let mut world = World::new();
    let document = partly_deliver_then_allow(&mut world);
    fs::rename(world.path("one"), world.path("away")).unwrap();
    let before = world.everything();
    let answer = world.discard_with(&document, &[]);
    let DiscardAnswer::Refused(TakeBackRefusal::Destinations(destinations)) = answer else {
        panic!("{answer:?}");
    };
    assert_eq!(destinations[0].0, at("one"));
    assert_eq!(world.everything(), before);
    fs::rename(world.path("away"), world.path("one")).unwrap();

    world
        .files
        .plan(|op, _| (op == Op::SetAside).then_some(Fault::Errno(13)));
    let answer = world.discard_with(&document, &REMOVE_ONE);
    let DiscardAnswer::RemovalFailed(destination) = answer else {
        panic!("{answer:?}");
    };
    assert_eq!(destination, at("one"));
    assert_eq!(world.state(&document), "queued");
    assert_eq!(world.names("one"), [NAME]);
    assert_eq!(world.incidents(), [(IncidentKind::RouteNotCompleted, None)]);
    assert!(world.events("document.discarded").is_empty());
    world.files.clear();
    let (_, outcomes) = world.discarded(&document, &REMOVE_ONE);
    assert_eq!(outcomes, owned(&[("one", CopyOutcome::Removed)]));
    assert!(world.incidents().is_empty());

    // A configuration with errors only stops a document that has copies.
    let mut world = World::new();
    let with_copy = partly_deliver_then_allow(&mut world);
    let without = add_document(&world.store, NAME, CONTENT);
    raw(world.store.data_folder())
        .execute(
            "UPDATE config_revisions SET toml = 'schema = 1\nwrong = 1'",
            [],
        )
        .unwrap();
    world.restart();
    let answer = world.discard_with(&with_copy, &[]);
    let refusal = TakeBackRefusal::ConfigInvalid;
    assert!(matches!(answer, DiscardAnswer::Refused(why) if why == refusal));
    let (discard, _) = world.discarded(&without, &[]);
    assert_eq!(world.give_back(&discard), ReturnAnswer::Refused(refusal));
    assert_eq!(world.state(&without), "discarded");
}

#[test]
fn nothing_is_discarded_while_a_copy_may_still_arrive_or_go() {
    let mut world = World::new();
    let document = partly_deliver_then_allow(&mut world);
    world
        .files
        .plan(|op, _| (op == Op::SetAside).then_some(Fault::Slow(Duration::from_millis(600))));
    let answer = world.discard_with(&document, &[]);
    assert!(matches!(answer, DiscardAnswer::RemovalFailed(_)));
    let answer = world.discard_with(&document, &[]);
    let why = TakeBackRefusal::Destinations(vec![(at("one"), Obstacle::NoAnswer)]);
    assert!(
        matches!(&answer, DiscardAnswer::Refused(refusal) if *refusal == why),
        "{answer:?}"
    );
    assert_eq!(world.state(&document), "queued");
    wait_until(|| world.executor.desk().health().abandoned == 0);
    world.files.clear();
    // The removal ended on its own: the discard tells of it all the same.
    let (_, outcomes) = world.discarded(&document, &[]);
    assert_eq!(outcomes, owned(&[("one", CopyOutcome::Removed)]));
    assert!(world.names("one").is_empty());
}

#[test]
fn the_same_discard_from_two_pages_runs_once() {
    let mut world = World::new();
    let document = partly_deliver_then_allow(&mut world);
    world
        .files
        .plan(|op, _| (op == Op::SetAside).then_some(Fault::Slow(Duration::from_millis(150))));
    let desk = world.executor.desk();
    let running = {
        let (desk, document) = (desk.clone(), document.clone());
        let copies = world.store.copies(&document).unwrap();
        let announced: BTreeSet<_> = copies.into_iter().map(|copy| copy.id).collect();
        thread::spawn(move || {
            let person = PersonActor::local();
            let none = BTreeSet::new();
            desk.discard_document(&document, &BTreeMap::new(), &announced, &none, &person)
                .unwrap()
        })
    };
    wait_until(|| desk.is_reserved(&document));
    let answer = world.discard_with(&document, &[]);
    assert!(matches!(answer, DiscardAnswer::Busy), "{answer:?}");
    let ended = running.join().unwrap();
    assert!(matches!(ended, DiscardAnswer::Discarded(_)), "{ended:?}");
    world.files.clear();
    let answer = world.discard_with(&document, &[]);
    assert!(matches!(answer, DiscardAnswer::OutOfDate), "{answer:?}");
    assert_eq!(world.events("document.discarded").len(), 1);

    // Nor while an entry is chosen.
    let other = add_file(&world.store, NAME, b"other content");
    world.submit(&other, "only-three", Decisions::default());
    let answer = world.discard_with(&other, &[]);
    assert!(matches!(answer, DiscardAnswer::Busy), "{answer:?}");
    world.executor.tick();
    assert_eq!(world.state(&other), "routed");
}

#[test]
fn a_document_that_was_routed_meanwhile_under_another_id_comes_back_held() {
    let mut world = World::new();
    let first = world.document();
    let (discard, _) = world.discarded(&first, &[]);
    // It names the discarded one, then is routed after a confirmation.
    let second = world.document();
    match world.queued(&second).hold {
        Some(Hold::Duplicate(duplicate)) => {
            assert_eq!(duplicate.earlier_id, first);
            assert_eq!(duplicate.earlier_discard_id, Some(discard.clone()));
        }
        other => panic!("{other:?}"),
    }
    let confirmed = Decisions {
        confirm_hold: true,
        ..Decisions::default()
    };
    world.route_with(&second, "both", confirmed);
    let expected = Hold::Duplicate(Duplicate {
        earlier_id: second.clone(),
        earlier_name: NAME.to_owned(),
        earlier_queue_id: None,
        earlier_discard_id: None,
    });
    assert_eq!(world.returned(&discard).hold, Some(expected.clone()));
    let told = &world.events("document.returned")[0];
    assert_eq!(told["held_reason"], "duplicate");
    assert_eq!(told["duplicate_of"], second.as_str());

    // The one routed is named before the discarded one, which came later.
    world.discarded(&first, &[]);
    let third = world.document();
    assert_eq!(world.queued(&third).hold, Some(expected));

    // One that was routed before the discard is no news.
    let other = add_file(&world.store, NAME, b"other content");
    world.route(&other, "only-three");
    let copy = add_file(&world.store, NAME, b"other content");
    raw(world.store.data_folder())
        .execute(
            "UPDATE documents SET state = 'queued', held_reason = NULL WHERE id = ?1",
            [&copy],
        )
        .unwrap();
    let DiscardAnswer::Discarded(discard) = world.discard_with(&copy, &[]) else {
        panic!("not discarded");
    };
    assert_eq!(world.returned(&discard).hold, None);
}

#[test]
fn a_document_returns_to_the_queue_of_its_input_when_its_own_is_gone() {
    let world = World::new();
    let document = world.document();
    let (discard, _) = world.discarded(&document, &[]);
    let input = format!(
        "[[input]]\nid = \"scans\"\npath = \"{}\"\nqueue = \"other\"\n",
        world.path("staging").to_str().unwrap()
    );
    let other = "schema = 1\n[[queue]]\nid = \"other\"\nlabel = \"Other\"\n";
    world.activate(other).unwrap();
    let before = world.everything();
    let refusal = ReturnAnswer::Refused(TakeBackRefusal::NoQueue);
    assert_eq!(world.give_back(&discard), refusal);
    assert_eq!(world.everything(), before);
    world.activate(&format!("{other}{input}")).unwrap();
    assert_eq!(world.returned(&discard).queue_id, "other");
    assert_eq!(world.events("document.returned")[0]["queue_id"], "other");
}

#[test]
fn an_undone_routing_is_discarded_with_the_copies_that_stayed() {
    let mut world = World::new();
    let (document, routing) = world.routed("both");
    let leave = [("one", CopyChoice::Leave), ("two", CopyChoice::Leave)];
    world.undone(&routing, &leave);
    assert_eq!(world.incidents().len(), 2);
    // Removed now: nothing is left to correct there. The other one has its incident already.
    let (discard, _) = world.discarded(
        &document,
        &[("one", CopyChoice::Remove), ("two", CopyChoice::Leave)],
    );
    assert_eq!(world.incidents(), [correction("two")]);
    let opened = world.events("incident.opened").len();
    assert_eq!(opened, 2);
    world.returned(&discard);
    assert!(world.names("one").is_empty());
}

#[test]
fn a_discard_tells_of_the_copies_that_a_failed_attempt_removed() {
    let mut world = World::new();
    let (document, _) = delivered_to_two(&mut world);
    world
        .files
        .plan(|op, path| (op == Op::SetAside && is_in(path, "two")).then_some(Fault::Errno(13)));
    let answer = world.discard_with(&document, &[]);
    assert!(matches!(&answer, DiscardAnswer::RemovalFailed(spot) if *spot == at("two")));
    assert!(world.names("one").is_empty());
    world.files.clear();
    let removed = owned(&[("one", CopyOutcome::Removed), ("two", CopyOutcome::Removed)]);
    let (discard, outcomes) = world.discarded(&document, &[]);
    assert_eq!(outcomes, removed);
    // Back and discarded again, it has no copy to tell of.
    world.returned(&discard);
    assert!(world.discarded(&document, &[]).1.is_empty());
}

#[test]
fn a_copy_that_a_person_removed_downstream_is_not_told_as_removed() {
    let mut world = World::new();
    let (document, routing) = world.routed("both");
    let leave = [("one", CopyChoice::Leave), ("two", CopyChoice::Leave)];
    world.undone(&routing, &leave);
    let incident = &world.store.open_incidents().unwrap()[0];
    let person = PersonActor::local();
    let desk = world.executor.desk();
    let there = crate::store::SettledAs::RemovedThere;
    desk.settle_incident(&incident.id, there, &person).unwrap();
    let (_, outcomes) = world.discarded(&document, &leave);
    assert_eq!(outcomes, owned(&[("two", CopyOutcome::Left)]));
}

#[test]
fn a_copy_at_a_destination_that_is_gone_blocks_no_later_revision() {
    let mut world = World::new();
    let document = world.document();
    fs::write(world.path("one").join(NAME), CONTENT).unwrap();
    // What was there before Pointsman stays `present`.
    world.files.plan(fail_publish("two", libc_eio()));
    world.route(&document, "both");
    world.files.clear();
    let before = ("one".to_owned(), CopyState::Present, true);
    assert_eq!(world.copies(&document), [before]);
    let (discard, _) = world.discarded(&document, &[]);

    let queue = "schema = 1\n[[queue]]\nid = \"inbox\"\nlabel = \"Inbox\"\n";
    let two = format!(
        "[[destination]]\nid = \"two\"\npath = \"{}\"\n",
        world.path("two").to_str().unwrap()
    );
    world.activate(&format!("{queue}{two}")).unwrap();
    world.returned(&discard);
    world.activate(queue).unwrap();
    // What the active revision has is still protected.
    assert!(world.activate("schema = 1\n").is_err());
}

#[test]
fn a_copy_that_may_have_arrived_is_shown_before_a_discard() {
    let mut world = World::new();
    let document = world.partly_deliver();
    let changed = raw(world.store.data_folder()).execute(
        "UPDATE steps SET state = 'uncertain' WHERE destination_id = 'two'",
        [],
    );
    assert_eq!(changed.unwrap(), 1);
    let before = world.everything();
    let survey = world.executor.desk().survey_discard(&document).unwrap();
    let (copies, uncertain) = survey.unwrap();
    let uncertain: Vec<_> = uncertain.iter().map(Step::spot).collect();
    assert_eq!((copies.len(), uncertain), (1, vec![at("two")]));
    assert_eq!(world.everything(), before);
}

/// What must hold once Pointsman is back after a stop: the original is there, the document
/// waits or is discarded, and the discard can be ended.
fn recovers(world: &mut World, document: &str, at: &str) {
    revive(world.store.data_folder());
    world.files.clear();
    world.restart();
    assert_eq!(world.original(document), CONTENT, "{at}");
    let is_discarded = world.state(document) == "discarded";
    let discards = world.count("SELECT COUNT(*) FROM discards");
    assert_eq!(discards, i64::from(is_discarded), "{at}");
    assert_eq!(
        world.events("document.discarded").len(),
        usize::from(is_discarded)
    );
    for copy in world.store.copies(document).unwrap() {
        let is_there = copy.state != CopyState::Removed;
        let names = world.names(&copy.destination_id);
        assert_eq!(names.len(), usize::from(is_there), "{at}");
    }
    let is_undone = |(kind, _): &(IncidentKind, _)| *kind == IncidentKind::UndoIncomplete;
    assert!(!world.incidents().iter().any(is_undone), "{at}");
    if !is_discarded {
        world.queued(document);
        world.discarded(document, &[]);
    }
    assert!(world.names("one").is_empty() && world.names("two").is_empty());
    assert!(world.store.leftover_parts().unwrap().is_empty());
}

/// A document that waits, with a copy in `one` and one in `two`, which may be removed.
/// Returns it with the routing that made them.
fn delivered_to_two(world: &mut World) -> (String, String) {
    let document = world.document();
    world.files.plan(fail_publish("three", libc_eio()));
    let failed = world.route(&document, "all").routing;
    world.files.clear();
    world
        .activate(&world.configuration(ALLOWED, ALLOWED, ""))
        .unwrap();
    assert_eq!(world.copies(&document).len(), 2);
    (document, failed.id)
}

#[test]
fn a_stop_at_any_file_operation_of_a_discard_loses_nothing() {
    let mut stops = 0;
    for happens in [false, true] {
        for operation in 0.. {
            let mut world = World::new();
            let (document, _) = delivered_to_two(&mut world);
            let folder = world.store.data_folder().to_owned();
            let (mut count, mut is_dead) = (0, false);
            let reached = Arc::new(Mutex::new(false));
            let noted = reached.clone();
            world.files.plan(move |op, _| {
                // It only reads, and knows no such fault.
                if op == Op::ReadBack {
                    return None;
                }
                count += 1;
                if is_dead {
                    return Some(Fault::Errno(5));
                }
                if count <= operation {
                    return None;
                }
                is_dead = true;
                *noted.lock().unwrap() = true;
                kill(&folder);
                Some(if happens {
                    Fault::ThenErrno(5)
                } else {
                    Fault::Errno(5)
                })
            });
            discard_all(&world, &document);
            if !*reached.lock().unwrap() {
                break;
            }
            stops += 1;
            let at = format!("operation {operation}, done: {happens}");
            recovers(&mut world, &document, &at);
        }
    }
    assert!(stops > 20, "{stops}");
}

/// A discard that may end with an error. Returns whether it did.
fn discard_all(world: &World, document: &str) -> bool {
    let copies = world.store.copies(document).unwrap();
    let announced = copies.into_iter().map(|copy| copy.id).collect();
    let desk = world.executor.desk();
    let person = PersonActor::local();
    let none = BTreeSet::new();
    desk.discard_document(document, &BTreeMap::new(), &announced, &none, &person)
        .is_err()
}

#[test]
fn a_stop_at_any_write_of_a_discard_loses_nothing() {
    for (change, when) in [
        ("UPDATE ON steps", "NEW.state = 'removing'"),
        ("UPDATE ON copies", "NEW.state = 'removed'"),
        (
            "UPDATE ON copies",
            "NEW.state = 'removed' AND NEW.destination_id = 'two'",
        ),
        ("INSERT ON journal_events", "NEW.kind = 'copy.removed'"),
        ("INSERT ON discards", "1"),
        ("UPDATE ON documents", "NEW.state = 'discarded'"),
        (
            "INSERT ON journal_events",
            "NEW.kind = 'document.discarded'",
        ),
    ] {
        let mut world = World::new();
        let (document, _) = delivered_to_two(&mut world);
        raw(world.store.data_folder())
            .execute_batch(&format!(
                "CREATE TRIGGER crash BEFORE {change} WHEN {when}
                 BEGIN SELECT RAISE(ABORT, 'crash'); END;"
            ))
            .unwrap();
        assert!(discard_all(&world, &document), "{change} {when}");
        assert_ne!(world.state(&document), "discarded");
        recovers(&mut world, &document, &format!("{change} {when}"));
    }
}

#[test]
fn a_stop_at_any_write_of_a_return_changes_nothing() {
    for (change, when) in [
        ("UPDATE ON discards", "1"),
        ("UPDATE ON documents", "NEW.state = 'queued'"),
        ("INSERT ON journal_events", "NEW.kind = 'document.returned'"),
    ] {
        let mut world = World::new();
        let document = world.document();
        let (discard, _) = world.discarded(&document, &[]);
        let before = world.everything();
        raw(world.store.data_folder())
            .execute_batch(&format!(
                "CREATE TRIGGER crash BEFORE {change} WHEN {when}
                 BEGIN SELECT RAISE(ABORT, 'crash'); END;"
            ))
            .unwrap();
        let desk = world.executor.desk();
        assert!(
            desk.return_document(&discard, &PersonActor::local())
                .is_err()
        );
        revive(world.store.data_folder());
        world.restart();
        assert_eq!(world.everything(), before);
        world.returned(&discard);
    }
}
