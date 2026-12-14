//! Undoing a routing, and the incidents that it leaves.

use std::collections::BTreeSet;
use std::sync::mpsc;

use super::*;
use crate::store::tests::routings;
use crate::store::{CopyOutcome, SettledAs, Settling, Twin, UndoState, UndoStop, UndoneCopy};

pub(super) const ALLOWED: &str = "allow_delete = true";

impl World {
    /// Routes a new document and returns it with its routing.
    pub(super) fn routed(&mut self, entry: &str) -> (String, String) {
        let document = self.document();
        let routing = self.route(&document, entry).routing;
        assert_eq!(routing.state, RoutingState::Done);
        (document, routing.id)
    }

    /// Every copy of the document, as if the page had said that each one will be removed.
    fn announced(&self, routing: &str) -> BTreeSet<String> {
        let detail = self.store.routing(routing).unwrap().unwrap();
        let copies = self.store.copies(&detail.routing.document_id).unwrap();
        copies.into_iter().map(|copy| copy.id).collect()
    }

    /// Undoes a routing with a choice for the copies at these destinations.
    pub(super) fn undo(&self, routing: &str, choices: &[(&str, CopyChoice)]) -> UndoAnswer {
        let document = self.store.routing(routing).unwrap().unwrap();
        let copies = self.store.copies(&document.routing.document_id).unwrap();
        let choice = |copy: &Delivered| {
            let (_, choice) = choices
                .iter()
                .find(|(id, _)| copy.destination_id == **id && copy.state != CopyState::Removed)?;
            Some((copy.id.clone(), *choice))
        };
        let choices = copies.iter().filter_map(choice).collect();
        let person = PersonActor::local();
        let desk = self.executor.desk();
        desk.undo(routing, &choices, &self.announced(routing), &person)
            .unwrap()
    }

    /// Undoes a routing to its end, and returns the outcome of each copy.
    pub(super) fn undone(
        &self,
        routing: &str,
        choices: &[(&str, CopyChoice)],
    ) -> Vec<(String, CopyOutcome)> {
        let answer = self.undo(routing, choices);
        assert!(matches!(answer, UndoAnswer::Ended), "{answer:?}");
        let detail = self.store.routing(routing).unwrap().unwrap();
        assert_eq!(detail.routing.state, RoutingState::Undone);
        assert!(!detail.routing.can_undo);
        assert_eq!(self.state(&detail.routing.document_id), "queued");
        let undo = detail.undo.unwrap();
        assert_eq!(undo.state, UndoState::Done);
        let outcome = |copy: UndoneCopy| (copy.spot.destination_id, copy.outcome);
        undo.copies.into_iter().map(outcome).collect()
    }

    pub(super) fn queued(&self, document: &str) -> crate::store::Document {
        match self.store.find_document(document).unwrap().unwrap() {
            DocumentPlace::InQueue(document) => document,
            _ => panic!("not in a queue"),
        }
    }

    /// As if a removal in this folder had not ended.
    fn cut_removal_short(&self, folder: &str) {
        let path = self.path(folder);
        let changed = raw(self.store.data_folder()).execute(
            "UPDATE steps SET state = 'removing', staging_path = destination_path
             WHERE destination_path = ?1 AND state = 'published'",
            [path.to_str().unwrap()],
        );
        assert_eq!(changed.unwrap(), 1);
    }

    fn survey(&self, routing: &str) -> Vec<(String, Found)> {
        let survey = self.executor.desk().survey_undo(routing).unwrap().unwrap();
        let survey = survey.unwrap().into_iter();
        survey
            .map(|(copy, found)| (copy.destination_id, found))
            .collect()
    }

    /// Kind and destination of every open incident.
    pub(super) fn incidents(&self) -> Vec<(IncidentKind, Option<String>)> {
        let incidents = self.store.open_incidents().unwrap().into_iter();
        incidents
            .map(|incident| (incident.kind, incident.spot.map(|spot| spot.destination_id)))
            .collect()
    }

    fn settle_first(&self, answer: SettledAs) -> SettlingAnswer {
        let id = self.store.open_incidents().unwrap()[0].id.clone();
        let person = PersonActor::local();
        let desk = self.executor.desk();
        desk.settle_incident(&id, answer, &person).unwrap()
    }

    /// Everything that an undo or a discard may change: the files, and the rows.
    pub(super) fn everything(&self) -> Vec<String> {
        let mut all = Vec::new();
        for folder in ["one", "two", "three", "staging"] {
            if self.path(folder).exists() {
                all.extend(
                    self.names(folder)
                        .into_iter()
                        .map(|name| format!("{folder}/{name}")),
                );
            }
        }
        let database = raw(self.store.data_folder());
        for (table, columns) in [
            ("documents", "id || state || queue_id"),
            ("routings", "id || state"),
            ("steps", "id || state"),
            ("copies", "id || state"),
            ("undos", "id || state"),
            ("incidents", "id || coalesce(closed_at, '')"),
            ("discards", "id || coalesce(returned_at, '')"),
            ("journal_events", "id"),
        ] {
            let rows: Vec<String> = database
                .prepare(&format!("SELECT {columns} FROM {table} ORDER BY id"))
                .unwrap()
                .query_map([], |row| row.get(0))
                .unwrap()
                .collect::<Result<_, _>>()
                .unwrap();
            all.extend(rows);
        }
        all
    }
}

pub(super) fn owned<T>(list: &[(&str, T)]) -> Vec<(String, T)>
where
    T: Copy,
{
    let owned = |(id, value): &(&str, T)| ((*id).to_owned(), *value);
    list.iter().map(owned).collect()
}

pub(super) fn correction(destination: &str) -> (IncidentKind, Option<String>) {
    let kind = IncidentKind::CorrectionNeeded;
    (kind, Some(destination.to_owned()))
}

#[test]
fn an_undo_removes_the_copies_where_it_is_allowed() {
    let mut world = World::with(ALLOWED, ALLOWED, "");
    let (document, routing) = world.routed("both");
    assert!(
        world
            .store
            .routing(&routing)
            .unwrap()
            .unwrap()
            .routing
            .can_undo
    );
    let before = world.everything();
    let survey = owned(&[("one", Found::Removable), ("two", Found::Removable)]);
    assert_eq!(world.survey(&routing), survey);
    assert_eq!(world.everything(), before, "a look changes nothing");

    let removed = owned(&[("one", CopyOutcome::Removed), ("two", CopyOutcome::Removed)]);
    assert_eq!(world.undone(&routing, &[]), removed);
    assert!(world.names("one").is_empty() && world.names("two").is_empty());
    assert!(world.incidents().is_empty());
    assert!(world.store.leftover_parts().unwrap().is_empty());
    assert!(!world.is_partly_delivered(&document));
    for event in world.events("copy.removed") {
        assert_eq!(event["confirmed_by_person"], false);
    }
    let undone = &world.events("routing.undone")[0];
    assert_eq!(undone["queue_id"], "inbox");
    assert_eq!(undone["copies"][0]["destination_id"], "one");
    assert_eq!(undone["copies"][0]["final_name"], NAME);
    assert_eq!(undone["copies"][1]["outcome"], "removed");
    let actor: (String, String) = raw(world.store.data_folder())
        .query_row(
            "SELECT actor_id, document_id FROM journal_events WHERE kind = 'routing.undone'",
            [],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .unwrap();
    assert_eq!(actor, ("local".to_owned(), document.clone()));

    // The original is there: both get it again, and that routing can be undone too.
    let again = world.route(&document, "both").routing;
    assert_eq!(again.state, RoutingState::Done);
    assert_eq!(world.read(&format!("one/{NAME}")), CONTENT);
    assert_eq!(world.undone(&again.id, &[]), removed);
}

#[test]
fn a_person_chooses_where_the_removal_is_not_allowed() {
    for (choice, outcome) in [
        (CopyChoice::Leave, CopyOutcome::Left),
        (CopyChoice::Remove, CopyOutcome::Removed),
    ] {
        let mut world = World::with("", ALLOWED, "");
        let (document, routing) = world.routed("both");
        let found = owned(&[("one", Found::Asks), ("two", Found::Removable)]);
        assert_eq!(world.survey(&routing), found);
        // Without the choice, nothing happens.
        let before = world.everything();
        let answer = world.undo(&routing, &[]);
        assert!(matches!(answer, UndoAnswer::Undecided(_)), "{answer:?}");
        assert_eq!(world.everything(), before);

        let outcomes = owned(&[("one", outcome), ("two", CopyOutcome::Removed)]);
        assert_eq!(world.undone(&routing, &[("one", choice)]), outcomes);
        let is_left = choice == CopyChoice::Leave;
        assert_eq!(world.names("one").len(), usize::from(is_left));
        let expected = if is_left {
            vec![correction("one")]
        } else {
            Vec::new()
        };
        assert_eq!(world.incidents(), expected);
        assert_eq!(world.events("incident.opened").len(), expected.len());
        assert_eq!(world.events("copy.left").len(), expected.len());
        assert!(!world.is_partly_delivered(&document));
        assert_eq!(world.queued(&document).undone, is_left);
    }
}

#[test]
fn an_explicit_leave_wins_over_a_destination_that_allows_the_removal() {
    let mut world = World::new();
    let (_, routing) = world.routed("both");
    world
        .activate(&world.configuration(ALLOWED, ALLOWED, ""))
        .unwrap();
    let leave = [("one", CopyChoice::Leave), ("two", CopyChoice::Leave)];
    let left = owned(&[("one", CopyOutcome::Left), ("two", CopyOutcome::Left)]);
    assert_eq!(world.undone(&routing, &leave), left);
    assert_eq!(world.names("one"), [NAME]);
}

#[test]
fn a_taken_copy_is_delivered_again_only_once_it_was_removed_there() {
    for answer in [SettledAs::RemovedThere, SettledAs::KeptThere] {
        let mut world = World::with("", "consumer = \"takes\"", "");
        let (document, routing) = world.routed("both");
        fs::remove_file(world.path("two").join(NAME)).unwrap();
        // The one that takes files got its copy first.
        let outcomes = owned(&[("two", CopyOutcome::Gone), ("one", CopyOutcome::Removed)]);
        let remove = [("one", CopyChoice::Remove)];
        assert_eq!(world.undone(&routing, &remove), outcomes);
        assert_eq!(world.incidents(), [correction("two")]);

        let id = world.store.open_incidents().unwrap()[0].id.clone();
        let settled = SettlingAnswer::Ended(Settling::Done);
        assert_eq!(world.settle_first(answer), settled);
        assert!(world.incidents().is_empty());
        let resolved = &world.events("incident.resolved")[0];
        assert_eq!(resolved["answer"], answer.as_str());
        assert_eq!(resolved["destination_id"], "two");
        // Twice changes nothing.
        let person = PersonActor::local();
        let desk = world.executor.desk();
        for (incident, expected) in [
            (id.as_str(), Settling::AlreadyClosed),
            ("other", Settling::NotFound),
        ] {
            let other = SettledAs::RemovedThere;
            let again = desk.settle_incident(incident, other, &person).unwrap();
            assert_eq!(again, SettlingAnswer::Ended(expected));
        }
        assert_eq!(world.events("incident.resolved").len(), 1);

        let again = world.route(&document, "both");
        assert_eq!(again.routing.state, RoutingState::Done);
        assert_eq!(world.names("one"), [NAME]);
        let is_delivered = answer == SettledAs::RemovedThere;
        assert_eq!(world.names("two").len(), usize::from(is_delivered));
        let step = if is_delivered {
            StepState::Published
        } else {
            StepState::Skipped
        };
        assert_eq!(again.lines[1].step, step);

        // Settled once: no second incident for the same copy.
        if !is_delivered {
            world.undone(&again.routing.id, &remove);
            assert!(world.incidents().is_empty());
        }
    }
}

#[test]
fn an_undo_treats_the_copies_of_every_routing_of_the_document() {
    let mut world = World::with(ALLOWED, ALLOWED, "");
    world.activate(&world.configuration("", "", "")).unwrap();
    let document = world.partly_deliver();
    let routing = world.route(&document, "both").routing;
    assert!(routing.only_missing);
    // Only the last one is offered.
    let all = routings(&world.store);
    let offered: Vec<_> = all.iter().map(|one| one.can_undo).collect();
    assert_eq!(offered, [true, false]);
    let answer = world.undo(&all[1].id, &[]);
    assert!(matches!(answer, UndoAnswer::OutOfDate));
    world
        .activate(&world.configuration(ALLOWED, ALLOWED, ""))
        .unwrap();
    let removed = owned(&[("one", CopyOutcome::Removed), ("two", CopyOutcome::Removed)]);
    assert_eq!(world.undone(&routing.id, &[]), removed);
    assert!(world.names("one").is_empty() && world.names("two").is_empty());
}

#[test]
fn a_destination_that_is_not_ready_refuses_the_undo() {
    let settings = format!("{ALLOWED}\nmarker = \".mounted\"");
    let mut world = World::with(ALLOWED, &settings, "");
    fs::write(world.path("two/.mounted"), "").unwrap();
    let (_, routing) = world.routed("both");
    // Long enough for a slow machine: only the folder that hangs may pass it.
    let timing = Timing {
        page: Duration::from_secs(1),
        ..TIMING
    };
    let files = Arc::new(world.files.clone());
    world.executor = Executor::with(world.store.clone(), files, timing).0;
    let refused = |world: &World, obstacle: Obstacle| {
        let before = world.everything();
        let expected = TakeBackRefusal::Destinations(vec![(at("two"), obstacle)]);
        match world.undo(&routing, &[]) {
            UndoAnswer::Refused(refusal) => assert_eq!(refusal, expected),
            other => panic!("{other:?}"),
        }
        let survey = world.executor.desk().survey_undo(&routing);
        assert_eq!(survey.unwrap().unwrap().unwrap_err(), expected);
        assert_eq!(world.everything(), before);
    };
    fs::rename(world.path("two"), world.path("away")).unwrap();
    refused(&world, Obstacle::NotReady(Refusal::Missing));
    fs::create_dir(world.path("two")).unwrap();
    refused(&world, Obstacle::NotReady(Refusal::MarkerMissing));
    fs::remove_dir(world.path("two")).unwrap();
    fs::rename(world.path("away"), world.path("two")).unwrap();
    world.files.plan(|op, path| {
        let hangs = op == Op::IsFolder && path.ends_with("two");
        hangs.then_some(Fault::Slow(Duration::from_secs(8)))
    });
    let start = Instant::now();
    refused(&world, Obstacle::NoAnswer);
    assert!(start.elapsed() < Duration::from_secs(6));
    world.files.clear();
    world.undone(&routing, &[]);
}

#[test]
fn a_destination_without_configuration_keeps_its_copy() {
    let mut world = World::with(ALLOWED, ALLOWED, "");
    let (_, routing) = world.routed("both");
    let full = world.configuration(ALLOWED, ALLOWED, "");
    let moved = full.replace("/two\"", "/three/two\"");
    fs::create_dir(world.path("three/two")).unwrap();
    // The destination moved, but its old folder is there: its copy is found.
    world.activate(&moved).unwrap();
    let found = owned(&[("one", Found::Removable), ("two", Found::Removable)]);
    assert_eq!(world.survey(&routing), found);
    let nowhere = owned(&[("one", Found::Removable), ("two", Found::Unconfigured)]);
    fs::rename(world.path("two"), world.path("away")).unwrap();
    assert_eq!(world.survey(&routing), nowhere);
    fs::rename(world.path("away"), world.path("two")).unwrap();

    let root = world.root.path().to_str().unwrap().to_owned();
    let only_one = format!(
        "schema = 1\n[[destination]]\nid = \"one\"\npath = \"{root}/one\"\n{ALLOWED}\n
         [[queue]]\nid = \"inbox\"\nlabel = \"Inbox\"\n"
    );
    world.activate(&only_one).unwrap();
    assert_eq!(world.survey(&routing), nowhere);
    let outcomes = owned(&[("one", CopyOutcome::Removed), ("two", CopyOutcome::Left)]);
    assert_eq!(world.undone(&routing, &[]), outcomes);
    assert_eq!(world.names("two"), [NAME]);
    assert_eq!(world.incidents(), [correction("two")]);
}

#[test]
fn a_changed_copy_and_one_that_was_there_before_are_never_removed() {
    let mut world = World::with(ALLOWED, ALLOWED, "");
    fs::write(world.path("one").join(NAME), CONTENT).unwrap();
    let (_, routing) = world.routed("both");
    fs::write(world.path("two").join(NAME), "edited").unwrap();
    let found = owned(&[("one", Found::AlreadyThere), ("two", Found::Changed)]);
    assert_eq!(world.survey(&routing), found);
    let remove = [("one", CopyChoice::Remove), ("two", CopyChoice::Remove)];
    let outcomes = owned(&[
        ("one", CopyOutcome::AlreadyPresent),
        ("two", CopyOutcome::Changed),
    ]);
    assert_eq!(world.undone(&routing, &remove), outcomes);
    assert_eq!(world.read(&format!("one/{NAME}")), CONTENT);
    assert_eq!(world.read(&format!("two/{NAME}")), b"edited");
    assert_eq!(world.incidents(), [correction("two")]);
}

#[test]
fn a_copy_that_changes_after_the_confirmation_stays() {
    let mut world = World::with(ALLOWED, "", "");
    let (_, routing) = world.routed("both");
    let copy = world.path("one").join(NAME);
    world.files.plan(move |op, path| {
        if op == Op::SetAside && path == copy {
            fs::write(&copy, "edited").unwrap();
        }
        None
    });
    let remove = [("two", CopyChoice::Remove)];
    let outcomes = owned(&[("one", CopyOutcome::Changed), ("two", CopyOutcome::Removed)]);
    assert_eq!(world.undone(&routing, &remove), outcomes);
    assert_eq!(world.read(&format!("one/{NAME}")), b"edited");
    assert_eq!(world.incidents(), [correction("one")]);
}

#[test]
fn the_document_returns_to_the_queue_of_its_input_when_its_own_is_gone() {
    let mut world = World::with(ALLOWED, ALLOWED, "");
    let (document, routing) = world.routed("both");
    let folders = world.configuration(ALLOWED, ALLOWED, "");
    let folders = folders.split("[[queue]]").next().unwrap().to_owned();
    let root = world.root.path().to_str().unwrap();
    let other = format!(
        "{folders}[[queue]]\nid = \"other\"\nlabel = \"Other\"\n
         [[input]]\nid = \"scans\"\npath = \"{root}/three\"\nqueue = \"other\"\n"
    );
    let other = other.replace(
        &format!("path = \"{root}/three\"\ncopy"),
        "path = \"/x\"\ncopy",
    );
    world.activate(&folders).unwrap();
    let before = world.everything();
    let answer = world.undo(&routing, &[]);
    let is_refused = matches!(answer, UndoAnswer::Refused(TakeBackRefusal::NoQueue));
    assert!(is_refused, "{answer:?}");
    assert_eq!(world.everything(), before);

    world.activate(&other).unwrap();
    world.undone(&routing, &[]);
    match world.store.find_document(&document).unwrap().unwrap() {
        DocumentPlace::InQueue(document) => assert_eq!(document.queue_id, "other"),
        _ => panic!("not in a queue"),
    }
    assert_eq!(world.events("routing.undone")[0]["queue_id"], "other");
}

#[test]
fn an_undo_that_cannot_remove_a_copy_can_be_started_again() {
    let mut world = World::with(ALLOWED, ALLOWED, "");
    let (document, routing) = world.routed("both");
    world
        .files
        .plan(|op, path| (op == Op::SetAside && is_in(path, "two")).then_some(Fault::Errno(13)));
    for _ in 0..2 {
        let answer = world.undo(&routing, &[]);
        assert!(matches!(answer, UndoAnswer::Ended));
        assert_eq!(world.state(&document), "routed");
        let detail = world.store.routing(&routing).unwrap().unwrap();
        assert!(detail.routing.can_undo);
        let undo = detail.undo.unwrap();
        assert_eq!(undo.state, UndoState::Incomplete);
        assert_eq!(undo.reason, Some(UndoStop::RemovalFailed));
        assert_eq!(undo.reason_spot, Some(at("two")));
        // One for the same problem.
        let incident = (IncidentKind::UndoIncomplete, Some("two".to_owned()));
        assert_eq!(world.incidents(), [incident]);
        assert!(world.names("one").is_empty());
        assert_eq!(world.names("two"), [NAME]);
    }
    let told = json!({"code": "removal_failed", "destination_id": "two",
        "undo_id": world.events("routing.undo_incomplete")[0]["undo_id"]});
    assert_eq!(world.events("routing.undo_incomplete")[0], told);
    // A person cannot settle it: only the end of the undo does.
    let settled = world.settle_first(SettledAs::KeptThere);
    assert_eq!(settled, SettlingAnswer::Ended(Settling::NotFound));

    // What the next undo needs stays in the configuration.
    let root = world.root.path().to_str().unwrap().to_owned();
    let one = format!("schema = 1\n[[destination]]\nid = \"one\"\npath = \"{root}/one\"\n");
    let Err(ActivationError::Refused(findings)) = world.activate(&one) else {
        panic!("accepted");
    };
    let ids: Vec<_> = findings.iter().map(|finding| &finding.args[1].1).collect();
    assert_eq!(ids, ["two", "inbox"]);

    // Its end tells of both copies, also of the one removed the first time.
    world.files.clear();
    let removed = owned(&[("one", CopyOutcome::Removed), ("two", CopyOutcome::Removed)]);
    assert_eq!(world.undone(&routing, &[]), removed);
    assert!(world.incidents().is_empty());
    assert_eq!(world.events("incident.resolved")[0]["answer"], Value::Null);
}

/// Makes every later change of the database fail, as if the process were gone.
pub(super) fn kill(folder: &Path) {
    let database = raw(folder);
    let mut triggers = String::new();
    for table in [
        "documents",
        "routings",
        "steps",
        "copies",
        "undos",
        "incidents",
        "discards",
        "journal_events",
    ] {
        for change in ["INSERT", "UPDATE"] {
            triggers += &format!(
                "CREATE TRIGGER kill_{change}_{table} BEFORE {change} ON {table}
                 BEGIN SELECT RAISE(ABORT, 'killed'); END;"
            );
        }
    }
    database.execute_batch(&triggers).unwrap();
}

pub(super) fn revive(folder: &Path) {
    let database = raw(folder);
    let names: Vec<String> = database
        .prepare("SELECT name FROM sqlite_schema WHERE type = 'trigger'")
        .unwrap()
        .query_map([], |row| row.get(0))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap();
    for name in names {
        database
            .execute_batch(&format!("DROP TRIGGER {name}"))
            .unwrap();
    }
}

/// What must hold once Pointsman is back after a stop: no file and no original is lost,
/// the undo is incomplete with one incident when it had begun, and a second one ends.
fn recovers(world: &mut World, document: &str, routing: &str, at: &str) {
    revive(world.store.data_folder());
    world.files.clear();
    world.restart();
    assert_eq!(
        fs::read(world.store.documents_folder().join(document)).unwrap(),
        CONTENT
    );
    assert_eq!(world.state(document), "routed", "{at}");
    for folder in ["one", "two"] {
        let copies = world.store.copies(document).unwrap();
        let copy = copies.iter().find(|copy| copy.destination_id == folder);
        let is_removed = copy.unwrap().state == CopyState::Removed;
        if is_removed {
            assert!(world.names(folder).is_empty(), "{at}");
        } else {
            assert_eq!(world.names(folder), [NAME], "{at}");
            assert_eq!(world.read(&format!("{folder}/{NAME}")), CONTENT);
        }
    }
    assert!(world.store.running_undos().unwrap().is_empty());
    let undo = world.store.routing(routing).unwrap().unwrap().undo;
    let incidents = world.incidents();
    if let Some(undo) = undo {
        assert_eq!(undo.state, UndoState::Incomplete, "{at}");
        assert_eq!(undo.reason, Some(UndoStop::Restarted), "{at}");
        assert_eq!(incidents, [(IncidentKind::UndoIncomplete, None)], "{at}");
    } else {
        assert!(incidents.is_empty());
        assert_eq!(world.names("one").len() + world.names("two").len(), 2);
    }
    let removed = owned(&[("one", CopyOutcome::Removed), ("two", CopyOutcome::Removed)]);
    assert_eq!(world.undone(routing, &[]), removed, "{at}");
    assert!(world.incidents().is_empty(), "{at}");
    assert!(world.names("one").is_empty() && world.names("two").is_empty());
    assert!(world.store.leftover_parts().unwrap().is_empty());
}

#[test]
fn a_stop_at_any_file_operation_of_an_undo_loses_nothing() {
    let (mut stops, mut recovered) = (0, 0);
    for happens in [false, true] {
        for operation in 0.. {
            let mut world = World::with(ALLOWED, ALLOWED, "");
            let (document, routing) = world.routed("both");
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
            let choices = BTreeMap::new();
            let announced = world.announced(&routing);
            let desk = world.executor.desk();
            let _ = desk.undo(&routing, &choices, &announced, &PersonActor::local());
            if !*reached.lock().unwrap() {
                break;
            }
            stops += 1;
            let at = format!("operation {operation}, done: {happens}");
            if world.store.running_undos().unwrap().is_empty() {
                assert_eq!(world.names("one").len() + world.names("two").len(), 2);
            } else {
                recovered += 1;
            }
            recovers(&mut world, &document, &routing, &at);
        }
    }
    assert!(stops > 20 && recovered > 12, "{stops} {recovered}");
}

#[test]
fn a_stop_at_any_write_of_an_undo_loses_nothing() {
    for (change, when) in [
        ("INSERT ON undos", "1"),
        ("UPDATE ON steps", "NEW.state = 'removing'"),
        ("UPDATE ON copies", "NEW.state = 'removed'"),
        (
            "UPDATE ON copies",
            "NEW.state = 'removed' AND NEW.destination_id = 'two'",
        ),
        ("INSERT ON journal_events", "NEW.kind = 'copy.removed'"),
        (
            "UPDATE ON steps",
            "NEW.state = 'published' AND NEW.staging_path IS NULL AND OLD.state = 'published'",
        ),
        ("UPDATE ON routings", "NEW.state = 'undone'"),
        ("UPDATE ON undos", "NEW.state = 'done'"),
        ("UPDATE ON documents", "NEW.state = 'queued'"),
        ("INSERT ON journal_events", "NEW.kind = 'routing.undone'"),
    ] {
        let mut world = World::with(ALLOWED, ALLOWED, "");
        let (document, routing) = world.routed("both");
        // Neither can it write that it stopped.
        raw(world.store.data_folder())
            .execute_batch(&format!(
                "CREATE TRIGGER crash BEFORE {change} WHEN {when}
                 BEGIN SELECT RAISE(ABORT, 'crash'); END;
                 CREATE TRIGGER mute BEFORE UPDATE ON undos WHEN NEW.state = 'incomplete'
                 BEGIN SELECT RAISE(ABORT, 'crash'); END;"
            ))
            .unwrap();
        let desk = world.executor.desk();
        let choices = BTreeMap::new();
        let announced = world.announced(&routing);
        let result = desk.undo(&routing, &choices, &announced, &PersonActor::local());
        assert!(result.is_err(), "{change} {when}");
        recovers(&mut world, &document, &routing, &format!("{change} {when}"));
    }
}

#[test]
fn an_undo_that_the_store_refused_is_closed_at_once_or_by_the_next_one() {
    for is_mute in [false, true] {
        let mut world = World::with(ALLOWED, ALLOWED, "");
        let (_, routing) = world.routed("both");
        let database = raw(world.store.data_folder());
        let mut triggers = "CREATE TRIGGER crash BEFORE UPDATE ON routings
             BEGIN SELECT RAISE(ABORT, 'crash'); END;"
            .to_owned();
        if is_mute {
            triggers += "CREATE TRIGGER mute BEFORE UPDATE ON undos
                 BEGIN SELECT RAISE(ABORT, 'crash'); END;";
        }
        database.execute_batch(&triggers).unwrap();
        let desk = world.executor.desk();
        let choices = BTreeMap::new();
        let announced = world.announced(&routing);
        let answer = desk.undo(&routing, &choices, &announced, &PersonActor::local());
        assert_eq!(answer.is_err(), is_mute);
        assert_eq!(world.incidents().len(), usize::from(!is_mute));
        revive(world.store.data_folder());
        world.undone(&routing, &[]);
        assert!(world.incidents().is_empty());
        let stopped = world.events("routing.undo_incomplete");
        assert_eq!(stopped.len(), 1);
        assert_eq!(stopped[0]["code"], "internal_error");
    }
}

#[test]
fn a_removal_that_did_not_answer_is_settled_by_the_next_undo() {
    let mut world = World::with(ALLOWED, ALLOWED, "");
    let (document, routing) = world.routed("both");
    world.files.plan(|op, path| {
        let hangs = op == Op::SetAside && is_in(path, "one");
        hangs.then_some(Fault::Slow(Duration::from_millis(600)))
    });
    world.undo(&routing, &[]);
    assert_eq!(world.state(&document), "routed");
    // The call may still remove the copy: nothing is told of it, and nothing is done.
    let found = owned(&[("one", Found::CutShort), ("two", Found::Removable)]);
    assert_eq!(world.survey(&routing), found);
    let why = TakeBackRefusal::Destinations(vec![(at("one"), Obstacle::NoAnswer)]);
    match world.undo(&routing, &[]) {
        UndoAnswer::Refused(refusal) => assert_eq!(refusal, why),
        other => panic!("{other:?}"),
    }
    wait_until(|| world.executor.desk().health().abandoned == 0);
    world.files.clear();
    let removed = owned(&[("one", CopyOutcome::Removed), ("two", CopyOutcome::Removed)]);
    assert_eq!(world.undone(&routing, &[]), removed);
    assert!(world.names("one").is_empty() && world.names("two").is_empty());
}

#[test]
fn the_same_undo_from_two_pages_runs_once() {
    let mut world = World::with(ALLOWED, ALLOWED, "");
    let (document, routing) = world.routed("both");
    let other = add_file(&world.store, NAME, b"another document");
    world.files.plan(|op, path| {
        let is_slow = op == Op::SetAside && is_in(path, "one");
        is_slow.then_some(Fault::Slow(Duration::from_millis(150)))
    });
    let desk = world.executor.desk();
    let running = {
        let (desk, routing) = (desk.clone(), routing.clone());
        let announced = world.announced(&routing);
        thread::spawn(move || {
            let choices = BTreeMap::new();
            desk.undo(&routing, &choices, &announced, &PersonActor::local())
                .unwrap()
        })
    };
    wait_until(|| !world.store.running_undos().unwrap().is_empty());
    assert!(desk.is_reserved(&document));
    assert!(matches!(world.undo(&routing, &[]), UndoAnswer::Busy));
    // Another document is routed meanwhile, and a failure of the executor ends nothing.
    world.executor.unfinished = true;
    let done = world.route(&other, "only-three").routing;
    assert_eq!(done.state, RoutingState::Done);
    assert!(!world.store.running_undos().unwrap().is_empty());
    assert!(matches!(running.join().unwrap(), UndoAnswer::Ended));
    assert_eq!(world.state(&document), "queued");
    assert!(!desk.is_reserved(&document));

    assert!(matches!(world.undo(&routing, &[]), UndoAnswer::OutOfDate));
    assert!(desk.survey_undo(&routing).unwrap().is_none());
    assert_eq!(world.events("routing.undone").len(), 1);
}

#[test]
fn a_document_that_is_routed_has_no_incident_settled() {
    let mut world = World::new();
    let (document, routing) = world.routed("both");
    let leave = [("one", CopyChoice::Leave), ("two", CopyChoice::Leave)];
    world.undone(&routing, &leave);
    world.submit(&document, "both", Decisions::default());
    let busy = world.settle_first(SettledAs::RemovedThere);
    assert_eq!(busy, SettlingAnswer::Busy);
    assert_eq!(world.incidents().len(), 2);
    world.executor.tick();
    // The routing counted on both copies.
    assert!(world.incidents().is_empty());
}

/// Leaves the copy in `one` with an entry that has no copy for it.
fn left_by_another_entry(world: &mut World) -> (String, String) {
    let document = world.partly_deliver();
    let copy = world.store.copies(&document).unwrap()[0].id.clone();
    let leave = decisions(&[(&copy, CopyChoice::Leave)]);
    let routing = world.route_with(&document, "only-three", leave).routing;
    assert_eq!(routing.state, RoutingState::Done);
    assert_eq!(world.incidents(), [correction("one")]);
    (document, routing.id)
}

#[test]
fn a_copy_left_by_another_entry_has_one_incident() {
    let all = [
        ("one", CopyChoice::Leave),
        ("two", CopyChoice::Remove),
        ("three", CopyChoice::Remove),
    ];
    // Still open: an undo opens no second one, and nobody is asked again.
    let mut world = World::new();
    let (document, routing) = left_by_another_entry(&mut world);
    world.undone(&routing, &all);
    assert_eq!(world.incidents(), [correction("one")]);
    let again = world.route(&document, "only-three").routing;
    assert_eq!(again.state, RoutingState::Done);
    assert_eq!(world.incidents(), [correction("one")]);
    let kind = IncidentKind::CorrectionNeeded;
    assert_eq!(world.incident_events("incident.opened", kind).len(), 1);

    // A removal closes it.
    world.undone(&again.id, &all);
    remove(&world, &document);
    assert!(world.names("one").is_empty());
    assert!(world.incidents().is_empty());
    let resolved = &world.incident_events("incident.resolved", kind)[0];
    assert_eq!(resolved["answer"], Value::Null);

    // Settled as kept there: it never opens again.
    let mut world = World::new();
    let (document, routing) = left_by_another_entry(&mut world);
    world.settle_first(SettledAs::KeptThere);
    world.undone(&routing, &all);
    world.route(&document, "only-three");
    assert!(world.incidents().is_empty());

    // A routing that counts on the copy closes it, and a later undo opens it again.
    let mut world = World::new();
    let (document, routing) = left_by_another_entry(&mut world);
    world.undone(&routing, &all);
    let both = world.route(&document, "both").routing;
    assert!(world.incidents().is_empty());
    world.undone(&both.id, &all);
    assert_eq!(world.incidents(), [correction("one")]);
}

#[test]
fn a_copy_that_is_gone_when_another_entry_leaves_it_out_has_an_incident() {
    for choice in [CopyChoice::Leave, CopyChoice::Remove] {
        let mut world = World::new();
        let document = world.partly_deliver();
        let copy = world.store.copies(&document).unwrap()[0].id.clone();
        fs::remove_file(world.path("one").join(NAME)).unwrap();
        world.route_with(&document, "only-three", decisions(&[(&copy, choice)]));
        assert_eq!(world.incidents(), [correction("one")]);
    }
    // Not for a file that was there before.
    let mut world = World::new();
    fs::write(world.path("one").join(NAME), CONTENT).unwrap();
    let document = world.partly_deliver();
    let copy = world.store.copies(&document).unwrap()[0].id.clone();
    let remove = decisions(&[(&copy, CopyChoice::Remove)]);
    world.route_with(&document, "only-three", remove);
    assert_eq!(world.names("one"), [NAME]);
    assert!(world.incidents().is_empty());
}

#[test]
fn nothing_is_undone_with_an_invalid_configuration() {
    let mut world = World::with(ALLOWED, ALLOWED, "");
    let (_, routing) = world.routed("both");
    raw(world.store.data_folder())
        .execute("UPDATE config_revisions SET toml = 'schema = 99'", [])
        .unwrap();
    world.restart();
    let before = world.everything();
    let answer = world.undo(&routing, &[]);
    let refused = matches!(answer, UndoAnswer::Refused(TakeBackRefusal::ConfigInvalid));
    assert!(refused, "{answer:?}");
    assert_eq!(world.everything(), before);
}

#[test]
fn an_undo_never_ends_while_a_removal_is_open() {
    let mut world = World::with(ALLOWED, ALLOWED, "");
    let (_, routing) = world.routed("both");
    world.cut_removal_short("one");
    let moved = world.configuration(ALLOWED, ALLOWED, "");
    let moved = moved.replace("/one\"", "/three/one\"");
    fs::create_dir(world.path("three/one")).unwrap();
    world.activate(&moved).unwrap();
    fs::rename(world.path("one"), world.path("away")).unwrap();

    let found = owned(&[("one", Found::CutShort), ("two", Found::Removable)]);
    assert_eq!(world.survey(&routing), found);
    let before = world.everything();
    let why = TakeBackRefusal::Destinations(vec![(at("one"), Obstacle::NoAnswer)]);
    match world.undo(&routing, &[]) {
        UndoAnswer::Refused(refusal) => assert_eq!(refusal, why),
        other => panic!("{other:?}"),
    }
    assert_eq!(world.everything(), before);
    assert_eq!(world.names("two"), [NAME]);
}

#[test]
fn a_destination_with_an_open_removal_stays_configured() {
    let mut world = World::new();
    let (_, routing) = world.routed("both");
    let leave = [("one", CopyChoice::Leave), ("two", CopyChoice::Leave)];
    world.undone(&routing, &leave);
    world.cut_removal_short("one");
    let root = world.root.path().to_str().unwrap().to_owned();
    let empty = "schema = 1\n[[queue]]\nid = \"inbox\"\nlabel = \"Inbox\"\n";
    let Err(ActivationError::Refused(findings)) = world.activate(empty) else {
        panic!("accepted");
    };
    let ids: Vec<_> = findings.iter().map(|finding| &finding.args[1].1).collect();
    assert_eq!(ids, ["one"]);
    let with_one = format!("{empty}[[destination]]\nid = \"one\"\npath = \"{root}/one\"\n");
    world.activate(&with_one).unwrap();
}

#[test]
fn only_what_the_page_announced_is_removed_without_a_choice() {
    let mut world = World::with(ALLOWED, ALLOWED, "");
    let (document, routing) = world.routed("both");
    let copies = world.store.copies(&document).unwrap();
    let id = |destination: &str| {
        let copy = copies
            .iter()
            .find(|copy| copy.destination_id == destination);
        copy.unwrap().id.clone()
    };
    let desk = world.executor.desk();
    let (none, person) = (BTreeMap::new(), PersonActor::local());
    // The page said that the one in `one` would stay, for a reason that went away.
    let before = world.everything();
    let told = BTreeSet::from([id("two")]);
    let answer = desk.undo(&routing, &none, &told, &person).unwrap();
    assert!(matches!(answer, UndoAnswer::Undecided(_)), "{answer:?}");
    assert_eq!(world.everything(), before);

    // It announced both, but `one` asks by now.
    let both = BTreeSet::from([id("one"), id("two")]);
    let asks = world.configuration("", ALLOWED, "");
    world.activate(&asks).unwrap();
    let answer = desk.undo(&routing, &none, &both, &person).unwrap();
    assert!(matches!(answer, UndoAnswer::Undecided(_)), "{answer:?}");
    assert_eq!(world.names("one"), [NAME]);

    let choice = BTreeMap::from([(id("one"), CopyChoice::Remove)]);
    let answer = desk.undo(&routing, &choice, &told, &person).unwrap();
    assert!(matches!(answer, UndoAnswer::Ended), "{answer:?}");
    let removed = world.events("copy.removed").into_iter();
    let removed: Vec<_> = removed
        .map(|event| {
            (
                event["destination_id"] == "one",
                event["confirmed_by_person"] == true,
            )
        })
        .collect();
    assert_eq!(removed, [(true, true), (false, false)]);
}

#[test]
fn a_file_that_another_sent_document_counts_on_is_never_removed() {
    let mut world = World::with(ALLOWED, "", "");
    let (first, routing) = world.routed("both");
    let second = world.document();
    let confirm = Decisions {
        confirm_hold: true,
        ..Decisions::default()
    };
    let other = world.route_with(&second, "both", confirm).routing;
    let shared = owned(&[("one", Found::Shared), ("two", Found::Shared)]);
    assert_eq!(world.survey(&routing), shared);
    let left = owned(&[("one", CopyOutcome::Left), ("two", CopyOutcome::Left)]);
    // Even for a page that still offered the choice.
    let remove = [("two", CopyChoice::Remove)];
    assert_eq!(world.undone(&routing, &remove), left);
    assert_eq!(world.incidents(), [correction("one"), correction("two")]);

    // Neither with the button.
    let copies = world.store.copies(&first).unwrap();
    let button = |copy: &Delivered| {
        let desk = world.executor.desk();
        desk.remove_copy(&first, &copy.id, &PersonActor::local())
            .unwrap()
    };
    for copy in &copies {
        assert!(matches!(button(copy), RemovalAnswer::Shared));
    }
    assert_eq!((world.names("one").len(), world.names("two").len()), (1, 1));

    // Once nobody else counts on it, it may go.
    let there = CopyOutcome::AlreadyPresent;
    let there = owned(&[("one", there), ("two", there)]);
    assert_eq!(world.undone(&other.id, &[]), there);
    for copy in &copies {
        assert!(matches!(button(copy), RemovalAnswer::Done));
    }
    assert!(world.names("one").is_empty() && world.names("two").is_empty());
    assert!(world.incidents().is_empty());
}

#[test]
fn another_choice_leaves_a_file_that_a_sent_document_counts_on() {
    let mut world = World::new();
    let first = world.partly_deliver();
    let second = world.document();
    let confirm = Decisions {
        confirm_hold: true,
        ..Decisions::default()
    };
    world.route_with(&second, "both", confirm);
    let copy = world.store.copies(&first).unwrap()[0].id.clone();
    let remove = decisions(&[(&copy, CopyChoice::Remove)]);
    let routing = world.route_with(&first, "only-three", remove).routing;
    assert_eq!(routing.state, RoutingState::Done);
    assert_eq!(world.names("one"), [NAME]);
    assert_eq!(world.incidents(), [correction("one")]);
}

pub(super) fn confirmed() -> Decisions {
    Decisions {
        confirm_hold: true,
        ..Decisions::default()
    }
}

/// The copy of `second` was delivered on its own. Nothing tells whether the file that has the
/// name now is this one, so it stays.
#[test]
fn a_copy_that_was_delivered_and_taken_is_never_forgotten() {
    let mut world = World::with("consumer = \"takes\"", "", "");
    let second = world.partly_deliver();
    fs::remove_file(world.path("one").join(NAME)).unwrap();
    let first = world.document();
    let routing = world.route_with(&first, "both", confirmed()).routing.id;
    let incidents = world.incidents();
    let choices = [("one", CopyChoice::Remove), ("two", CopyChoice::Leave)];
    let outcomes = world.undone(&routing, &choices);
    assert_eq!(outcomes[0], ("one".to_owned(), CopyOutcome::Left));
    assert_eq!(world.copies(&second), [present("one")]);
    assert!(world.is_partly_delivered(&second));
    assert!(incidents.iter().all(|one| world.incidents().contains(one)));
    let done = world.route(&second, "both");
    assert_eq!(done.routing.state, RoutingState::Done);
    assert_eq!(done.lines[0].step, StepState::Skipped);
    assert_eq!(world.names("one"), [NAME], "delivered twice");
}

/// The copies of `first` were taken, and the files are those of `second`, which waits or is
/// discarded.
#[test]
fn the_only_file_of_a_document_that_is_not_sent_is_never_removed_for_another_one() {
    for is_discarded in [false, true] {
        let mut world = World::new();
        let (_, routing) = world.routed("both");
        for folder in ["one", "two"] {
            fs::remove_file(world.path(folder).join(NAME)).unwrap();
        }
        let second = world.document();
        world.files.plan(fail_publish("two", libc_eio()));
        world.route_with(&second, "both", confirmed());
        world.files.clear();
        assert_eq!(world.copies(&second), [present("one")]);
        let discard = is_discarded.then(|| {
            let answer = world.discard_with(&second, &[("one", CopyChoice::Leave)]);
            let DiscardAnswer::Discarded(id) = answer else {
                panic!("{answer:?}");
            };
            id
        });
        let remove = [("one", CopyChoice::Remove), ("two", CopyChoice::Remove)];
        let outcomes = world.undone(&routing, &remove);
        assert_eq!(outcomes[0], ("one".to_owned(), CopyOutcome::Left));
        assert_eq!(world.names("one"), [NAME]);
        if let Some(id) = discard {
            let answer = world
                .executor
                .desk()
                .return_document(&id, &PersonActor::local());
            assert_eq!(answer.unwrap(), ReturnAnswer::Returned);
        }
        let done = world.route_with(&second, "both", confirmed());
        assert_eq!(done.lines[0].step, StepState::Skipped);
        assert_eq!(world.names("one"), [NAME], "done without a copy");
    }
}

#[test]
fn a_document_that_came_back_from_a_discard_still_loses_its_own_copies() {
    let mut world = World::new();
    let document = world.partly_deliver();
    let answer = world.discard_with(&document, &[("one", CopyChoice::Leave)]);
    let DiscardAnswer::Discarded(id) = answer else {
        panic!("{answer:?}");
    };
    let desk = world.executor.desk();
    desk.return_document(&id, &PersonActor::local()).unwrap();
    let done = world.route(&document, "both");
    let remove = [("one", CopyChoice::Remove), ("two", CopyChoice::Remove)];
    let removed = owned(&[("one", CopyOutcome::Removed), ("two", CopyOutcome::Removed)]);
    assert_eq!(world.undone(&done.routing.id, &remove), removed);
    assert!(world.names("one").is_empty() && world.names("two").is_empty());
}

#[test]
fn a_plain_destination_that_does_not_answer_keeps_no_copy_of_another_one() {
    let mut world = World::new();
    let document = world.document();
    world.files.plan(fail_publish("three", libc_eio()));
    world.route(&document, "all");
    world.files.plan(|_, path| {
        let is_two = path.ends_with("two") || is_in(path, "two");
        is_two.then_some(Fault::Errno(5))
    });
    let copy = world.store.copies(&document).unwrap()[0].clone();
    assert_eq!(copy.destination_id, "one");
    let desk = world.executor.desk();
    let answer = desk.remove_copy(&document, &copy.id, &PersonActor::local());
    assert!(matches!(answer.unwrap(), RemovalAnswer::Done));
    assert!(world.names("one").is_empty());
    assert_eq!(world.copies(&document)[0].1, CopyState::Removed);
}

/// The removal of the file that a waiting document found at its destination does not answer:
/// the document is not done with that file, and gets its own copy once it is gone.
#[test]
fn no_routing_counts_on_a_file_that_is_being_removed() {
    for has_found_it in [true, false] {
        let mut world = World::new();
        let (_, routing) = world.routed("both");
        let second = world.document();
        if has_found_it {
            fs::remove_file(world.path("two").join(NAME)).unwrap();
            world.files.plan(fail_publish("two", libc_eio()));
            world.route_with(&second, "both", confirmed());
            world.files.clear();
            let found = ("one".to_owned(), CopyState::Present, true);
            assert_eq!(world.copies(&second), [found]);
        }
        let (release, held) = mpsc::channel::<()>();
        let files = folders::Hanging {
            fake: world.files.clone(),
            base: world.path("one"),
            held: Arc::new(Mutex::new(held)),
        };
        world.executor = Executor::with(world.store.clone(), Arc::new(files), TIMING).0;
        let remove = [("one", CopyChoice::Remove), ("two", CopyChoice::Leave)];
        world.undo(&routing, &remove);
        assert_eq!(world.names("one"), [NAME]);

        let (outcome, id) = world.choose(&second, "both", confirmed());
        if has_found_it {
            let going = NotStarted::CopyGoing(at("one"));
            assert_eq!(outcome, Outcome::NotStarted(going));
        } else {
            let failed = world.store.routing(&id).unwrap().unwrap().routing;
            assert_eq!(failed.state, RoutingState::Failed);
            assert_eq!(failed.reason_spot, Some(at("one")));
        }
        assert_eq!(world.state(&second), "queued");

        // The file goes from its name, and nobody runs the undo any more.
        drop(release);
        wait_until(|| world.executor.desk().health().abandoned == 0);
        assert!(!world.path("one").join(NAME).exists());
        let done = world.route_with(&second, "both", confirmed());
        assert_eq!(done.routing.state, RoutingState::Done);
        assert_eq!(done.lines[0].step, StepState::Published);
        assert_eq!(world.read(&format!("one/{NAME}")), CONTENT);
        // The removed file is deleted with the settling of its own copy.
        world.undone(&routing, &[("two", CopyChoice::Leave)]);
        assert_eq!(world.names("one"), [NAME], "done without a copy");
    }
}

#[test]
fn a_removal_does_not_begin_when_another_document_counts_on_the_file_since() {
    let mut world = World::new();
    let (first, _) = world.routed("both");
    let second = world.document();
    let copy = world.store.copies(&first).unwrap()[0].clone();
    let known = || world.store.removal_twins(&(&copy).into()).unwrap();
    let begin = |known: &[Twin]| world.store.begin_removal(&copy, "/nowhere", known).unwrap();
    let before = known();
    assert!(before.is_empty());
    world.executor.tick();
    let ticket = world.submit(&second, "both", confirmed());
    world.executor.tick();
    assert_eq!(ticket.outcome(), Some(Outcome::Ended));
    assert!(!begin(&before), "the file would go");
    // Also one that had found it, and is being sent by now.
    let database = raw(world.store.data_folder());
    let becomes = |state: &str| {
        let change = "UPDATE documents SET state = ?2 WHERE id = ?1";
        database.execute(change, [second.as_str(), state]).unwrap();
    };
    becomes("queued");
    let waiting = known();
    assert!(!waiting[0].is_counted_on);
    becomes("routing");
    assert!(!begin(&waiting));
    becomes("queued");
    assert!(begin(&waiting));
}

#[test]
fn a_document_of_the_same_name_with_other_content_shares_nothing() {
    let mut world = World::with(ALLOWED, ALLOWED, "");
    world.routed("both");
    // Both copies were taken, which Pointsman does not know.
    for folder in ["one", "two"] {
        fs::remove_file(world.path(folder).join(NAME)).unwrap();
    }
    let other = add_file(&world.store, NAME, b"another document");
    let routing = world.route(&other, "both").routing;
    let removed = owned(&[("one", CopyOutcome::Removed), ("two", CopyOutcome::Removed)]);
    assert_eq!(world.undone(&routing.id, &[]), removed);
}

#[test]
fn only_a_delivery_after_the_undo_makes_a_document_partly_delivered() {
    let mut world = World::new();
    let (document, routing) = world.routed("only-three");
    world.undone(&routing, &[("three", CopyChoice::Leave)]);
    let partial = |world: &World| {
        let document = world.queued(&document);
        let count = world.store.waiting().unwrap()["inbox"].partial;
        (document.partly_delivered, document.undone, count)
    };
    assert_eq!(partial(&world), (false, true, 0));

    // Attempts that deliver nothing change nothing: refused, then failed.
    fs::rename(world.path("two"), world.path("away")).unwrap();
    let refused = world.route(&document, "all").routing;
    assert_eq!(refused.state, RoutingState::Refused);
    assert_eq!(partial(&world), (false, true, 0));
    fs::rename(world.path("away"), world.path("two")).unwrap();
    world.files.plan(fail_publish("one", libc_eio()));
    let failed = world.route(&document, "all").routing;
    assert_eq!(failed.state, RoutingState::Failed);
    assert_eq!(partial(&world), (false, true, 0));
    let told = world.store.last_undone_routing(&document).unwrap().unwrap();
    assert_eq!(told.id, routing);

    world.files.plan(fail_publish("two", libc_eio()));
    world.route(&document, "all");
    assert_eq!(partial(&world), (true, false, 1));
}
