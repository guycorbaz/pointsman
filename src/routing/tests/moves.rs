//! Moving a waiting document to another queue, and back.

use std::sync::Barrier;

use super::undo::ALLOWED;
use super::*;
use crate::store::tests::add_document;
use crate::store::{GoOn, Moving};

/// `inbox` opens `mail`, which opens `bills`, which opens `inbox`.
const QUEUES: &str = r#"
[[queue]]
id = "mail"
label = "Mail"
[[queue]]
id = "bills"
label = "Bills"
[[entry]]
id = "open-mail"
queue = "inbox"
label = "It is mail"
description = "Opens the mail"
opens = "mail"
[[entry]]
id = "mail-one"
queue = "mail"
label = "One"
description = "One and two"
route = [{ copy = "one" }, { copy = "two" }, { release = true }]
[[entry]]
id = "open-bills"
queue = "mail"
label = "It is a bill"
description = "Opens the bills"
opens = "bills"
[[entry]]
id = "start-again"
queue = "bills"
label = "Start again"
description = "Opens the inbox"
opens = "inbox"
[[entry]]
id = "mail-after-all"
queue = "bills"
label = "Mail after all"
description = "Opens the mail"
opens = "mail"
"#;

impl World {
    fn with_moves() -> Self {
        let world = Self::with(ALLOWED, ALLOWED, "");
        world.activate(&world.moves()).unwrap();
        world
    }

    fn moves(&self) -> String {
        self.configuration(ALLOWED, ALLOWED, "") + QUEUES
    }

    fn move_by(&self, document: &str, entry: &str) -> MoveAnswer {
        let desk = self.executor.desk();
        desk.move_document(document, entry, &PersonActor::local())
            .unwrap()
    }

    fn send_back(&self, document: &str, id: &str) -> MoveAnswer {
        let desk = self.executor.desk();
        desk.send_back(document, id, &PersonActor::local()).unwrap()
    }

    /// The queue of a waiting document, and the one that its way back leads to.
    fn place(&self, document: &str) -> (String, Option<String>) {
        let way = self.store.way_back(document).unwrap();
        (self.queued(document).queue_id, way.map(|way| way.queue_id))
    }

    fn way(&self, document: &str) -> String {
        self.store.way_back(document).unwrap().unwrap().id
    }

    /// Everything that a document is, but its queue and its way back.
    fn rest(&self, document: &str) -> Vec<String> {
        let database = raw(self.store.data_folder());
        let list = |query: &str| -> Vec<String> {
            let mut statement = database.prepare(query).unwrap();
            let columns = statement.column_count();
            let rows = statement.query_map([], |row| {
                let values = (0..columns).map(|at| row.get::<_, rusqlite::types::Value>(at));
                Ok(format!("{:?}", values.collect::<Result<Vec<_>, _>>()?))
            });
            rows.unwrap().collect::<Result<_, _>>().unwrap()
        };
        let mut all = list(&format!(
            "SELECT id, state, held_reason, duplicate_of, original_name, taken_at, state_changed_at
             FROM documents WHERE id = '{document}'"
        ));
        all.extend(list("SELECT * FROM copies"));
        all.extend(list("SELECT * FROM claims"));
        all.extend(list("SELECT * FROM routings"));
        all.extend(list("SELECT * FROM triage_time_counts"));
        all
    }
}

fn place(queue: &str, back: Option<&str>) -> (String, Option<String>) {
    (queue.to_owned(), back.map(str::to_owned))
}

#[test]
fn an_entry_moves_the_document_and_copies_nothing() {
    let world = World::with_moves();
    let document = world.document();
    let person = PersonActor::local();
    world.store.claim(&document, person.actor()).unwrap();
    assert_eq!(world.place(&document), place("inbox", None));
    let before = world.rest(&document);
    assert_eq!(world.move_by(&document, "open-mail"), MoveAnswer::Moved);
    assert_eq!(world.place(&document), place("mail", Some("inbox")));
    assert_eq!(world.rest(&document), before);
    // No destination was even looked at, and nothing is a routing.
    assert!(world.files.calls.lock().unwrap().is_empty());
    assert!(world.events("routing.started").is_empty());
    let moved = json!({"move_id": world.way(&document), "from_queue_id": "inbox",
        "to_queue_id": "mail", "entry_id": "open-mail", "entry_label": "It is mail"});
    assert_eq!(world.events("document.moved"), [moved]);

    // The entry is none of the queue where it waits now, and the others do not move it.
    for entry in ["open-mail", "mail-one", "both", "unknown"] {
        assert_eq!(world.move_by(&document, entry), MoveAnswer::OutOfDate);
    }
    assert_eq!(world.move_by("unknown", "open-mail"), MoveAnswer::OutOfDate);
    assert_eq!(world.events("document.moved").len(), 1);
    assert!(world.log.text().contains(&document));
}

#[test]
fn two_moves_are_taken_back_one_after_the_other() {
    let mut world = World::with_moves();
    let document = world.document();
    world.move_by(&document, "open-mail");
    let first = world.way(&document);
    world.move_by(&document, "open-bills");
    let second = world.way(&document);
    assert_eq!(world.place(&document), place("bills", Some("mail")));
    assert_eq!(world.send_back(&document, &first), MoveAnswer::OutOfDate);
    // The order survives a restart.
    world.restart();
    assert_eq!(world.place(&document), place("bills", Some("mail")));
    assert_eq!(world.send_back(&document, &second), MoveAnswer::Moved);
    assert_eq!(world.place(&document), place("mail", Some("inbox")));
    assert_eq!(world.send_back(&document, &second), MoveAnswer::OutOfDate);
    assert_eq!(world.send_back(&document, &first), MoveAnswer::Moved);
    assert_eq!(world.place(&document), place("inbox", None));
    assert_eq!(world.send_back(&document, &first), MoveAnswer::OutOfDate);
    let back = |id: &str, from: &str, to: &str, entry: &str, label: &str| {
        json!({"move_id": id, "from_queue_id": from, "to_queue_id": to, "entry_id": entry,
            "entry_label": label})
    };
    let told = [
        back(&second, "bills", "mail", "open-bills", "It is a bill"),
        back(&first, "mail", "inbox", "open-mail", "It is mail"),
    ];
    assert_eq!(world.events("document.sent_back"), told);

    // Of two that lead to the same queue, the last one counts.
    for entry in ["open-mail", "open-bills", "mail-after-all"] {
        assert_eq!(world.move_by(&document, entry), MoveAnswer::Moved);
    }
    for (queue, back) in [("mail", "bills"), ("bills", "mail"), ("mail", "inbox")] {
        assert_eq!(world.place(&document), place(queue, Some(back)));
        let sent = world.send_back(&document, &world.way(&document));
        assert_eq!(sent, MoveAnswer::Moved);
    }

    let mut from_inbox = Vec::new();
    // In a circle too, each way back is the one of the last move.
    for entry in ["open-mail", "open-bills", "start-again", "open-mail"] {
        assert_eq!(world.move_by(&document, entry), MoveAnswer::Moved);
        if world.place(&document) == place("mail", Some("inbox")) {
            from_inbox.push(world.way(&document));
        }
        if entry == "start-again" {
            // Back where it was by going on: that move was not taken back.
            let way = &from_inbox[0];
            assert!(!world.store.is_sent_back(&document, way).unwrap());
        }
    }
    for (queue, back) in [
        ("mail", Some("inbox")),
        ("inbox", Some("bills")),
        ("bills", Some("mail")),
        ("mail", Some("inbox")),
    ] {
        assert_eq!(world.place(&document), place(queue, back));
        let sent = world.send_back(&document, &world.way(&document));
        assert_eq!(sent, MoveAnswer::Moved);
    }
    assert_eq!(world.place(&document), place("inbox", None));
}

#[test]
fn a_held_or_partly_delivered_document_moves_as_it_is() {
    let mut world = World::with("", "", "");
    let partly = world.partly_deliver();
    world.activate(&world.moves()).unwrap();
    let held = world.document();
    for document in [&partly, &held] {
        let (before, known) = (world.rest(document), world.queued(document));
        assert!(known.hold.is_some() || known.partly_delivered);
        assert_eq!(world.move_by(document, "open-mail"), MoveAnswer::Moved);
        assert_eq!(world.rest(document), before);
        let mut moved = world.queued(document);
        assert_eq!(moved.queue_id, "mail");
        moved.queue_id = "inbox".to_owned();
        assert_eq!(moved, known);
    }
    // Moving does not confirm the hold.
    let refused = world.choose(&held, "mail-one", Decisions::default()).0;
    assert!(
        matches!(refused, Outcome::NotStarted(NotStarted::HoldUnconfirmed)),
        "{refused:?}"
    );
    let sent = world.send_back(&held, &world.way(&held));
    assert_eq!(sent, MoveAnswer::Moved);
    assert!(world.queued(&held).hold.is_some());
    // The missing copy is still the only one that the next routing makes.
    let done = world.route(&partly, "mail-one").routing;
    assert_eq!(done.state, RoutingState::Done);
    assert_eq!(world.names("one"), [NAME]);
}

#[test]
fn an_undo_and_a_return_lead_to_the_queue_that_the_document_left() {
    let mut world = World::with_moves();
    let document = world.document();
    world.move_by(&document, "open-mail");
    let routing = world.route(&document, "mail-one").routing;
    assert_eq!(routing.state, RoutingState::Done);
    world.undone(&routing.id, &[]);
    assert_eq!(world.place(&document), place("mail", Some("inbox")));

    let person = PersonActor::local();
    let discard = world
        .store
        .discard_document(&document, &Default::default(), &[], &person)
        .unwrap()
        .unwrap();
    // It waits no more: neither way moves it.
    assert_eq!(
        world.move_by(&document, "open-bills"),
        MoveAnswer::OutOfDate
    );
    let way = raw(world.store.data_folder())
        .query_row("SELECT id FROM moves", [], |row| row.get::<_, String>(0))
        .unwrap();
    assert_eq!(world.send_back(&document, &way), MoveAnswer::OutOfDate);
    let desk = world.executor.desk();
    let back = desk.return_document(&discard, &person).unwrap();
    assert_eq!(back, ReturnAnswer::Returned);
    assert_eq!(world.place(&document), place("mail", Some("inbox")));
    assert_eq!(world.send_back(&document, &way), MoveAnswer::Moved);
}

#[test]
fn a_document_comes_back_to_the_queue_of_its_input_without_a_way_back() {
    let mut world = World::with_moves();
    let document = world.document();
    world.move_by(&document, "open-mail");
    world.move_by(&document, "open-bills");
    let with_route = world.moves().replace("opens = \"inbox\"", ROUTE);
    world.activate(&with_route).unwrap();
    let routing = world.route(&document, "start-again").routing;
    // Its queue is gone when the routing is undone.
    let input = "[[input]]\nid = \"scans\"\npath = \"$/scans\"\nqueue = \"inbox\"\n";
    let input = input.replace('$', world.root.path().to_str().unwrap());
    world
        .activate(&(world.configuration(ALLOWED, ALLOWED, "") + &input))
        .unwrap();
    world.undone(&routing.id, &[]);
    assert_eq!(world.place(&document), place("inbox", None));
}

const ROUTE: &str = "route = [{ copy = \"one\" }, { release = true }]";

#[test]
fn a_way_back_to_a_queue_that_is_gone_changes_nothing() {
    let world = World::with_moves();
    let document = world.document();
    world.move_by(&document, "open-mail");
    world.move_by(&document, "open-bills");
    let way = world.way(&document);
    // Without `mail`, its entries, and the one that opens it.
    let all = world.moves();
    let (before, rest) = all.split_once("[[queue]]\nid = \"mail\"").unwrap();
    let bills = &rest[rest.find("[[queue]]").unwrap()..rest.find("[[entry]]").unwrap()];
    world.activate(&format!("{before}{bills}")).unwrap();
    assert_eq!(world.send_back(&document, &way), MoveAnswer::OutOfDate);
    assert_eq!(world.queued(&document).queue_id, "bills");
    assert!(world.events("document.sent_back").is_empty());
}

#[test]
fn a_queue_with_a_moved_document_stays() {
    let world = World::with_moves();
    let document = world.document();
    world.move_by(&document, "open-mail");
    let without = world.configuration(ALLOWED, ALLOWED, "");
    let Err(ActivationError::Refused(findings)) = world.activate(&without) else {
        panic!("accepted");
    };
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].code, Code::StateInUse);
    let args = [("kind", "queue"), ("id", "mail"), ("count", "1")];
    let args = args.map(|(name, value)| (name, value.to_owned()));
    assert_eq!(findings[0].args, args);
    world.send_back(&document, &world.way(&document));
    world.activate(&without).unwrap();
}

#[test]
fn a_move_and_a_routing_exclude_each_other() {
    let mut world = World::with_moves();
    let document = world.document();
    // Chosen, and not begun yet.
    let ticket = world.submit(&document, "both", Decisions::default());
    assert_eq!(world.move_by(&document, "open-mail"), MoveAnswer::Busy);
    // Meanwhile the entry opens a queue: it would copy nothing, and release the document.
    let both = "route = [{ copy = \"one\" }, { copy = \"two\" }, { release = true }]";
    let opens = world.moves().replacen(both, "opens = \"mail\"", 1);
    world.activate(&opens).unwrap();
    world.executor.tick();
    let outcome = ticket.outcome().unwrap();
    assert_eq!(outcome, Outcome::NotStarted(NotStarted::EntryGone));
    assert_eq!(world.place(&document), place("inbox", None));

    // Moved first: the choice made on the page of the first queue changes nothing.
    assert_eq!(world.move_by(&document, "both"), MoveAnswer::Moved);
    let late = world.choose(&document, "only-three", Decisions::default());
    assert_eq!(late.0, Outcome::NotStarted(NotStarted::EntryGone));
    assert!(world.events("routing.started").is_empty());
    assert!(world.names("three").is_empty());

    // Any other demand about the document, such as an undo or a discard, holds it.
    let desk = world.executor.desk();
    let reserved = desk.reserve(&document);
    assert!(reserved.is_some());
    let way = world.way(&document);
    assert_eq!(world.move_by(&document, "open-bills"), MoveAnswer::Busy);
    assert_eq!(world.send_back(&document, &way), MoveAnswer::Busy);
    drop(reserved);
    assert_eq!(world.send_back(&document, &way), MoveAnswer::Moved);
}

#[test]
fn the_same_move_from_two_pages_happens_once() {
    let world = World::with_moves();
    for round in 0..20 {
        let content = format!("document {round}");
        let document = add_document(&world.store, NAME, content.as_bytes());
        let gate = Arc::new(Barrier::new(3));
        let pages: Vec<_> = (0..3)
            .map(|_| {
                let (desk, gate) = (world.executor.desk(), gate.clone());
                let document = document.clone();
                thread::spawn(move || {
                    gate.wait();
                    let person = PersonActor::local();
                    desk.move_document(&document, "open-mail", &person).unwrap()
                })
            })
            .collect();
        let answers: Vec<_> = pages.into_iter().map(|page| page.join().unwrap()).collect();
        let count = |answer| answers.iter().filter(|it| **it == answer).count();
        assert_eq!(count(MoveAnswer::Moved), 1, "{answers:?}");
        let refused = count(MoveAnswer::Busy) + count(MoveAnswer::OutOfDate);
        assert_eq!(refused, 2, "{answers:?}");
        assert_eq!(world.place(&document), place("mail", Some("inbox")));
        assert_eq!(world.events("document.moved").len(), round + 1);
    }
}

#[test]
fn a_document_that_somebody_else_has_open_stays() {
    let world = World::with_moves();
    let document = world.document();
    world.move_by(&document, "open-mail");
    let claim = |until: &str| {
        raw(world.store.data_folder())
            .execute(
                "INSERT OR REPLACE INTO claims VALUES (?1, 'person', 'other', ?2, ?2)",
                [&document, until],
            )
            .unwrap();
    };
    claim("2999-01-01T00:00:00.000Z");
    let way = world.way(&document);
    assert_eq!(world.move_by(&document, "open-bills"), MoveAnswer::Claimed);
    assert_eq!(world.send_back(&document, &way), MoveAnswer::Claimed);
    assert_eq!(world.place(&document), place("mail", Some("inbox")));
    claim("2020-01-01T00:00:00.000Z");
    assert_eq!(world.move_by(&document, "open-bills"), MoveAnswer::Moved);
}

#[test]
fn a_move_follows_the_active_configuration_only() {
    let mut world = World::with_moves();
    let document = world.document();
    let stale = world.store.active().unwrap().unwrap();
    world
        .activate(&world.configuration(ALLOWED, ALLOWED, ""))
        .unwrap();
    let person = PersonActor::local();
    let active = (stale.number, stale.config.as_ref().unwrap());
    let moving = world
        .store
        .move_document(&document, "open-mail", active, &person);
    assert_eq!(moving.unwrap(), Moving::RevisionChanged);
    let back = world.store.send_back(&document, "any", active, &person);
    assert_eq!(back.unwrap(), Moving::RevisionChanged);
    assert_eq!(world.move_by(&document, "open-mail"), MoveAnswer::OutOfDate);
    assert_eq!(world.place(&document), place("inbox", None));

    raw(world.store.data_folder())
        .execute("UPDATE config_revisions SET toml = 'schema = 99'", [])
        .unwrap();
    world.restart();
    let refused = world.move_by(&document, "open-mail");
    assert_eq!(refused, MoveAnswer::ConfigInvalid);
}

#[test]
fn what_comes_next_is_in_a_queue_that_the_document_came_from() {
    let world = World::with_moves();
    let add = |name: &str| add_document(&world.store, name, name.as_bytes());
    let [document, first, bill] = ["a", "b", "c"].map(add);
    for entry in ["open-mail", "open-bills"] {
        world.move_by(&bill, entry);
    }
    let person = PersonActor::local();
    let next = |usable: &[&str]| {
        let is_usable = |id: &str| usable.contains(&id);
        let next = world
            .store
            .go_on_after(&document, person.actor(), is_usable)
            .unwrap();
        match next {
            GoOn::Document(id) | GoOn::Queue(id) => id,
        }
    };
    let all = ["inbox", "mail", "bills"];
    // Around in a circle, and back: no open move is left, so `bills` is not before `inbox`.
    for entry in ["open-mail", "open-bills", "start-again"] {
        world.move_by(&document, entry);
    }
    for _ in 0..3 {
        world.send_back(&document, &world.way(&document));
    }
    let leave = |id: &str| {
        raw(world.store.data_folder())
            .execute("UPDATE documents SET state = 'routed' WHERE id = ?1", [id])
            .unwrap();
    };
    let wait = |id: &str| {
        raw(world.store.data_folder())
            .execute("UPDATE documents SET state = 'queued' WHERE id = ?1", [id])
            .unwrap();
    };
    leave(&first);
    leave(&document);
    assert_eq!(next(&all), "inbox");

    // From `mail`, one queue back, and only where the person may go.
    wait(&document);
    world.move_by(&document, "open-mail");
    leave(&document);
    assert_eq!(next(&all), "inbox");
    wait(&first);
    assert_eq!(next(&all), first);
    assert_eq!(next(&["mail", "bills"]), "mail");
    // What somebody else has open is not offered.
    raw(world.store.data_folder())
        .execute(
            "INSERT INTO claims VALUES (?1, 'person', 'other', ?2, ?2)",
            [&first, "2999-01-01T00:00:00.000Z"],
        )
        .unwrap();
    assert_eq!(next(&all), "inbox");
}
