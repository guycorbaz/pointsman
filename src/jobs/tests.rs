use std::fs;
use std::os::unix::fs::{MetadataExt, PermissionsExt};
use std::panic::{AssertUnwindSafe, catch_unwind, resume_unwind};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::Ordering;
use std::time::Duration;

use rusqlite::types::FromSql;
use serde_json::{Value, json};
use tempfile::TempDir;
use tracing::subscriber::DefaultGuard;

use super::*;
use crate::auth::PersonActor;
use crate::intake::tests::{Fake, Log};
use crate::routing::{Executor, MoveAnswer};
use crate::store::tests::{add_document, add_duplicate, leave_queue, raw, shift_clock};
use crate::store::{Hold, IncidentKind, Return, SnapshotHistory, Source};

mod purge;

/// In every path and file name of these tests: no log may hold it.
const SECRET: &str = "SECRET";
const GIB: u64 = 1024 * 1024 * 1024;

const STEPS: [Step; 9] = [
    Step::CreateFolder,
    Step::CopyDatabase,
    Step::LinkDocument,
    Step::Check,
    Step::Sync,
    Step::RemovePrevious,
    Step::MoveFormer,
    Step::MoveNew,
    Step::SyncNames,
];

/// The time, and for how long the process runs.
#[derive(Clone)]
struct TestClock(Arc<Mutex<Look>>);

impl TestClock {
    fn new(clock: Timestamp) -> Self {
        let running = Duration::ZERO;
        Self(Arc::new(Mutex::new(Look { clock, running })))
    }

    /// Sets the clock, as somebody may do at any moment.
    fn set(&self, clock: Timestamp) {
        self.0.lock().unwrap().clock = clock;
    }

    /// Lets time pass.
    fn pass(&self, time: Duration) {
        let mut look = self.0.lock().unwrap();
        look.clock += time;
        look.running += time;
    }
}

type Plan = Arc<Mutex<Box<dyn Fn(Step) -> io::Result<()> + Send>>>;

/// An install with the queue `inbox` and a clock of its own, in Zurich. When it ends,
/// it checks that its log holds no name and no path.
struct World {
    root: TempDir,
    store: Arc<Store>,
    files: Fake,
    clock: TestClock,
    plan: Plan,
    executor: Executor,
    jobs: Jobs,
    log: Log,
    _guard: DefaultGuard,
}

impl Drop for World {
    fn drop(&mut self) {
        shift_clock(SignedDuration::ZERO);
        if !std::thread::panicking() {
            let log = self.log.text();
            assert!(!log.contains(SECRET), "{log}");
        }
    }
}

impl World {
    /// Without configuration.
    fn empty(now: &str) -> Self {
        let (log, guard) = Log::capture();
        let root = tempfile::Builder::new().prefix(SECRET).tempdir().unwrap();
        let data = root.path().join("data");
        fs::create_dir(&data).unwrap();
        let store = Arc::new(Store::open(&data).unwrap());
        fs::create_dir(store.documents_folder()).unwrap();
        let files = Fake::with_free_space(100 * GIB);
        let clock = TestClock::new(now.parse().unwrap());
        let plan: Plan = Arc::new(Mutex::new(Box::new(|_| Ok(()))));
        let executor = Executor::new(store.clone()).0;
        Self {
            jobs: jobs(&store, &files, &clock, &plan, &executor),
            executor,
            root,
            store,
            files,
            clock,
            plan,
            log,
            _guard: guard,
        }
    }

    fn new(now: &str) -> Self {
        let world = Self::empty(now);
        world.activate("");
        world
    }

    /// With a snapshot written at the start, at noon, of one document.
    fn with_snapshot() -> Self {
        let mut world = Self::new("2026-12-13T11:00:00Z");
        world.add("first");
        world.tick();
        assert_eq!(world.kinds(), ["snapshot.written"]);
        world
    }

    fn activate(&self, snapshot: &str) {
        let text =
            format!("schema = 1\n{snapshot}\n[[queue]]\nid = \"inbox\"\nlabel = \"Inbox\"\n");
        self.store
            .activate_revision(&text, Source::Import, None, &PersonActor::local().into())
            .unwrap();
    }

    fn add(&self, content: &str) -> String {
        add_document(&self.store, &format!("{SECRET}.pdf"), content.as_bytes())
    }

    fn tick(&mut self) {
        self.jobs.tick();
    }

    fn at(&mut self, time: &str) {
        self.clock.set(time.parse().unwrap());
        self.tick();
    }

    /// Runs something before each step of the next snapshots.
    fn before(&self, hook: impl Fn(Step) -> io::Result<()> + Send + 'static) {
        *self.plan.lock().unwrap() = Box::new(hook);
    }

    fn repair(&self) {
        self.before(|_| Ok(()));
    }

    /// Ticks until a hook stops the process.
    fn stop(&mut self, time: &str) {
        let result = catch_unwind(AssertUnwindSafe(|| self.at(time)));
        assert!(result.is_err(), "not stopped");
        // The plan was locked when its hook panicked.
        self.plan = Arc::new(Mutex::new(Box::new(|_| Ok(()))));
    }

    /// Starts the process as `main` does.
    fn restart(&mut self) -> Option<u64> {
        self.store = Arc::new(Store::open(&self.data()).unwrap());
        let held = self.store.hold_after_restore().unwrap();
        self.executor = Executor::new(self.store.clone()).0;
        self.executor.recover().unwrap();
        self.jobs = jobs(
            &self.store,
            &self.files,
            &self.clock,
            &self.plan,
            &self.executor,
        );
        held
    }

    /// Replaces the data folder by the snapshot in it, as the documentation says.
    fn restore(&mut self) -> Option<u64> {
        let old = self.root.path().join("old");
        fs::rename(self.data(), &old).unwrap();
        fs::create_dir_all(self.data().join("documents")).unwrap();
        let snapshot = old.join("snapshot");
        for folder in [Path::new(""), Path::new("documents")] {
            for entry in fs::read_dir(snapshot.join(folder)).unwrap() {
                let entry = entry.unwrap();
                if entry.file_type().unwrap().is_file() {
                    let target = self.data().join(folder).join(entry.file_name());
                    fs::copy(entry.path(), target).unwrap();
                }
            }
        }
        self.restart()
    }

    fn data(&self) -> PathBuf {
        self.root.path().join("data")
    }

    fn exists(&self, name: &str) -> bool {
        self.data().join(name).exists()
    }

    /// The contents of the documents in a snapshot, each checked to be the one its
    /// database tells.
    fn contents(&self, snapshot: &str) -> Vec<String> {
        let folder = self.data().join(snapshot);
        crate::store::check_copy(&folder.join("pointsman.db")).unwrap();
        assert_eq!(names(&folder), ["documents", "pointsman.db"]);
        let rows: Vec<(String, u64)> = raw(&folder)
            .prepare("SELECT id, size FROM documents ORDER BY id")
            .unwrap()
            .query_map([], |row| Ok((row.get(0)?, row.get::<_, i64>(1)? as u64)))
            .unwrap()
            .collect::<Result<_, _>>()
            .unwrap();
        let files = names(&folder.join("documents"));
        let ids: Vec<_> = rows.iter().map(|(id, _)| id.clone()).collect();
        assert_eq!(files, ids);
        rows.iter()
            .map(|(id, size)| {
                let content = fs::read_to_string(folder.join("documents").join(id)).unwrap();
                assert_eq!(content.len() as u64, *size);
                content
            })
            .collect()
    }

    fn query<T: FromSql>(&self, sql: &str) -> Vec<T> {
        raw(&self.data())
            .prepare(sql)
            .unwrap()
            .query_map([], |row| row.get(0))
            .unwrap()
            .collect::<Result<_, _>>()
            .unwrap()
    }

    /// The kinds of the events about snapshots.
    fn kinds(&self) -> Vec<String> {
        self.query(
            "SELECT kind FROM journal_events WHERE kind LIKE 'snapshot.%'
             AND actor_kind = 'system' AND actor_id = 'jobs' ORDER BY id",
        )
    }

    fn events(&self, kind: &str) -> Vec<Value> {
        let sql = format!("SELECT data FROM journal_events WHERE kind = '{kind}' ORDER BY id");
        self.query::<String>(&sql)
            .iter()
            .map(|data| serde_json::from_str(data).unwrap())
            .collect()
    }

    fn history(&self) -> SnapshotHistory {
        self.store.snapshot_history().unwrap()
    }

    fn states(&self) -> Vec<String> {
        self.query("SELECT state || ' ' || ifnull(held_reason, '') FROM documents ORDER BY id")
    }
}

fn jobs(
    store: &Arc<Store>,
    files: &Fake,
    clock: &TestClock,
    plan: &Plan,
    executor: &Executor,
) -> Jobs {
    let monitor = Monitor::new(store.data_folder().to_owned(), files.clone());
    let (clock, plan) = (clock.clone(), plan.clone());
    Jobs::with(
        (store.clone(), executor.desk()),
        monitor,
        Box::new(move || *clock.0.lock().unwrap()),
        zurich(),
        Box::new(move |step| plan.lock().unwrap()(step)),
    )
    .unwrap()
}

fn zurich() -> TimeZone {
    TimeZone::get("Europe/Zurich").unwrap()
}

fn names(folder: &Path) -> Vec<String> {
    let mut names: Vec<_> = fs::read_dir(folder)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .collect();
    names.sort();
    names
}

#[test]
fn each_night_a_snapshot_takes_the_place_of_the_former_one() {
    let mut world = World::with_snapshot();
    let second = world.add("second");
    add_duplicate(&world.store, "a", b"again", &second);

    // 02:30 in Zurich.
    world.at("2026-12-14T01:29:59Z");
    assert_eq!(world.kinds().len(), 1);
    world.at("2026-12-14T01:30:00Z");
    assert_eq!(world.kinds().len(), 2);
    for time in ["2026-12-14T01:30:01Z", "2026-12-14T23:00:00Z"] {
        world.at(time);
        assert_eq!(world.kinds().len(), 2, "{time}");
    }

    assert_eq!(world.contents("snapshot"), ["first", "second", "again"]);
    assert_eq!(world.contents("snapshot.previous"), ["first"]);
    assert!(!world.exists("snapshot.new"));
    assert_eq!(
        world.events("snapshot.written")[1],
        json!({"documents": 3, "seconds": 0})
    );
    let mark: String = raw(&world.data().join("snapshot"))
        .query_row(
            "SELECT value FROM meta WHERE key = 'restored_mark'",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(mark, "2026-12-14T01:30:00.000Z");
    assert_eq!(world.query::<i64>("SELECT COUNT(*) FROM meta"), [0]);

    world.at("2026-12-15T01:30:00Z");
    assert_eq!(world.contents("snapshot.previous").len(), 3);
    assert_eq!(world.kinds().len(), 3);
}

#[test]
fn the_time_is_the_one_of_the_active_revision() {
    let mut world = World::with_snapshot();
    world.activate("snapshot.at = \"13:00\"");
    world.at("2026-12-13T11:59:00Z");
    assert_eq!(world.kinds().len(), 1);
    world.at("2026-12-13T12:00:00Z");
    assert_eq!(world.kinds().len(), 2);
    // Already past: from tomorrow on.
    world.activate("snapshot.at = \"12:30\"");
    world.at("2026-12-13T12:01:00Z");
    assert_eq!(world.kinds().len(), 2);
    world.activate("snapshot.at = \"13:05\"");
    world.at("2026-12-13T12:05:00Z");
    assert_eq!(world.kinds().len(), 3);
    world.activate("snapshot.at = \"12:30\"");
    world.at("2026-12-14T11:30:00Z");
    assert_eq!(world.kinds().len(), 4);
}

#[test]
fn a_time_that_the_clocks_skip_or_repeat_counts_once() {
    for (day, times) in [
        // 02:00 becomes 03:00: half past two is at 03:30.
        (
            "2027-03-28",
            [("00:59", 0), ("01:29", 0), ("01:30", 1), ("02:30", 1)],
        ),
        // 03:00 becomes 02:00: half past two is at 00:30 and 01:30 UTC.
        (
            "2027-10-31",
            [("00:29", 0), ("00:30", 1), ("01:30", 1), ("02:30", 1)],
        ),
    ] {
        let mut world = World::new(&format!("{day}T00:00:00Z"));
        world.tick();
        let before = world.kinds().len();
        for (time, written) in times {
            world.at(&format!("{day}T{time}:00Z"));
            assert_eq!(world.kinds().len() - before, written, "{day} {time}");
        }
    }
}

#[test]
fn a_clock_that_goes_back_repeats_nothing() {
    let mut world = World::with_snapshot();
    world.at("2026-12-14T01:30:00Z");
    for time in ["2026-12-14T01:29:58Z", "2026-12-14T01:30:01Z"] {
        world.at(time);
        assert_eq!(world.kinds().len(), 2, "{time}");
    }
    // It was far ahead.
    world.at("2027-02-01T00:00:00Z");
    assert_eq!(world.kinds().len(), 3);
    world.at("2026-12-14T12:00:00Z");
    world.at("2026-12-15T01:30:00Z");
    assert_eq!(world.kinds().len(), 4);
}

#[test]
fn a_start_writes_only_a_missing_or_old_snapshot() {
    for (restart, written) in [
        ("2026-12-13T12:00:00Z", 1),
        ("2026-12-14T23:00:00Z", 1),
        ("2026-12-14T23:00:01Z", 2),
    ] {
        let mut world = World::with_snapshot();
        assert_eq!(world.restart(), None);
        world.at(restart);
        world.tick();
        assert_eq!(world.kinds().len(), written, "{restart}");
    }

    let mut world = World::with_snapshot();
    fs::remove_dir_all(world.data().join("snapshot")).unwrap();
    world.restart();
    world.tick();
    assert_eq!(world.contents("snapshot"), ["first"]);
}

#[test]
fn without_configuration_or_turned_off_nothing_is_written() {
    let mut world = World::empty("2026-12-13T11:00:00Z");
    world.tick();
    world.at("2026-12-14T01:30:00Z");
    world.activate("snapshot.enabled = false");
    world.at("2026-12-14T11:00:00Z");
    world.at("2026-12-15T01:30:00Z");
    assert!(world.kinds().is_empty());
    assert!(!world.exists("snapshot"));

    world.activate("");
    world.at("2026-12-15T12:00:00Z");
    assert_eq!(world.kinds(), ["snapshot.written"]);
}

#[test]
fn with_an_invalid_configuration_the_defaults_apply() {
    let mut world = World::with_snapshot();
    raw(&world.data())
        .execute(
            "UPDATE config_revisions SET toml = 'schema = 1\ntypo = 1\nsnapshot.enabled = false'",
            [],
        )
        .unwrap();
    world.restart();
    world.tick();
    world.at("2026-12-14T01:30:00Z");
    assert_eq!(world.kinds().len(), 2);
}

#[test]
fn a_document_taken_meanwhile_leaves_the_snapshot_consistent() {
    for step in STEPS {
        let mut world = World::with_snapshot();
        let store = world.store.clone();
        // This would wait for ever if the snapshot held the database.
        world.before(move |now| {
            if now == step {
                add_document(&store, "a", b"meanwhile");
            }
            Ok(())
        });
        world.at("2026-12-14T01:30:00Z");
        assert_eq!(world.kinds().len(), 2, "{step:?}");
        let contents = world.contents("snapshot");
        let before_copy = matches!(step, Step::CreateFolder | Step::CopyDatabase);
        assert_eq!(contents.len(), 1 + usize::from(before_copy), "{step:?}");
    }
}

#[test]
fn a_failure_at_any_step_leaves_a_complete_snapshot() {
    for step in STEPS {
        let mut world = World::with_snapshot();
        world.add("second");
        world.before(move |now| {
            if now == step {
                return Err(io::ErrorKind::PermissionDenied.into());
            }
            Ok(())
        });
        world.at("2026-12-14T01:30:00Z");
        assert_eq!(world.kinds(), ["snapshot.written", "snapshot.failed"]);
        assert_eq!(
            world.events("snapshot.failed"),
            [json!({"reason": "io_error"})]
        );
        // Only the last step fails with the new one in place.
        let documents = if step == Step::SyncNames { 2 } else { 1 };
        assert_eq!(world.contents("snapshot").len(), documents, "{step:?}");
        assert!(!world.exists("snapshot.new"), "{step:?}");

        // Known after a restart too, until the next success.
        world.restart();
        world.at("2026-12-14T12:00:00Z");
        let history = world.history();
        assert_eq!(history.failure, Some(SnapshotFailure::IoError));
        assert_eq!(history.last_ok, "2026-12-13T11:00:00Z".parse().ok());
        world.repair();
        world.at("2026-12-15T01:30:00Z");
        assert_eq!(world.history().failure, None);
        assert_eq!(world.contents("snapshot").len(), 2);
    }
}

#[test]
fn a_stop_at_any_step_leaves_a_complete_snapshot() {
    for step in STEPS {
        let mut world = World::with_snapshot();
        world.at("2026-12-14T01:30:00Z");
        world.add("second");
        world.before(move |now| {
            if now == step {
                // A panic without its message.
                resume_unwind(Box::new("stop"));
            }
            Ok(())
        });
        world.stop("2026-12-15T01:30:00Z");
        let documents = if world.exists("snapshot") {
            world.contents("snapshot").len()
        } else {
            world.contents("snapshot.previous").len()
        };
        assert_eq!(documents, if step == Step::SyncNames { 2 } else { 1 });

        world.restart();
        assert_eq!(world.contents("snapshot").len(), documents, "{step:?}");
        assert!(!world.exists("snapshot.new"), "{step:?}");
        world.at("2026-12-16T01:30:00Z");
        world.at("2026-12-17T01:30:00Z");
        assert_eq!(world.contents("snapshot").len(), 2, "{step:?}");
        assert_eq!(world.contents("snapshot.previous").len(), 2, "{step:?}");
    }
}

#[test]
fn a_panic_is_reported_as_a_failure() {
    let mut world = World::with_snapshot();
    // Between the two renames, when nothing is in place.
    world.before(|step| match step {
        Step::MoveNew => resume_unwind(Box::new("stop")),
        _ => Ok(()),
    });
    world.stop("2026-12-14T01:30:00Z");
    assert!(!world.exists("snapshot"));
    world.jobs.reset();
    assert_eq!(world.contents("snapshot"), ["first"]);
    assert!(!world.exists("snapshot.new"));
    world.tick();
    assert_eq!(
        world.events("snapshot.failed"),
        [json!({"reason": "other"})]
    );
}

#[test]
fn a_process_that_stops_gives_up_without_reporting_a_failure() {
    let mut world = World::with_snapshot();
    world.jobs.stopping().store(true, Ordering::Relaxed);
    world.at("2026-12-14T01:30:00Z");
    assert_eq!(world.kinds(), ["snapshot.written"]);
    assert_eq!(world.contents("snapshot"), ["first"]);
    assert!(!world.exists("snapshot.new"));
}

#[test]
fn a_folder_that_cannot_be_written_is_a_failure() {
    let mut world = World::with_snapshot();
    let set_mode = |mode| {
        fs::set_permissions(world.data(), fs::Permissions::from_mode(mode)).unwrap();
    };
    set_mode(0o555);
    world.at("2026-12-14T01:30:00Z");
    fs::set_permissions(world.data(), fs::Permissions::from_mode(0o755)).unwrap();
    assert_eq!(
        world.events("snapshot.failed"),
        [json!({"reason": "io_error"})]
    );
    assert_eq!(world.contents("snapshot"), ["first"]);
}

#[test]
fn a_missing_or_changed_document_file_is_a_failure() {
    for damage in [
        (|path| fs::remove_file(path).unwrap()) as fn(&Path),
        |path| {
            // Another file: a changed one would change in the former snapshot too.
            fs::remove_file(path).unwrap();
            fs::write(path, "cut").unwrap();
        },
        |path| {
            fs::remove_file(path).unwrap();
            fs::create_dir(path).unwrap();
        },
    ] {
        let mut world = World::with_snapshot();
        let id = world.add("second");
        damage(&world.store.documents_folder().join(&id));
        world.at("2026-12-14T01:30:00Z");
        assert_eq!(
            world.events("snapshot.failed"),
            [json!({"reason": "document_missing"})]
        );
        assert_eq!(world.contents("snapshot"), ["first"]);
        assert!(!world.exists("snapshot.new"));
    }
}

#[test]
fn a_damaged_copy_of_the_database_is_a_failure() {
    let mut world = World::with_snapshot();
    let copy = world.data().join("snapshot.new").join("pointsman.db");
    world.before(move |step| {
        if step == Step::Check {
            let mut bytes = fs::read(&copy)?;
            let end = bytes.len();
            bytes[4096..end].fill(0x55);
            fs::write(&copy, bytes)?;
        }
        Ok(())
    });
    world.at("2026-12-14T01:30:00Z");
    assert_eq!(
        world.events("snapshot.failed"),
        [json!({"reason": "other"})]
    );
    assert_eq!(world.contents("snapshot"), ["first"]);
}

#[test]
fn low_space_skips_the_snapshot() {
    let mut world = World::with_snapshot();
    world.files.set_free_space(GIB - 1);
    world.at("2026-12-14T01:30:00Z");
    assert_eq!(
        world.events("snapshot.failed"),
        [json!({"reason": "low_space"})]
    );
    assert_eq!(world.contents("snapshot"), ["first"]);
    world.files.set_free_space(GIB);
    world.at("2026-12-15T01:30:00Z");
    assert_eq!(world.history().failure, None);
}

#[test]
fn a_failed_snapshot_has_one_incident_until_one_succeeds_or_they_are_turned_off() {
    let mut world = World::with_snapshot();
    let kinds = |world: &World| -> Vec<IncidentKind> {
        let incidents = world.store.open_incidents().unwrap().into_iter();
        incidents
            .map(|incident| {
                assert!(incident.document.is_none() && incident.routing_id.is_none());
                incident.kind
            })
            .collect()
    };
    let failed = [IncidentKind::SnapshotFailed];
    world.files.set_free_space(GIB - 1);
    for day in 14..16 {
        world.at(&format!("2026-12-{day}T01:30:00Z"));
        assert_eq!(kinds(&world), failed);
    }
    assert_eq!(world.events("snapshot.failed").len(), 2);
    assert_eq!(world.events("incident.opened").len(), 1);
    world.files.set_free_space(GIB);
    world.at("2026-12-16T01:30:00Z");
    assert!(kinds(&world).is_empty());
    let resolved = &world.events("incident.resolved")[0];
    assert_eq!(resolved["kind"], "snapshot_failed");
    assert_eq!(resolved["answer"], Value::Null);

    world.files.set_free_space(GIB - 1);
    world.at("2026-12-17T01:30:00Z");
    // A change that leaves them on changes nothing.
    world.activate("snapshot.at = \"03:00\"");
    assert_eq!(kinds(&world), failed);
    world.activate("snapshot.enabled = false");
    assert!(kinds(&world).is_empty());
    let closed_by = world.query::<String>(
        "SELECT actor_id FROM journal_events WHERE kind = 'incident.resolved' ORDER BY id",
    );
    assert_eq!(closed_by, ["jobs", "local"]);

    // One that ends after they were turned off: nothing would ever close its incident.
    let outcome = SnapshotOutcome::Failed(SnapshotFailure::Other);
    let at = "2026-12-17T02:00:00Z".parse().unwrap();
    world.store.record_snapshot(outcome, at).unwrap();
    assert!(kinds(&world).is_empty());
    assert_eq!(world.events("snapshot.failed").len(), 4);
}

#[test]
fn a_start_removes_what_is_unfinished_and_puts_the_previous_snapshot_back() {
    let mut world = World::with_snapshot();
    let folder = |name| world.data().join(name);
    fs::create_dir_all(folder("snapshot.new/documents")).unwrap();
    fs::write(folder("snapshot.new/pointsman.db"), "x").unwrap();
    fs::rename(folder("snapshot"), folder("snapshot.previous")).unwrap();
    // Made by hand, or left by a backup program.
    fs::create_dir(folder("snapshot")).unwrap();
    world.activate("snapshot.enabled = false");
    world.restart();
    assert!(!world.exists("snapshot.new") && !world.exists("snapshot.previous"));
    assert_eq!(world.contents("snapshot"), ["first"]);
}

#[test]
fn the_document_files_stay_as_they_are() {
    let mut world = World::with_snapshot();
    let state = |world: &World| -> Vec<_> {
        let folder = world.store.documents_folder();
        names(&folder)
            .into_iter()
            .map(|name| {
                let metadata = fs::metadata(folder.join(&name)).unwrap();
                let (inode, mode) = (metadata.ino(), metadata.mode());
                (name, inode, mode, metadata.modified().unwrap())
            })
            .collect()
    };
    let before = state(&world);
    for day in 14..18 {
        world.at(&format!("2026-12-{day}T01:30:00Z"));
    }
    world.restart();
    assert_eq!(world.kinds().len(), 5);
    assert_eq!(state(&world), before);
}

#[test]
fn an_outcome_that_could_not_be_recorded_is_recorded_later() {
    let mut world = World::with_snapshot();
    let database = raw(&world.data());
    database
        .execute_batch(
            "CREATE TRIGGER broken BEFORE INSERT ON journal_events
             BEGIN SELECT RAISE(ABORT, 'broken'); END",
        )
        .unwrap();
    world.files.set_free_space(0);
    world.at("2026-12-14T01:30:00Z");
    world.at("2026-12-14T01:30:01Z");
    assert_eq!(world.history().failure, None);
    database.execute_batch("DROP TRIGGER broken").unwrap();
    world.at("2026-12-14T01:31:00Z");
    assert_eq!(world.history().failure, Some(SnapshotFailure::LowSpace));
    let at = world.query::<String>("SELECT at FROM journal_events WHERE kind = 'snapshot.failed'");
    assert_eq!(at, ["2026-12-14T01:30:00.000Z"]);
}

#[test]
fn snapshot_restore_holds_unrouted() {
    let mut world = World::new("2026-12-13T01:30:00Z");
    let routed_before = world.add("routed before");
    leave_queue(&world.data(), &routed_before);
    let routed_after = world.add("routed after");
    let waiting = world.add("waiting");
    let duplicate = add_duplicate(&world.store, "a", b"waiting", &waiting);
    world.tick();
    leave_queue(&world.data(), &routed_after);
    world.add("taken after");

    assert_eq!(world.restore(), Some(2));
    assert_eq!(
        world.states(),
        [
            "routed ",
            "held restored",
            "held restored",
            "held duplicate"
        ]
    );
    let documents = world.store.documents("inbox").unwrap();
    for (document, id) in documents.iter().zip([&routed_after, &waiting, &duplicate]) {
        assert_eq!(&document.id, id);
        match &document.hold {
            Some(Hold::Restored { snapshot_at }) => {
                assert_ne!(id, &duplicate);
                assert_eq!(snapshot_at, "2026-12-13T01:30:00.000Z");
            }
            Some(Hold::Duplicate(earlier)) => {
                assert_eq!((id, &earlier.earlier_id), (&duplicate, &waiting));
            }
            other => panic!("{other:?}"),
        }
    }
    let queue = &world.store.waiting().unwrap()["inbox"];
    assert_eq!((queue.count, queue.held, queue.restored), (3, 3, 2));
    assert_eq!(
        world.events("system.restored"),
        [json!({"snapshot_at": "2026-12-13T01:30:00.000Z", "held": 2})]
    );
    let held: Vec<String> = world.query(
        "SELECT document_id FROM journal_events WHERE kind = 'document.held'
         AND actor_kind = 'system' AND actor_id = 'startup'
         AND data = '{\"reason\":\"restored\"}' ORDER BY id",
    );
    assert_eq!(held, [routed_after, waiting]);
    assert_eq!(world.query::<i64>("SELECT COUNT(*) FROM meta"), [0]);

    // Nothing more on the next start, nor for what comes later.
    world.add("new");
    let (states, kinds) = (world.states(), "system.restored");
    assert_eq!(world.restart(), None);
    assert_eq!(world.states(), states);
    assert_eq!(world.events(kinds).len(), 1);
    // The restored folder has no snapshot, whatever its journal says.
    world.tick();
    assert_eq!(world.contents("snapshot").len(), 5);
}

#[test]
fn a_normal_restart_holds_nothing() {
    let mut world = World::with_snapshot();
    assert_eq!(world.restart(), None);
    assert_eq!(world.states(), ["queued "]);
    assert!(world.events("system.restored").is_empty());
}

#[test]
fn a_second_restore_keeps_the_time_of_the_first_for_its_documents() {
    let mut world = World::with_snapshot();
    assert_eq!(world.restore(), Some(1));
    let later = world.add("later");
    world.at("2026-12-14T01:30:00Z");
    fs::remove_dir_all(world.root.path().join("old")).unwrap();
    assert_eq!(world.restore(), Some(1));
    let times: Vec<_> = world
        .store
        .documents("inbox")
        .unwrap()
        .into_iter()
        .map(|document| (document.id == later, document.hold))
        .collect();
    let restored = |snapshot_at: &str| {
        Some(Hold::Restored {
            snapshot_at: snapshot_at.to_owned(),
        })
    };
    assert_eq!(
        times,
        [
            (false, restored("2026-12-13T11:00:00.000Z")),
            (true, restored("2026-12-14T01:30:00.000Z")),
        ]
    );
}

#[test]
fn a_discarded_document_is_still_discarded_after_a_restore() {
    let mut world = World::with_snapshot();
    let discarded = world.add("discarded");
    let person = PersonActor::local();
    let discard = world
        .store
        .discard_document(&discarded, &Default::default(), &[], &person)
        .unwrap()
        .unwrap();
    world.at("2026-12-14T01:30:00Z");
    assert_eq!(world.restore(), Some(1));
    assert_eq!(world.states(), ["held restored", "discarded "]);
    let file = world.store.documents_folder().join(&discarded);
    assert_eq!(fs::read(file).unwrap(), b"discarded");
    let back = world.store.return_document(&discard, "inbox", 1, &person);
    assert_eq!(back.unwrap(), Return::Done);
    // It may have been returned and routed since the snapshot.
    assert_eq!(world.states(), ["held restored", "held restored"]);
    let expected = Hold::Restored {
        snapshot_at: "2026-12-14T01:30:00.000Z".to_owned(),
    };
    let hold = |world: &World| world.store.documents("inbox").unwrap().remove(1).hold;
    assert_eq!(hold(&world), Some(expected.clone()));
    // Discarded and returned again, it keeps the hold that it has.
    let again = world
        .store
        .discard_document(&discarded, &Default::default(), &[], &person)
        .unwrap()
        .unwrap();
    let back = world.store.return_document(&again, "inbox", 1, &person);
    assert_eq!(back.unwrap(), Return::Done);
    assert_eq!(hold(&world), Some(expected));
}

#[test]
fn a_moved_document_is_still_in_its_queue_after_a_restore() {
    let mut world = World::new("2026-12-13T11:00:00Z");
    world.activate(
        "[[entry]]
id = \"open-mail\"
queue = \"inbox\"
label = \"It is mail\"
description = \"Opens the mail\"
opens = \"mail\"
[[queue]]
id = \"mail\"
label = \"Mail\"",
    );
    let document = world.add("moved");
    let person = PersonActor::local();
    let moved = world
        .executor
        .desk()
        .move_document(&document, "open-mail", &person);
    assert_eq!(moved.unwrap(), MoveAnswer::Moved);
    let way = world.store.way_back(&document).unwrap().unwrap();
    world.tick();
    assert!(world.kinds().contains(&"snapshot.written".to_owned()));
    assert_eq!(world.restore(), Some(1));
    assert_eq!(world.states(), ["held restored"]);
    let documents = world.store.documents("mail").unwrap();
    assert_eq!(documents.len(), 1);
    assert_eq!(world.store.way_back(&document).unwrap(), Some(way.clone()));
    let back = world.executor.desk().send_back(&document, &way.id, &person);
    assert_eq!(back.unwrap(), MoveAnswer::Moved);
    assert_eq!(world.store.documents("inbox").unwrap().len(), 1);
}

#[test]
fn a_document_held_by_its_return_names_the_last_snapshot() {
    let mut world = World::with_snapshot();
    assert_eq!(world.restore(), Some(1));
    // Released from the hold of the first restore, then discarded before the second.
    let id: String = world.query("SELECT id FROM documents").remove(0);
    raw(&world.data())
        .execute(
            "UPDATE documents SET state = 'queued', held_reason = NULL",
            [],
        )
        .unwrap();
    let person = PersonActor::local();
    let discard = world
        .store
        .discard_document(&id, &Default::default(), &[], &person)
        .unwrap()
        .unwrap();
    world.at("2026-12-14T01:30:00Z");
    fs::remove_dir_all(world.root.path().join("old")).unwrap();
    assert_eq!(world.restore(), Some(0));
    let back = world.store.return_document(&discard, "inbox", 1, &person);
    assert_eq!(back.unwrap(), Return::Done);
    let expected = Hold::Restored {
        snapshot_at: "2026-12-14T01:30:00.000Z".to_owned(),
    };
    let hold = world.store.documents("inbox").unwrap().remove(0).hold;
    assert_eq!(hold, Some(expected));
}

#[test]
fn a_hold_that_fails_changes_nothing_and_is_done_by_the_next_start() {
    let mut world = World::with_snapshot();
    world.add("second");
    world.at("2026-12-14T01:30:00Z");
    let copy = world.data().join("snapshot");
    raw(&copy)
        .execute_batch(
            "CREATE TRIGGER broken BEFORE INSERT ON journal_events WHEN NEW.kind = 'system.restored'
             BEGIN SELECT RAISE(ABORT, 'broken'); END",
        )
        .unwrap();
    let store = Store::open(&copy).unwrap();
    assert!(store.hold_after_restore().is_err());
    let held = |sql| -> i64 { raw(&copy).query_row(sql, [], |row| row.get(0)).unwrap() };
    let events = "SELECT COUNT(*) FROM journal_events WHERE kind = 'document.held'";
    assert_eq!(held(events), 0);
    assert_eq!(
        held("SELECT COUNT(*) FROM documents WHERE state = 'held'"),
        0
    );
    raw(&copy).execute_batch("DROP TRIGGER broken").unwrap();
    // As the repair command does: it opens the database, and leaves the mark.
    let text = "schema = 1\nstore.min_free_mb = 200\n[[queue]]\nid = \"inbox\"\nlabel = \"I\"\n";
    store
        .activate_revision(text, Source::Cli, None, &crate::auth::ConfigActor::cli())
        .unwrap();
    drop(store);
    let store = Store::open(&copy).unwrap();
    assert_eq!(store.hold_after_restore().unwrap(), Some(2));
    assert_eq!(held(events), 2);
}
