//! What lasts too long: the copies that nobody takes and the routing that does not end;
//! and the incident of a document that was not routed.

use std::sync::atomic::AtomicUsize;

use jiff::SignedDuration;

use super::undo::{correction, kill, revive};
use super::*;
use crate::store::{SettledAs, Settling};

/// A destination that expects each copy to be taken within an hour.
const HOUR: &str = "consumer = \"takes\"\nexpect_taken_within = 60\nmarker = \".watched\"
marker_in_parent = true";

/// The same, with the marker in the destination itself.
const HOUR_MARKED_INSIDE: &str =
    "consumer = \"takes\"\nexpect_taken_within = 60\nmarker = \".mounted\"";

const NOT_ROUTED: (IncidentKind, Option<String>) = (IncidentKind::RouteNotCompleted, None);

fn not_taken(destination: &str) -> (IncidentKind, Option<String>) {
    (IncidentKind::CopyNotTaken, Some(destination.to_owned()))
}

/// Makes every copy that many minutes old.
fn age(world: &World, minutes: i64) {
    let at = Timestamp::now() - SignedDuration::from_mins(minutes);
    raw(world.store.data_folder())
        .execute("UPDATE copies SET published_at = ?1", [format!("{at:.3}")])
        .unwrap();
}

/// With a document whose copies are due in `one` and `two`.
fn delivered(one: &str, two: &str) -> (World, String, String) {
    let mut world = World::with(one, two, "");
    let (document, routing) = world.routed("both");
    age(&world, 61);
    world.files.clear();
    (world, document, routing)
}

fn look(world: &World) {
    world.executor.watch().tick();
}

fn settle(world: &World, answer: SettledAs) -> Settling {
    let id = world.store.open_incidents().unwrap()[0].id.clone();
    let desk = world.executor.desk();
    let answer = desk.settle_incident(&id, answer, &PersonActor::local());
    match answer.unwrap() {
        SettlingAnswer::Ended(settling) => settling,
        SettlingAnswer::Busy => panic!("busy"),
    }
}

/// The actor of each event of this kind.
fn actors(world: &World, kind: &str) -> Vec<String> {
    raw(world.store.data_folder())
        .prepare("SELECT actor_kind || ':' || actor_id FROM journal_events WHERE kind = ?1")
        .unwrap()
        .query_map([kind], |row| row.get(0))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap()
}

#[test]
fn a_document_that_is_not_routed_has_one_incident_until_it_is() {
    let mut world = World::new();
    let document = world.document();
    fs::rename(world.path("two"), world.path("away")).unwrap();
    for _ in 0..2 {
        let refused = world.route(&document, "both").routing;
        assert_eq!(refused.state, RoutingState::Refused);
        assert_eq!(world.incidents(), [NOT_ROUTED]);
    }
    fs::rename(world.path("away"), world.path("two")).unwrap();
    world.files.plan(fail_publish("two", libc_eio()));
    let failed = world.route(&document, "both").routing;
    assert_eq!(world.incidents(), [NOT_ROUTED]);
    let last = world.store.last_uncompleted_routing(&document).unwrap();
    assert_eq!(last.unwrap().id, failed.id);
    assert_eq!(world.events("incident.opened").len(), 1);

    world.files.clear();
    world.route(&document, "both");
    assert!(world.incidents().is_empty());
    let resolved = &world.events("incident.resolved")[0];
    assert_eq!(resolved["kind"], "route_not_completed");
    assert_eq!(resolved["answer"], Value::Null);

    // Back in its queue, the document may fail again.
    let routing = world.store.last_routing(&document).unwrap().unwrap();
    let leave = [("one", CopyChoice::Leave), ("two", CopyChoice::Leave)];
    world.undone(&routing.id, &leave);
    world.files.plan(fail_publish("three", libc_eio()));
    let answer = [("one", CopyChoice::Leave), ("two", CopyChoice::Leave)];
    let copies = world.store.copies(&document).unwrap();
    let answer = answer.map(|(id, choice)| {
        let copy = copies.iter().find(|copy| copy.destination_id == id);
        (copy.unwrap().id.as_str(), choice)
    });
    world.route_with(&document, "only-three", decisions(&answer));
    assert!(world.incidents().contains(&NOT_ROUTED));
}

#[test]
fn a_stop_during_a_routing_opens_the_incident_and_a_discard_closes_it() {
    let mut world = World::new();
    let document = crash_after_publish(&mut world);
    assert!(world.incidents().is_empty());
    world.restart();
    assert_eq!(world.incidents(), [NOT_ROUTED]);
    assert_eq!(actors(&world, "incident.opened"), ["system:startup"]);
    world.restart();
    assert_eq!(world.events("incident.opened").len(), 1);
    let last = world.store.last_uncompleted_routing(&document).unwrap();
    assert_eq!(last.unwrap().state, RoutingState::Incomplete);

    let copies = world.store.copies(&document).unwrap();
    let choices = BTreeMap::from([(copies[0].id.clone(), CopyChoice::Leave)]);
    let desk = world.executor.desk();
    let person = PersonActor::local();
    let none = Default::default();
    let answer = desk.discard_document(&document, &choices, &none, &none, &person);
    assert!(matches!(answer.unwrap(), DiscardAnswer::Discarded(_)));
    assert_eq!(world.incidents(), [correction("one")]);
}

/// Ages the running routing past its alarm time at its first copy, looks twice, then does
/// the rest.
fn overdue(world: &World, then: impl Fn() + Send + 'static) {
    let mut watch = world.executor.watch();
    let shared = world.executor.shared.clone();
    let mut is_done = false;
    world.files.plan(move |op, _| {
        if op == Op::Create && !is_done {
            is_done = true;
            watch.tick();
            let mut state = shared.state();
            let running = state.running.as_mut().unwrap();
            running.since -= running.alarm * 2;
            drop(state);
            watch.tick();
            watch.tick();
            then();
        }
        None
    });
}

#[test]
fn a_routing_past_its_alarm_time_has_one_incident_until_it_ends() {
    let mut world = World::new();
    let document = world.document();
    overdue(&world, || {});
    let routing = world.route(&document, "both").routing;
    assert_eq!(routing.state, RoutingState::Done);
    let opened = world.events("incident.opened");
    assert_eq!(opened.len(), 1);
    assert_eq!(opened[0]["kind"], "routing_overdue");
    assert_eq!(actors(&world, "incident.opened"), ["system:watch"]);
    assert_eq!(world.events("incident.resolved").len(), 1);
    assert!(world.incidents().is_empty());

    // Cut short by a stop: the next start ends the routing.
    let mut world = World::new();
    let document = world.document();
    let folder = world.store.data_folder().to_owned();
    overdue(&world, move || kill(&folder));
    let outcome = world.choose(&document, "both", Decisions::default()).0;
    assert_eq!(outcome, Outcome::Broken);
    assert_eq!(world.incidents(), [(IncidentKind::RoutingOverdue, None)]);
    revive(world.store.data_folder());
    world.files.clear();
    world.restart();
    assert_eq!(world.incidents(), [NOT_ROUTED]);
    assert_eq!(actors(&world, "incident.resolved"), ["system:startup"]);
}

#[test]
fn a_copy_that_nobody_takes_has_one_incident_until_it_is_gone() {
    let mut world = World::with(HOUR, "", "");
    let (document, _) = world.routed("both");
    age(&world, 59);
    look(&world);
    assert!(world.incidents().is_empty());

    age(&world, 61);
    let reads = Arc::new(AtomicUsize::new(0));
    let count = reads.clone();
    world.files.plan(move |op, _| {
        count.fetch_add(usize::from(op == Op::ReadBack), Ordering::Relaxed);
        None
    });
    for _ in 0..3 {
        look(&world);
        assert_eq!(world.incidents(), [not_taken("one")]);
    }
    // The content was compared once, and nothing was touched.
    assert_eq!(reads.load(Ordering::Relaxed), 1);
    for op in [Op::SetAside, Op::Remove, Op::Publish, Op::Create] {
        let touched = world.files.calls(op);
        let at_one = touched.iter().filter(|path| is_in(path, "one"));
        // The routing itself wrote one copy there.
        assert!(at_one.count() <= 1, "{op:?}");
    }
    assert_eq!(world.names("one"), [NAME]);
    assert_eq!(world.names("two"), [NAME]);
    assert_eq!(world.copies(&document), [present("one"), present("two")]);
    let opened = world.events("incident.opened");
    assert_eq!(opened.len(), 1);
    assert_eq!(opened[0]["destination_id"], "one");

    fs::remove_file(world.path("one").join(NAME)).unwrap();
    // A stop at the write changes nothing, and the next look does it all.
    let before = world.everything();
    kill(world.store.data_folder());
    look(&world);
    revive(world.store.data_folder());
    assert_eq!(world.everything(), before);
    look(&world);
    assert!(world.incidents().is_empty());
    assert_eq!(world.copies(&document)[0].1, CopyState::Gone);
    assert_eq!(world.events("incident.resolved")[0]["answer"], Value::Null);
    assert_eq!(actors(&world, "copy.gone"), ["system:watch"]);
    assert_eq!(actors(&world, "incident.resolved"), ["system:watch"]);
}

#[test]
fn a_copy_that_another_file_replaced_is_changed() {
    // Of the same size, seen before the incident opens.
    let (world, document, _) = delivered(HOUR, "");
    let path = world.path("one").join(NAME);
    let other = vec![b'x'; CONTENT.len()];
    fs::write(&path, &other).unwrap();
    look(&world);
    assert!(world.incidents().is_empty());
    assert_eq!(world.copies(&document)[0].1, CopyState::Changed);
    assert_eq!(fs::read(&path).unwrap(), other);

    // Of another size, or no file any more, while it is open.
    for is_folder in [false, true] {
        let (world, document, _) = delivered(HOUR, "");
        look(&world);
        assert_eq!(world.incidents(), [not_taken("one")]);
        let path = world.path("one").join(NAME);
        fs::remove_file(&path).unwrap();
        if is_folder {
            fs::create_dir(&path).unwrap();
        } else {
            fs::write(&path, b"short").unwrap();
        }
        look(&world);
        assert!(world.incidents().is_empty());
        assert_eq!(world.copies(&document)[0].1, CopyState::Changed);
    }
}

#[test]
fn a_destination_without_delay_is_not_looked_at() {
    let keeps = "consumer = \"keeps\"\nexpect_taken_within = 1";
    let (world, _, _) = delivered("consumer = \"takes\"", keeps);
    age(&world, 60 * 24 * 365);
    look(&world);
    assert!(world.files.calls.lock().unwrap().is_empty());
    assert!(world.incidents().is_empty());
}

#[test]
fn a_destination_that_does_not_tell_changes_nothing() {
    for is_open in [false, true] {
        for is_taken in [false, true] {
            let mut world = World::with(HOUR_MARKED_INSIDE, "", "");
            let marker = world.path("one").join(".mounted");
            fs::write(&marker, b"").unwrap();
            world.routed("both");
            age(&world, 61);
            if is_open {
                look(&world);
                assert_eq!(world.incidents(), [not_taken("one")]);
            }
            if is_taken {
                fs::remove_file(world.path("one").join(NAME)).unwrap();
            }
            let before = world.everything();

            fs::rename(&marker, world.path("marker")).unwrap();
            let unmarked = world.everything();
            look(&world);
            assert_eq!(world.everything(), unmarked);
            fs::rename(world.path("marker"), &marker).unwrap();

            fs::rename(world.path("one"), world.path("away")).unwrap();
            look(&world);
            fs::rename(world.path("away"), world.path("one")).unwrap();
            assert_eq!(world.everything(), before);

            world
                .files
                .plan(|op, _| (op == Op::Size).then_some(Fault::Errno(5)));
            look(&world);
            assert_eq!(world.everything(), before);

            world.files.plan(|op, _| {
                let slow = Fault::Slow(TIMING.short * 2);
                (op == Op::Size).then_some(slow)
            });
            look(&world);
            assert_eq!(world.everything(), before);

            // It answers again: what the look waited for happens.
            world.files.clear();
            while world.executor.desk().health().abandoned > 0 {
                thread::sleep(Duration::from_millis(5));
            }
            look(&world);
            let expected = if is_taken {
                vec![]
            } else {
                vec![not_taken("one")]
            };
            assert_eq!(world.incidents(), expected);
        }
    }
}

#[test]
fn an_empty_folder_in_place_of_the_share_takes_no_copy_away() {
    for is_open in [false, true] {
        let mut world = World::with(HOUR_MARKED_INSIDE, "", "");
        fs::write(world.path("one").join(".mounted"), b"").unwrap();
        let (document, routing) = world.routed("both");
        age(&world, 61);
        if is_open {
            look(&world);
        }
        fs::rename(world.path("one"), world.path("away")).unwrap();
        fs::create_dir(world.path("one")).unwrap();
        let before = world.everything();
        look(&world);
        assert_eq!(world.everything(), before);

        // Back, the copy is still known: an undo removes it.
        fs::remove_dir(world.path("one")).unwrap();
        fs::rename(world.path("away"), world.path("one")).unwrap();
        look(&world);
        assert_eq!(world.incidents(), [not_taken("one")]);
        assert_eq!(world.copies(&document)[0], present("one"));
        let choices = [("one", CopyChoice::Remove), ("two", CopyChoice::Remove)];
        world.undone(&routing, &choices);
        assert_eq!(world.names("one"), [".mounted"]);
        assert!(world.incidents().is_empty());
    }
}

#[test]
fn without_a_marker_a_delay_is_refused_and_nothing_is_late() {
    let (world, _, _) = delivered(HOUR, "");
    let text = world.configuration(&HOUR.replace("marker = \".watched\"", ""), "", "");
    let Err(ActivationError::Refused(findings)) = world.activate(&text) else {
        panic!("accepted");
    };
    assert_eq!(findings[0].code, Code::ExpectTakenWithinNeedsMarker);

    // The look is safe also with a configuration that nobody checked.
    let active = world.store.active().unwrap().unwrap();
    let mut config = active.config.clone().unwrap();
    assert_eq!(world.store.late_copies(&config).unwrap().len(), 1);
    config.destinations[0].marker = None;
    assert!(world.store.late_copies(&config).unwrap().is_empty());
}

#[test]
fn a_copy_that_was_left_counts_again_once_a_routing_needs_it() {
    let (mut world, document, routing) = delivered(HOUR, "");
    let leave = [("one", CopyChoice::Leave), ("two", CopyChoice::Leave)];
    world.undone(&routing, &leave);
    look(&world);
    assert_eq!(world.incidents(), [correction("one"), correction("two")]);
    assert_eq!(world.copies(&document)[0].1, CopyState::Left);

    let again = world.route(&document, "both").routing;
    assert_eq!(again.state, RoutingState::Done);
    assert_eq!(world.copies(&document), [present("one"), present("two")]);
    assert!(world.incidents().is_empty());
    look(&world);
    assert_eq!(world.incidents(), [not_taken("one")]);

    // Left once more, it needs a correction, and no other entry asks about it.
    world.undone(&again.id, &leave);
    assert_eq!(world.incidents(), [correction("one"), correction("two")]);
    assert_eq!(world.copies(&document)[0].1, CopyState::Left);
    assert_eq!(world.events("copy.left").len(), 4);
    let other = world.route(&document, "only-three").routing;
    assert_eq!(other.state, RoutingState::Done);
    look(&world);
    assert_eq!(world.incidents(), [correction("one"), correction("two")]);
}

#[test]
fn a_file_that_was_there_before_and_was_left_stays_decided() {
    let mut world = World::with(HOUR, "", "");
    fs::write(world.path("one").join(NAME), CONTENT).unwrap();
    let document = world.partly_deliver();
    let copy = world.store.copies(&document).unwrap()[0].id.clone();
    let leave = decisions(&[(&copy, CopyChoice::Leave)]);
    let first = world.route_with(&document, "only-three", leave).routing;
    world.undone(&first.id, &[("three", CopyChoice::Remove)]);
    let both = world.route(&document, "both").routing;
    world.undone(&both.id, &[("two", CopyChoice::Remove)]);
    // Nobody is asked about it a second time.
    let again = world.route(&document, "only-three").routing;
    assert_eq!(again.state, RoutingState::Done);
}

#[test]
fn a_copy_that_stays_there_is_not_reported_again() {
    let (mut world, document, routing) = delivered(HOUR, "");
    look(&world);
    // What Pointsman checks by itself, nobody can tell it.
    assert_eq!(settle(&world, SettledAs::RemovedThere), Settling::NotFound);
    assert_eq!(world.incidents(), [not_taken("one")]);
    assert_eq!(settle(&world, SettledAs::KeptThere), Settling::Done);
    let resolved = &world.events("incident.resolved")[0];
    assert_eq!(resolved["answer"], "kept_there");
    world.files.clear();
    look(&world);
    assert!(world.incidents().is_empty());
    assert!(world.files.calls(Op::Size).is_empty());
    assert_eq!(world.copies(&document)[0], present("one"));

    // It still counts as delivered, and an undo still asks for its correction.
    let choices = [("one", CopyChoice::Leave), ("two", CopyChoice::Remove)];
    world.undone(&routing, &choices);
    assert_eq!(world.incidents(), [correction("one")]);
    world.route(&document, "both");
    assert_eq!(world.names("one"), [NAME]);
}

#[test]
fn an_incident_of_a_late_copy_hides_no_question_about_it() {
    let mut world = World::with(HOUR, "", "");
    let document = world.partly_deliver();
    age(&world, 61);
    look(&world);
    assert_eq!(world.incidents(), [NOT_ROUTED, not_taken("one")]);
    // The one of the document has no copy to speak of.
    assert_eq!(settle(&world, SettledAs::KeptThere), Settling::NotFound);
    let (outcome, _) = world.choose(&document, "only-three", Decisions::default());
    let undecided = Outcome::NotStarted(NotStarted::CopyUndecided);
    assert_eq!(outcome, undecided);

    // Left for good, it needs a correction instead.
    let copy = world.store.copies(&document).unwrap()[0].id.clone();
    let leave = decisions(&[(&copy, CopyChoice::Leave)]);
    world.route_with(&document, "only-three", leave);
    assert_eq!(world.incidents(), [correction("one")]);
    look(&world);
    assert_eq!(world.incidents(), [correction("one")]);
}

#[test]
fn a_routing_that_counts_on_a_late_copy_leaves_its_incident() {
    let mut world = World::with(HOUR, "", "");
    let document = world.partly_deliver();
    age(&world, 61);
    look(&world);
    let routed = world.route(&document, "both").routing;
    assert_eq!(routed.state, RoutingState::Done);
    assert_eq!(world.incidents(), [not_taken("one")]);
}

#[test]
fn a_delay_that_is_withdrawn_closes_the_incident() {
    type Change = fn(&World) -> String;
    let changes: [Change; 5] = [
        |world| world.configuration("consumer = \"takes\"", "", ""),
        |world| world.configuration("consumer = \"keeps\"\nexpect_taken_within = 60", "", ""),
        |world| world.configuration(&HOUR.replace("60", "90"), "", ""),
        |world| {
            let text = world.configuration(HOUR, "", "");
            text.replace("/one\"", "/staging\"")
        },
        |world| {
            let text = world.configuration(HOUR, "", "");
            let one = text.find("[[destination]]").unwrap();
            let two = one + text[one + 1..].find("[[destination]]").unwrap() + 1;
            let without = format!("{}{}", &text[..one], &text[two..]);
            without.replace("{ copy = \"one\" }, ", "")
        },
    ];
    for (index, change) in changes.into_iter().enumerate() {
        let (world, document, _) = delivered(HOUR, "");
        look(&world);
        assert_eq!(world.incidents(), [not_taken("one")], "{index}");
        // Another change leaves it open.
        world
            .activate(&world.configuration(HOUR, "allow_delete = true", ""))
            .unwrap();
        assert_eq!(world.incidents(), [not_taken("one")], "{index}");

        world.activate(&change(&world)).unwrap();
        assert!(world.incidents().is_empty(), "{index}");
        look(&world);
        assert!(world.incidents().is_empty(), "{index}");
        assert_eq!(world.copies(&document)[0], present("one"), "{index}");
        // Set again, the delay counts again.
        world.activate(&world.configuration(HOUR, "", "")).unwrap();
        look(&world);
        assert_eq!(world.incidents(), [not_taken("one")], "{index}");
    }
}

#[test]
fn a_destination_that_hangs_holds_nothing_else_up() {
    let (mut world, _, _) = delivered(HOUR, HOUR);
    let second = add_file(&world.store, NAME, b"another document");
    world.route(&second, "both");
    age(&world, 61);
    let is_free = Arc::new(AtomicBool::new(false));
    let free = is_free.clone();
    // The fake holds its plan only while it decides: the wait is in the operation.
    world.files.plan(move |op, path| {
        let hangs = op == Op::Size && is_in(path, "one") && !free.load(Ordering::SeqCst);
        hangs.then_some(Fault::Slow(Duration::from_secs(2)))
    });
    let mut watch = world.executor.watch();
    for _ in 0..4 {
        watch.tick();
    }
    let at_one = |world: &World| {
        let looked = world.files.calls(Op::Size).into_iter();
        looked.filter(|path| is_in(path, "one")).count()
    };
    assert_eq!(at_one(&world), 1);
    assert_eq!(world.executor.desk().health().abandoned, 1);
    assert_eq!(world.incidents(), [not_taken("two"), not_taken("two")]);
    let other = add_file(&world.store, NAME, b"a third document");
    let routed = world.route(&other, "only-three").routing;
    assert_eq!(routed.state, RoutingState::Done);

    is_free.store(true, Ordering::SeqCst);
    while world.executor.desk().health().abandoned > 0 {
        thread::sleep(Duration::from_millis(20));
    }
    watch.tick();
    assert_eq!(at_one(&world), 3);
    assert_eq!(world.incidents().len(), 4);
}

/// Does something while the watch looks at the copy in `one`.
fn during_a_look(world: &mut World, act: impl FnOnce(&mut World)) {
    world.files.plan(|op, _| {
        let slow = Fault::Slow(TIMING.short * 3 / 4);
        (op == Op::Size).then_some(slow)
    });
    let mut watch = world.executor.watch();
    let look = thread::spawn(move || {
        watch.tick();
        assert!(!watch.is_failing());
    });
    while world.files.calls(Op::Size).is_empty() {
        thread::sleep(Duration::from_millis(1));
    }
    act(world);
    look.join().unwrap();
    world.files.clear();
}

#[test]
fn what_a_person_does_during_a_look_holds() {
    let allowed = &format!("{HOUR}\nallow_delete = true");
    for choice in [CopyChoice::Leave, CopyChoice::Remove] {
        let (mut world, document, routing) = delivered(HOUR, "");
        let choices = [("one", choice), ("two", CopyChoice::Remove)];
        during_a_look(&mut world, |world| {
            world.undone(&routing, &choices);
        });
        let (state, expected) = match choice {
            CopyChoice::Leave => (CopyState::Left, vec![correction("one")]),
            CopyChoice::Remove => (CopyState::Removed, vec![]),
        };
        assert_eq!(world.copies(&document)[0].1, state);
        assert_eq!(world.incidents(), expected);
    }

    // A choice that waits for its turn, then removes the copy.
    let mut world = World::with(HOUR, "", "");
    let document = world.partly_deliver();
    world
        .activate(&world.configuration(allowed, "", ""))
        .unwrap();
    age(&world, 61);
    let copy = world.store.copies(&document).unwrap()[0].id.clone();
    let remove = decisions(&[(&copy, CopyChoice::Remove)]);
    let mut ticket = None;
    during_a_look(&mut world, |world| {
        ticket = Some(world.submit(&document, "only-three", remove));
    });
    assert_eq!(world.incidents(), [NOT_ROUTED]);
    world.executor.tick();
    assert_eq!(ticket.unwrap().outcome(), Some(Outcome::Ended));
    assert_eq!(world.copies(&document)[0].1, CopyState::Removed);
    assert!(world.incidents().is_empty());

    // A delay withdrawn meanwhile.
    let (mut world, _, _) = delivered(HOUR, "");
    during_a_look(&mut world, |world| {
        world.activate(&world.configuration("", "", "")).unwrap();
    });
    assert!(world.incidents().is_empty());
}

#[test]
fn a_copy_whose_removal_did_not_answer_waits_for_it() {
    let (world, _, routing) = delivered(HOUR, "");
    look(&world);
    world.files.plan(|op, _| {
        let slow = Fault::Slow(TIMING.page * 2);
        (op == Op::SetAside).then_some(slow)
    });
    let choices = [("one", CopyChoice::Remove), ("two", CopyChoice::Leave)];
    world.undo(&routing, &choices);
    while !world.names("one").iter().all(|name| name.starts_with('.')) {
        thread::sleep(Duration::from_millis(5));
    }
    let incidents = [
        not_taken("one"),
        (IncidentKind::UndoIncomplete, Some("one".to_owned())),
    ];
    assert_eq!(world.incidents(), incidents);
    let before = world.everything();
    look(&world);
    assert_eq!(world.everything(), before);
    // The undo that ends tells what became of it.
    world.files.clear();
    world.undone(&routing, &choices);
    assert_eq!(world.incidents(), [correction("two")]);
}

#[test]
fn an_invalid_configuration_leaves_everything_as_it_is() {
    let (mut world, _, _) = delivered(HOUR, "");
    look(&world);
    raw(world.store.data_folder())
        .execute("UPDATE config_revisions SET toml = 'schema = 99'", [])
        .unwrap();
    world.restart();
    fs::remove_file(world.path("one").join(NAME)).unwrap();
    let before = world.everything();
    world.files.clear();
    look(&world);
    assert_eq!(world.everything(), before);
    assert!(world.files.calls(Op::Size).is_empty());
}
