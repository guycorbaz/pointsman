use std::ffi::OsStr;
use std::fs::{File, Permissions};
use std::io::Write;
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::PermissionsExt;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::Mutex;
use std::thread;

use rusqlite::types::FromSql;
use serde_json::{Value, json};
use tempfile::TempDir;
use tracing::subscriber::DefaultGuard;

use super::*;
use crate::auth::{ConfigActor, PersonActor};
use crate::store::tests::raw;
use crate::store::{Rule, Source};
use crate::task::Task;

/// In every path and file name of these tests: no log may hold it.
const SECRET: &str = "SECRET";
const QUIET: u64 = 10;
const GIB: u64 = 1024 * MIB;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Step {
    List,
    SourceFingerprint,
    Copy,
    ReadBack,
    Place,
    Unchanged,
    Delete,
}

type Hook = Arc<dyn Fn(&Path) -> io::Result<()> + Send + Sync>;

/// The real file operations, with a hook before each and a free space of its own.
#[derive(Clone)]
pub struct Fake(Arc<Mutex<Plan>>);

struct Plan {
    free: u64,
    hooks: HashMap<Step, Hook>,
    calls: HashMap<Step, u32>,
}

impl Fake {
    pub fn with_free_space(free: u64) -> Self {
        Self(Arc::new(Mutex::new(Plan {
            free,
            hooks: HashMap::new(),
            calls: HashMap::new(),
        })))
    }

    pub fn set_free_space(&self, free: u64) {
        self.0.lock().unwrap().free = free;
    }

    fn before(&self, step: Step, hook: impl Fn(&Path) -> io::Result<()> + Send + Sync + 'static) {
        self.0.lock().unwrap().hooks.insert(step, Arc::new(hook));
    }

    fn repair(&self) {
        self.0.lock().unwrap().hooks.clear();
    }

    fn calls(&self, step: Step) -> u32 {
        self.0
            .lock()
            .unwrap()
            .calls
            .get(&step)
            .copied()
            .unwrap_or(0)
    }

    fn run(&self, step: Step, path: &Path) -> io::Result<()> {
        let hook = {
            let mut plan = self.0.lock().unwrap();
            *plan.calls.entry(step).or_default() += 1;
            plan.hooks.get(&step).cloned()
        };
        hook.map_or(Ok(()), |hook| hook(path))
    }
}

impl Files for Fake {
    fn list(&self, folder: &Path) -> io::Result<Vec<Found>> {
        self.run(Step::List, folder)?;
        System.list(folder)
    }

    fn free_space(&self, _: &Path) -> io::Result<u64> {
        Ok(self.0.lock().unwrap().free)
    }

    fn is_unchanged(&self, source: &Path, expected: Identity) -> io::Result<bool> {
        self.run(Step::Unchanged, source)?;
        System.is_unchanged(source, expected)
    }

    fn source_fingerprint(&self, source: &Path, expected: Identity) -> io::Result<Option<String>> {
        self.run(Step::SourceFingerprint, source)?;
        System.source_fingerprint(source, expected)
    }

    fn copy(
        &self,
        source: &Path,
        expected: Identity,
        target: &Path,
    ) -> Result<Option<String>, CopyError> {
        self.run(Step::Copy, source).map_err(CopyError::Store)?;
        System.copy(source, expected, target)
    }

    fn read_back(&self, stored: &Path) -> io::Result<String> {
        self.run(Step::ReadBack, stored)?;
        System.read_back(stored)
    }

    fn place(&self, copy: &Path, target: &Path) -> io::Result<()> {
        self.run(Step::Place, copy)?;
        System.place(copy, target)
    }

    fn delete_source(&self, source: &Path) -> io::Result<()> {
        self.run(Step::Delete, source)?;
        System.delete_source(source)
    }
}

/// What is logged on this thread.
#[derive(Clone, Default)]
pub struct Log(Arc<Mutex<Vec<u8>>>);

impl Log {
    /// Until the guard is dropped.
    pub fn capture() -> (Self, DefaultGuard) {
        let log = Self::default();
        let writer = log.clone();
        let subscriber = tracing_subscriber::fmt()
            .with_max_level(tracing::Level::TRACE)
            .with_ansi(false)
            .with_writer(move || writer.clone())
            .finish();
        (log, tracing::subscriber::set_default(subscriber))
    }

    pub fn text(&self) -> String {
        String::from_utf8(self.0.lock().unwrap().clone()).unwrap()
    }
}

impl Write for Log {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

/// An install with the inputs `one` and `two`, which feed the queues `inbox` and
/// `second`. When it ends, it checks that its log holds no name and no path.
struct World {
    root: TempDir,
    store: Arc<Store>,
    intake: Intake,
    files: Fake,
    start: Instant,
    /// What the task takes for the present.
    clock: Arc<Mutex<Instant>>,
    log: Log,
    _guard: DefaultGuard,
}

impl Drop for World {
    fn drop(&mut self) {
        if !thread::panicking() {
            let log = self.log();
            assert!(!log.contains(SECRET), "{log}");
        }
    }
}

impl World {
    fn new() -> Self {
        let (log, guard) = Log::capture();
        let root = tempfile::Builder::new().prefix(SECRET).tempdir().unwrap();
        for folder in ["data", "one", "two"] {
            fs::create_dir(root.path().join(folder)).unwrap();
        }
        let store = Arc::new(Store::open(&root.path().join("data")).unwrap());
        let files = Fake::with_free_space(100 * GIB);
        let start = Instant::now();
        let clock = Arc::new(Mutex::new(start));
        let intake =
            Intake::with_files(store.clone(), files.clone(), shared(clock.clone())).unwrap();
        let world = Self {
            root,
            store,
            intake,
            files,
            start,
            clock,
            log,
            _guard: guard,
        };
        world.activate(&world.configuration());
        world
    }

    fn configuration(&self) -> String {
        let root = self.root.path().to_str().unwrap();
        let input = |id: &str, queue: &str| {
            format!(
                "[[input]]\nid = \"{id}\"\npath = \"{root}/{id}\"\nqueue = \"{queue}\"\n\
                 scan_interval = 2\nquiet_period = {QUIET}\nignore = [\"*.tmp\", \"@eaDir\"]\n"
            )
        };
        format!(
            "schema = 1\n[[queue]]\nid = \"inbox\"\nlabel = \"Inbox\"\n\
             [[queue]]\nid = \"second\"\nlabel = \"Second\"\n{}{}",
            input("one", "inbox"),
            input("two", "second")
        )
    }

    fn activate(&self, text: &str) {
        activate(&self.store, text);
    }

    fn path(&self, name: impl AsRef<Path>) -> PathBuf {
        self.root.path().join(name)
    }

    /// Writes a file in the input `one`.
    fn drop_file(&self, name: &str, content: impl AsRef<[u8]>) -> PathBuf {
        let path = self.path("one").join(format!("{SECRET}-{name}"));
        fs::write(&path, content).unwrap();
        path
    }

    /// Runs the task as it would this many seconds after the start.
    fn tick(&mut self, seconds: u64) {
        *self.clock.lock().unwrap() = self.start + Duration::from_secs(seconds);
        self.intake.tick();
    }

    /// Runs the task until a file present and quiet since `from` is taken.
    fn pass(&mut self, from: u64) {
        self.tick(from);
        self.tick(from + QUIET);
    }

    /// Runs until a hook stops the process, then starts it again.
    fn stop_and_restart(&mut self, from: u64) {
        let hook = std::panic::take_hook();
        std::panic::set_hook(Box::new(|_| {}));
        let result = catch_unwind(AssertUnwindSafe(|| self.pass(from)));
        std::panic::set_hook(hook);
        assert!(result.is_err(), "not stopped");
        self.files.repair();
        self.restart();
    }

    fn restart(&mut self) {
        self.store = Arc::new(Store::open(&self.path("data")).unwrap());
        let clock = shared(self.clock.clone());
        self.intake = Intake::with_files(self.store.clone(), self.files.clone(), clock).unwrap();
    }

    fn status(&self, input: &str) -> InputStatus {
        self.intake.monitor().status()[input].clone()
    }

    fn not_taken(&self) -> Vec<(Reason, u64)> {
        self.status("one").not_taken.into_iter().collect()
    }

    fn query<T: FromSql>(&self, sql: &str) -> Vec<T> {
        let database = raw(&self.path("data"));
        let mut statement = database.prepare(sql).unwrap();
        statement
            .query_map([], |row| row.get(0))
            .unwrap()
            .collect::<Result<_, _>>()
            .unwrap()
    }

    /// The documents, in the order they were taken.
    fn documents(&self) -> Vec<String> {
        self.query("SELECT id FROM documents ORDER BY taken_at, id")
    }

    /// The content of each document, in the order they were taken.
    fn contents(&self) -> Vec<String> {
        let folder = self.store.documents_folder();
        self.documents()
            .iter()
            .map(|id| fs::read_to_string(folder.join(id)).unwrap())
            .collect()
    }

    fn pending(&self) -> i64 {
        self.query("SELECT COUNT(*) FROM documents WHERE source_deleted_at IS NULL")[0]
    }

    fn events(&self, kind: &str) -> Vec<Value> {
        let sql = format!("SELECT data FROM journal_events WHERE kind = '{kind}' ORDER BY id");
        self.query::<String>(&sql)
            .iter()
            .map(|data| serde_json::from_str(data).unwrap())
            .collect()
    }

    fn count_in(&self, folder: &str) -> usize {
        fs::read_dir(self.path("data").join(folder))
            .unwrap()
            .count()
    }

    fn log(&self) -> String {
        self.log.text()
    }
}

fn shared(clock: Arc<Mutex<Instant>>) -> Clock {
    Box::new(move || *clock.lock().unwrap())
}

fn set_modified(path: &Path, age: u64) {
    let time = std::time::SystemTime::now() - Duration::from_secs(age);
    let file = File::options().write(true).open(path).unwrap();
    file.set_modified(time).unwrap();
}

fn activate(store: &Store, text: &str) {
    let actor: ConfigActor = PersonActor::local().into();
    store
        .activate_revision(text, Source::Import, None, &actor)
        .unwrap();
}

fn set_mode(path: &Path, mode: u32) {
    fs::set_permissions(path, Permissions::from_mode(mode)).unwrap();
}

fn modified(path: &Path) -> std::time::SystemTime {
    fs::metadata(path).unwrap().modified().unwrap()
}

/// Replaces the content, and keeps the modification time.
fn replace_unseen(path: &Path, content: &str) {
    let time = modified(path);
    fs::write(path, content).unwrap();
    File::options()
        .write(true)
        .open(path)
        .unwrap()
        .set_modified(time)
        .unwrap();
}

#[test]
fn stable_file_becomes_a_document_of_the_queue_of_its_input() {
    let mut world = World::new();
    let source = world.drop_file("scan.pdf", "%PDF-1.7\n%%EOF\n");
    for seconds in [0, 4, 9] {
        world.tick(seconds);
        assert_eq!(world.documents().len(), 0, "{seconds}");
        assert_eq!(world.not_taken(), [(Reason::Waiting, 1)]);
        assert!(!world.status("one").needs_attention());
    }
    world.tick(11);

    assert!(!source.exists());
    assert_eq!(world.contents(), ["%PDF-1.7\n%%EOF\n"]);
    assert_eq!(world.count_in("tmp"), 0);
    assert_eq!(world.pending(), 0);
    assert_eq!(world.status("one"), InputStatus::default());

    let id = &world.documents()[0];
    let events = world.events("document.taken");
    assert_eq!(events.len(), 1);
    assert_eq!(
        events[0],
        json!({
            "input_id": "one",
            "queue_id": "inbox",
            "original_name": format!("{SECRET}-scan.pdf"),
            "size": 15,
            "fingerprint": "1e7313ace78f0fb481a486939b4885902663102818090805515553d84e0bbfd3",
            "state": "queued",
        })
    );
    let linked: Vec<i64> = world.query(
        "SELECT COUNT(*) FROM journal_events e JOIN documents d ON e.document_id = d.id
         JOIN config_revisions r ON r.id = e.revision_id AND r.id = d.revision_id
         WHERE e.kind = 'document.taken' AND e.actor_kind = 'system' AND e.actor_id = 'intake'
           AND d.state = 'queued' AND d.queue_id = 'inbox' AND e.at = d.taken_at",
    );
    assert_eq!(linked, [1]);
    // The capture works: this is what the log may hold.
    assert!(world.log().contains(id), "{}", world.log());
}

#[test]
fn one_scan_is_never_enough_whatever_the_time_passed() {
    let mut world = World::new();
    world.tick(0);
    world.drop_file("late", "x");
    world.tick(1000);
    assert_eq!(world.documents().len(), 0);
    world.tick(1002);
    assert_eq!(world.documents().len(), 0);
    world.tick(1010);
    assert_eq!(world.documents().len(), 1);
}

#[test]
fn an_input_is_listed_once_per_scan_interval() {
    let mut world = World::new();
    for (seconds, listed) in [(0, 2), (1, 2), (2, 4), (3, 4), (4, 6), (9, 8)] {
        world.tick(seconds);
        assert_eq!(world.files.calls(Step::List), listed, "{seconds}");
    }
}

/// E02-REQ-04: no restart between the two revisions.
#[test]
fn a_changed_quiet_period_applies_to_the_next_scan() {
    let mut world = World::new();
    world.drop_file("a.pdf", "a");
    world.tick(0);
    world.tick(4);
    assert_eq!(world.documents().len(), 0);
    let shorter = world
        .configuration()
        .replace(&format!("quiet_period = {QUIET}"), "quiet_period = 5");
    world.activate(&shorter);
    world.tick(6);
    assert_eq!(world.documents().len(), 1);
}

#[test]
fn growing_file_not_taken() {
    let mut world = World::new();
    for round in 0..12 {
        world.drop_file("long", "x".repeat(round + 1));
        world.tick(round as u64 * 9);
        assert_eq!(world.documents().len(), 0);
    }
    let last = 11 * 9;
    world.tick(last + 9);
    assert_eq!(world.documents().len(), 0);
    world.tick(last + QUIET + 1);
    assert_eq!(world.contents(), ["x".repeat(12)]);
}

#[test]
fn incomplete_pdf_left_in_input() {
    let mut world = World::new();
    let source = world.drop_file("scan.pdf", "%PDF-1.7\n1 0 obj");
    let jpeg = world.drop_file("photo.jpg", [0xff, 0xd8, 0xff, 0xe0]);
    world.pass(0);
    world.tick(20);
    assert!(source.exists() && jpeg.exists());
    assert_eq!(world.not_taken(), [(Reason::PossiblyIncomplete, 2)]);
    assert!(world.status("one").needs_attention());
    assert_eq!(world.documents().len(), 0);

    fs::write(&source, "%PDF-1.7\n1 0 obj\n%%EOF").unwrap();
    world.pass(30);
    assert_eq!(world.contents(), ["%PDF-1.7\n1 0 obj\n%%EOF"]);
    assert_eq!(world.not_taken(), [(Reason::PossiblyIncomplete, 1)]);
}

#[test]
fn the_end_of_a_file_is_not_checked_when_the_input_says_so() {
    let mut world = World::new();
    let text = world
        .configuration()
        .replace("scan_interval", "check_complete = false\nscan_interval");
    world.activate(&text);
    world.drop_file("scan.pdf", "%PDF-1.7\n1 0 obj");
    world.pass(0);
    assert_eq!(world.documents().len(), 1);
}

#[test]
fn changed_during_copy_discarded() {
    let mut world = World::new();
    let source = world.drop_file("scan", "first");
    let path = source.clone();
    // The copy is complete when it is read back.
    world
        .files
        .before(Step::ReadBack, move |_| fs::write(&path, "second!"));
    world.pass(0);
    assert_eq!(world.documents().len(), 0);
    assert_eq!((world.count_in("tmp"), world.count_in("documents")), (0, 0));
    assert_eq!(fs::read_to_string(&source).unwrap(), "second!");
    assert_eq!(world.not_taken(), [(Reason::Waiting, 1)]);

    world.files.repair();
    world.tick(12);
    world.tick(21);
    assert_eq!(world.documents().len(), 0, "a new quiet period");
    world.tick(23);
    assert_eq!(world.contents(), ["second!"]);
    assert!(!source.exists());
}

#[test]
fn a_source_replaced_after_its_copy_is_kept_and_taken_as_another() {
    let mut world = World::new();
    let source = world.drop_file("scan", "first");
    let path = source.clone();
    // The last look at the source before the commit has passed.
    world
        .files
        .before(Step::Place, move |_| fs::write(&path, "second!"));
    world.pass(0);
    world.files.repair();
    assert_eq!(world.contents(), ["first"]);
    assert_eq!(fs::read_to_string(&source).unwrap(), "second!");
    world.pass(20);
    assert_eq!(world.contents(), ["first", "second!"]);
    assert!(!source.exists());
}

#[test]
fn intake_readback_mismatch_keeps_source() {
    let mut world = World::new();
    let source = world.drop_file("scan", "content");
    world
        .files
        .before(Step::ReadBack, |copy| fs::write(copy, "Content"));
    world.pass(0);
    assert_eq!(fs::read_to_string(&source).unwrap(), "content");
    assert_eq!(world.documents().len(), 0);
    assert_eq!((world.count_in("tmp"), world.count_in("documents")), (0, 0));
    assert!(world.status("one").failed);

    world.files.repair();
    world.pass(20);
    assert_eq!(world.contents(), ["content"]);
    assert!(!source.exists());
    assert_eq!(world.status("one"), InputStatus::default());
}

#[test]
fn a_full_or_broken_data_folder_keeps_source() {
    for step in [Step::Copy, Step::ReadBack, Step::Place] {
        let mut world = World::new();
        let source = world.drop_file("scan", "content");
        world
            .files
            .before(step, |_| Err(io::ErrorKind::StorageFull.into()));
        world.pass(0);
        assert!(source.exists(), "{step:?}");
        assert_eq!(world.documents().len(), 0);
        assert_eq!((world.count_in("tmp"), world.count_in("documents")), (0, 0));
        assert!(world.status("one").failed);
        world.files.repair();
        world.pass(20);
        assert_eq!(world.contents(), ["content"]);
        assert!(!world.status("one").failed);
    }
}

#[test]
fn a_stop_at_any_step_loses_nothing_and_doubles_nothing() {
    for step in [
        Step::Copy,
        Step::ReadBack,
        Step::Unchanged,
        Step::Place,
        Step::Delete,
    ] {
        let mut world = World::new();
        let source = world.drop_file("scan", "content");
        world.files.before(step, |_| panic!("stop"));
        world.stop_and_restart(0);
        assert!(source.exists(), "{step:?}");
        assert_eq!(world.count_in("tmp"), 0, "{step:?}");

        world.pass(20);
        assert_eq!(world.contents(), ["content"], "{step:?}");
        assert!(!source.exists(), "{step:?}");
        assert_eq!(world.pending(), 0, "{step:?}");
        assert_eq!(world.events("document.taken").len(), 1, "{step:?}");
    }
}

#[test]
fn crash_after_commit_no_duplicate() {
    let mut world = World::new();
    let source = world.drop_file("scan", "content");
    world.files.before(Step::Delete, |_| panic!("stop"));
    world.stop_and_restart(0);
    assert_eq!((world.documents().len(), world.pending()), (1, 1));

    let copies = world.files.calls(Step::Copy);
    world.pass(20);
    assert!(!source.exists());
    assert_eq!((world.documents().len(), world.pending()), (1, 0));
    assert_eq!(world.files.calls(Step::Copy), copies);
}

#[test]
fn after_a_crash_a_source_with_other_content_is_a_new_document() {
    let mut world = World::new();
    let source = world.drop_file("scan", "content");
    world.files.before(Step::Delete, |_| panic!("stop"));
    world.stop_and_restart(0);

    replace_unseen(&source, "CONTENT");
    world.pass(20);
    assert_eq!(world.contents(), ["content", "CONTENT"]);
    assert!(!source.exists());
}

#[test]
fn after_a_crash_a_source_is_kept_when_its_stored_copy_is_gone() {
    let mut world = World::new();
    let source = world.drop_file("scan", "content");
    world.files.before(Step::Delete, |_| panic!("stop"));
    world.stop_and_restart(0);

    let stored = world.store.documents_folder().join(&world.documents()[0]);
    fs::remove_file(stored).unwrap();
    world.pass(20);
    world.tick(40);
    assert!(source.exists());
    assert_eq!(world.documents().len(), 1);
    let status = world.status("one");
    assert_eq!(status.source_kept, Some(SourceKept::Unverified));
}

#[test]
fn after_a_crash_a_source_that_cannot_be_read_is_not_taken_again() {
    let mut world = World::new();
    let source = world.drop_file("scan", "content");
    world.files.before(Step::Delete, |_| panic!("stop"));
    world.stop_and_restart(0);

    world.files.before(Step::SourceFingerprint, |_| {
        Err(io::Error::other("bad sector"))
    });
    world.pass(20);
    assert_eq!(world.not_taken(), [(Reason::Unreadable, 1)]);
    assert_eq!(world.documents().len(), 1);
    world.files.repair();
    world.pass(40);
    assert_eq!(world.documents().len(), 1);
    assert!(!source.exists());
}

/// State, reason and earlier document of each document, in the order they were taken.
fn holds(world: &World) -> Vec<String> {
    world.query(
        "SELECT concat_ws(' ', state, held_reason, duplicate_of) FROM documents
         ORDER BY taken_at, id",
    )
}

#[test]
fn duplicate_held() {
    let mut world = World::new();
    set_modified(&world.drop_file("scan", "content"), 60);
    world.pass(0);
    // The same name, another name, and another input.
    let mut sources = vec![world.drop_file("scan", "content")];
    set_modified(&sources[0], 50);
    world.pass(20);
    sources.push(world.drop_file("copy", "content"));
    world.pass(40);
    sources.push(world.path("two").join(SECRET));
    fs::write(&sources[2], "content").unwrap();
    world.pass(60);
    world.drop_file("other", "other content");
    world.pass(80);

    assert!(sources.iter().all(|source| !source.exists()));
    assert_eq!(world.pending(), 0);
    assert_eq!(world.contents()[..4], ["content"; 4]);
    let ids = world.documents();
    let held = |earlier: usize| format!("held duplicate {}", ids[earlier]);
    let expected = [
        "queued".to_owned(),
        held(0),
        held(1),
        held(2),
        "queued".to_owned(),
    ];
    assert_eq!(holds(&world), expected);

    let taken = world.events("document.taken");
    assert_eq!(taken.len(), 5);
    assert_eq!(taken[1]["state"], "held");
    assert_eq!(taken[1]["held_reason"], "duplicate");
    assert_eq!(taken[1]["duplicate_of"], ids[0].as_str());
    assert_eq!(taken[4]["state"], "queued");
    assert_eq!(taken[4].get("held_reason"), None);
    let journaled: Vec<String> = world.query(
        "SELECT document_id FROM journal_events WHERE kind = 'document.held'
         AND actor_kind = 'system' AND actor_id = 'intake' ORDER BY id",
    );
    assert_eq!(journaled, ids[1..4]);
    let reasons = [0, 1, 2]
        .map(|earlier: usize| json!({"reason": "duplicate", "duplicate_of": ids[earlier]}));
    assert_eq!(world.events("document.held"), reasons);

    world.restart();
    world.tick(100);
    assert_eq!(holds(&world), expected);
}

/// What another program does: the file is back, with its content and its time.
fn bring_back(source: &Path, content: &str, time: std::time::SystemTime) {
    assert!(!source.exists(), "not deleted");
    fs::write(source, content).unwrap();
    let file = File::options().write(true).open(source).unwrap();
    file.set_modified(time).unwrap();
}

/// Makes the deletion of every source this much older.
fn age_deletions(world: &World, days: f64) {
    raw(&world.path("data"))
        .execute(
            "UPDATE documents SET source_deleted_at =
                 strftime('%Y-%m-%dT%H:%M:%fZ', source_deleted_at, ?1)",
            [format!("-{} seconds", days * 86_400.0)],
        )
        .unwrap();
}

#[test]
fn reappearing_source_deleted_again() {
    let mut world = World::new();
    let source = world.drop_file("scan", "content");
    let time = modified(&source);
    world.pass(0);
    let copies = world.files.calls(Step::Copy);
    // The second time, seven days have passed since the first deletion, but not
    // since the second one. A restart changes nothing.
    for round in 1..=2 {
        age_deletions(&world, 6.9);
        world.restart();
        bring_back(&source, "content", time);
        let from = 20 * round;
        world.tick(from);
        assert!(source.exists(), "not quiet yet");
        world.tick(from + QUIET);
        assert!(!source.exists());
        let events = world.events("document.source_reappeared");
        assert_eq!(events, vec![json!({"input_id": "one"}); round as usize]);
        assert_eq!(world.status("one"), InputStatus::default());
    }
    assert_eq!(world.documents().len(), 1);
    assert_eq!(world.files.calls(Step::Copy), copies);
    assert_eq!(world.events("document.taken").len(), 1);
    let linked: Vec<i64> = world.query(
        "SELECT COUNT(*) FROM journal_events e JOIN documents d ON d.id = e.document_id
         WHERE e.kind = 'document.source_reappeared' AND e.actor_id = 'intake'",
    );
    assert_eq!(linked, [2]);
}

#[test]
fn a_discarded_document_does_not_come_back_with_its_source() {
    let mut world = World::new();
    let source = world.drop_file("scan", "content");
    let time = modified(&source);
    world.pass(0);
    let id: String = world.query("SELECT id FROM documents").remove(0);
    let store = crate::store::Store::open(&world.path("data")).unwrap();
    let person = crate::auth::PersonActor::local();
    let discarded = store.discard_document(&id, &Default::default(), &[], &person);
    assert!(discarded.unwrap().is_some());

    bring_back(&source, "content", time);
    world.pass(20);
    assert!(!source.exists());
    assert_eq!(holds(&world), ["discarded"]);
    assert_eq!(world.events("document.source_reappeared").len(), 1);

    // Dropped again as another file, it is a new document, which names the discarded one.
    world.drop_file("other", "content");
    world.pass(40);
    let held = format!("held duplicate {id}");
    assert_eq!(holds(&world), ["discarded".to_owned(), held]);
}

/// What a routing, and then a purge, make of the first document.
fn expire(world: &World) {
    raw(&world.path("data"))
        .execute_batch(
            "UPDATE documents SET state = 'expired';
             INSERT INTO fingerprints SELECT fingerprint, state_changed_at FROM documents",
        )
        .unwrap();
    let stored = world.store.documents_folder().join(&world.documents()[0]);
    fs::remove_file(stored).unwrap();
}

/// Checks that the source of an expired document was taken as a new one, which waits for a
/// person.
fn is_taken_again(world: &World, source: &Path) {
    assert!(!source.exists());
    let documents = world.documents();
    assert_eq!(documents.len(), 2);
    let stored = world.store.documents_folder().join(&documents[1]);
    assert_eq!(fs::read_to_string(stored).unwrap(), "content");
    let held = format!("held duplicate {}", documents[0]);
    assert_eq!(holds(world), ["expired", &held]);
    assert!(world.events("document.source_reappeared").is_empty());
    let told = json!({"reason": "duplicate", "duplicate_of": documents[0]});
    assert_eq!(world.events("document.held"), [told]);
}

#[test]
fn the_source_of_an_expired_document_that_comes_back_is_a_new_one() {
    let mut world = World::new();
    let source = world.drop_file("scan", "content");
    let time = modified(&source);
    world.pass(0);
    expire(&world);
    world.restart();
    bring_back(&source, "content", time);
    world.pass(20);
    is_taken_again(&world, &source);
}

#[test]
fn a_source_that_stayed_after_its_document_expired_is_a_new_one() {
    for is_restarted in [false, true] {
        let mut world = World::new();
        let source = world.drop_file("scan", "content");
        set_mode(&world.path("one"), 0o555);
        world.pass(0);
        assert!(source.exists());
        expire(&world);
        set_mode(&world.path("one"), 0o755);
        if is_restarted {
            world.restart();
        }
        world.tick(30);
        assert!(source.exists(), "it is the last copy");
        world.pass(50);
        is_taken_again(&world, &source);
    }
}

#[test]
fn an_original_does_not_expire_while_its_source_is_deleted() {
    let mut world = World::new();
    let source = world.drop_file("scan", "content");
    let time = modified(&source);
    world.pass(0);
    let id = world.documents().remove(0);
    let person = PersonActor::local();
    let nothing = std::collections::HashMap::new();
    let discard = world.store.discard_document(&id, &nothing, &[], &person);
    assert!(discard.unwrap().is_some());

    let configuration = format!("store.purge = true\n{}", world.configuration());
    world
        .store
        .activate_confirmed(&configuration, Source::Import, None, &person.into())
        .unwrap();
    let revision = world.store.active().unwrap().unwrap();
    let rule = Rule {
        revision: revision.number,
        retention: revision.retention().unwrap(),
        now: Timestamp::now() + SignedDuration::from_hours(24 * 1000),
        is_checked: true,
    };
    let tries = Arc::new(Mutex::new(Vec::new()));
    for step in [Step::ReadBack, Step::Delete] {
        let (store, tries, id) = (world.store.clone(), tries.clone(), id.clone());
        world.files.before(step, move |_| {
            let is_expired = store.expire_original(&id, &rule).unwrap();
            tries.lock().unwrap().push(is_expired);
            Ok(())
        });
    }
    bring_back(&source, "content", time);
    world.pass(20);
    assert!(!source.exists());
    assert_eq!(*tries.lock().unwrap(), [false, false]);
    assert_eq!(world.contents(), ["content"]);
    // Nothing keeps it any more.
    assert!(world.store.expire_original(&id, &rule).unwrap());
}

#[test]
fn a_file_that_comes_back_with_other_content_is_taken() {
    let mut world = World::new();
    let source = world.drop_file("scan", "content");
    let time = modified(&source);
    world.pass(0);
    bring_back(&source, "CONTENT", time);
    world.pass(20);
    assert!(!source.exists());
    assert_eq!(world.contents(), ["content", "CONTENT"]);
    assert_eq!(holds(&world), ["queued", "queued"]);
    assert_eq!(world.events("document.source_reappeared").len(), 0);
}

#[test]
fn a_file_that_comes_back_outside_the_window_is_held() {
    for (days, age, is_held) in [
        (None, 6.9, false),
        (None, 7.1, true),
        (Some(0), 0.0, true),
        (Some(2), 1.9, false),
        (Some(2), 2.1, true),
    ] {
        let mut world = World::new();
        if let Some(days) = days {
            let text = world.configuration().replace(
                "scan_interval",
                &format!("reappear_days = {days}\nscan_interval"),
            );
            world.activate(&text);
        }
        let source = world.drop_file("scan", "content");
        let time = modified(&source);
        world.pass(0);
        age_deletions(&world, age);
        bring_back(&source, "content", time);
        world.pass(20);
        assert!(!source.exists());
        assert_eq!(world.documents().len(), 1 + usize::from(is_held), "{age}");
        assert_eq!(world.events("document.held").len(), usize::from(is_held));
        let reappeared = world.events("document.source_reappeared").len();
        assert_eq!(reappeared, usize::from(!is_held));
    }
}

#[test]
fn a_file_that_comes_back_is_kept_when_its_stored_copy_is_damaged() {
    for damage in [
        |stored: &Path| fs::write(stored, "CONTENT").unwrap(),
        |stored: &Path| fs::remove_file(stored).unwrap(),
    ] {
        let mut world = World::new();
        let source = world.drop_file("scan", "content");
        let time = modified(&source);
        world.pass(0);
        damage(&world.store.documents_folder().join(&world.documents()[0]));
        bring_back(&source, "content", time);
        let deletions = world.files.calls(Step::Delete);
        world.pass(20);
        world.tick(40);
        assert_eq!(fs::read_to_string(&source).unwrap(), "content");
        assert_eq!(world.files.calls(Step::Delete), deletions);
        assert_eq!(world.documents().len(), 1);
        let kept = world.status("one").source_kept;
        assert_eq!(kept, Some(SourceKept::Unverified));
        assert_eq!(
            world.events("document.source_kept"),
            [json!({"input_id": "one", "reason": "copy_unverified"})]
        );
        assert_eq!(world.events("document.source_reappeared").len(), 0);
    }
}

#[test]
fn a_file_that_comes_back_and_cannot_be_deleted_is_shown_and_tried_again() {
    let mut world = World::new();
    let source = world.drop_file("scan", "content");
    let time = modified(&source);
    world.pass(0);
    bring_back(&source, "content", time);
    set_mode(&world.path("one"), 0o555);
    world.pass(20);
    let kept = Some(SourceKept::PermissionDenied);
    assert_eq!(world.status("one").source_kept, kept);
    let hashed = world.files.calls(Step::SourceFingerprint);
    assert_eq!(hashed, 1);
    let attempts = world.files.calls(Step::Delete);
    world.tick(32);
    world.tick(34);
    assert_eq!(world.files.calls(Step::SourceFingerprint), hashed);
    assert_eq!(world.files.calls(Step::Delete), attempts + 2);

    world.restart();
    world.pass(40);
    assert_eq!(world.status("one").source_kept, kept);
    assert_eq!(world.events("document.source_reappeared").len(), 0);
    assert_eq!((world.documents().len(), world.pending()), (1, 0));

    set_mode(&world.path("one"), 0o755);
    world.tick(60);
    assert!(!source.exists());
    assert_eq!(world.events("document.source_reappeared").len(), 1);
    assert_eq!(world.documents().len(), 1);
    world.tick(62);
    assert_eq!(world.status("one"), InputStatus::default());
}

#[test]
fn a_returned_file_that_stayed_past_its_window_is_held() {
    for is_turned_off in [false, true] {
        for is_damaged in [false, true] {
            let mut world = World::new();
            let source = world.drop_file("scan", "content");
            let time = modified(&source);
            world.pass(0);
            bring_back(&source, "content", time);
            if is_damaged {
                let stored = world.store.documents_folder().join(&world.documents()[0]);
                fs::write(stored, "CONTENT").unwrap();
            }
            set_mode(&world.path("one"), 0o555);
            world.pass(20);
            let kept = if is_damaged {
                SourceKept::Unverified
            } else {
                SourceKept::PermissionDenied
            };
            assert_eq!(world.status("one").source_kept, Some(kept));
            let hashed = world.files.calls(Step::SourceFingerprint);

            if is_turned_off {
                let text = world
                    .configuration()
                    .replace("scan_interval", "reappear_days = 0\nscan_interval");
                world.activate(&text);
            } else {
                age_deletions(&world, 7.1);
            }
            set_mode(&world.path("one"), 0o755);
            world.tick(32);
            assert!(!source.exists());
            let held = format!("held duplicate {}", world.documents()[0]);
            assert_eq!(holds(&world), ["queued".to_owned(), held]);
            assert_eq!(world.contents()[1], "content");
            assert_eq!(world.files.calls(Step::SourceFingerprint), hashed);
            assert_eq!(world.events("document.source_reappeared").len(), 0);
            assert_eq!(world.pending(), 0);
        }
    }
}

#[test]
fn a_file_that_comes_back_is_not_deleted_once_it_changed() {
    let mut world = World::new();
    let source = world.drop_file("scan", "content");
    let time = modified(&source);
    world.pass(0);
    bring_back(&source, "content", time);
    // After its fingerprint was read.
    let path = source.clone();
    world
        .files
        .before(Step::ReadBack, move |_| fs::write(&path, "newer"));
    world.pass(20);
    world.files.repair();
    assert_eq!(fs::read_to_string(&source).unwrap(), "newer");
    assert_eq!(world.events("document.source_reappeared").len(), 0);
    world.pass(40);
    assert_eq!(world.contents(), ["content", "newer"]);
}

#[test]
fn a_file_that_comes_back_and_goes_by_itself_is_not_journaled() {
    let mut world = World::new();
    let source = world.drop_file("scan", "content");
    let time = modified(&source);
    world.pass(0);
    bring_back(&source, "content", time);
    world
        .files
        .before(Step::Delete, |path| fs::remove_file(path));
    world.pass(20);
    assert!(!source.exists());
    assert_eq!(world.events("document.source_reappeared").len(), 0);
    assert_eq!(world.status("one"), InputStatus::default());
}

#[test]
fn undeletable_source_gives_one_document_and_one_event() {
    let mut world = World::new();
    let source = world.drop_file("scan", "content");
    set_mode(&world.path("one"), 0o555);
    world.pass(0);
    let kept = Some(SourceKept::PermissionDenied);
    assert_eq!(world.status("one").source_kept, kept);
    assert!(world.status("one").needs_attention());

    let reads = |files: &Fake| {
        [Step::Copy, Step::ReadBack, Step::SourceFingerprint].map(|step| files.calls(step))
    };
    let (before, attempts) = (reads(&world.files), world.files.calls(Step::Delete));
    for seconds in [12, 14, 30] {
        world.tick(seconds);
    }
    assert_eq!(reads(&world.files), before, "read again");
    assert_eq!(world.files.calls(Step::Delete), attempts + 3);

    world.restart();
    world.pass(40);
    assert_eq!(world.status("one").source_kept, kept);
    assert_eq!(world.documents().len(), 1);
    assert_eq!(
        world.events("document.source_kept"),
        [json!({"input_id": "one", "reason": "permission_denied"})]
    );
    assert!(source.exists());

    set_mode(&world.path("one"), 0o755);
    world.tick(60);
    assert!(!source.exists());
    assert_eq!((world.documents().len(), world.pending()), (1, 0));
    world.tick(62);
    assert_eq!(world.status("one"), InputStatus::default());
}

#[test]
fn a_new_file_under_the_name_of_a_kept_source_is_taken() {
    let mut world = World::new();
    world.drop_file("scan", "content");
    world.files.before(Step::Delete, |_| {
        Err(io::ErrorKind::ReadOnlyFilesystem.into())
    });
    world.pass(0);
    assert_eq!(world.status("one").source_kept, Some(SourceKept::ReadOnly));
    world.drop_file("scan", "newer content");
    world.files.repair();
    world.pass(20);
    assert_eq!(world.contents(), ["content", "newer content"]);
    assert_eq!(world.status("one").source_kept, None);
}

#[test]
fn files_that_are_not_taken_are_counted_by_reason() {
    let mut world = World::new();
    let one = world.path("one");
    for name in [".hidden", "~$lock", "part.tmp"] {
        fs::write(one.join(format!("{name}{SECRET}")), "x").unwrap();
    }
    fs::write(one.join(format!("{SECRET}.tmp")), "x").unwrap();
    fs::remove_file(one.join(format!("part.tmp{SECRET}"))).unwrap();
    world.drop_file("empty", "");
    for folder in ["sub", "@eaDir", ".git"] {
        fs::create_dir_all(one.join(folder).join("deeper")).unwrap();
        fs::write(one.join(folder).join(SECRET), "x").unwrap();
        fs::write(one.join(folder).join("deeper").join(SECRET), "x").unwrap();
    }
    let bad_name = OsStr::from_bytes(b"SECRET-\xff.pdf");
    fs::write(one.join(bad_name), "%PDF-1.7\n%%EOF").unwrap();
    std::os::unix::fs::symlink("/etc/hostname", one.join(SECRET)).unwrap();
    let locked = world.drop_file("locked", "x");
    set_mode(&locked, 0o000);
    world.drop_file("good", "good");

    world.pass(0);
    world.tick(15);
    assert_eq!(
        world.not_taken(),
        [
            (Reason::Empty, 1),
            (Reason::Subfolder, 1),
            (Reason::Ignored, 3),
            (Reason::UnreadableName, 1),
            (Reason::Unreadable, 2),
        ]
    );
    assert!(world.status("one").needs_attention());
    assert_eq!(world.contents(), ["good"]);
    assert!(one.join(bad_name).exists() && locked.exists());

    set_mode(&locked, 0o600);
    world.pass(30);
    assert_eq!(world.contents(), ["good", "x"]);
}

#[test]
fn an_unavailable_input_is_shown_and_the_others_go_on() {
    let mut world = World::new();
    let (one, two) = (world.path("one"), world.path("two"));
    fs::remove_dir(&one).unwrap();
    fs::write(two.join(SECRET), "x").unwrap();
    world.pass(0);
    world.restart();
    world.pass(20);
    let unavailable = |world: &World| world.status("one").unavailable;
    assert_eq!(unavailable(&world), Some(Unavailable::NotFound));
    assert_eq!(world.documents().len(), 1);
    let missing = json!({"input_id": "one", "reason": "not_found"});
    assert_eq!(world.events("input.unavailable"), vec![missing.clone()]);

    fs::create_dir(&one).unwrap();
    world.drop_file("back", "y");
    world.pass(40);
    assert_eq!(unavailable(&world), None);
    assert_eq!(world.documents().len(), 2);
    assert_eq!(
        world.events("input.available"),
        [json!({"input_id": "one"})]
    );

    set_mode(&one, 0o000);
    world.pass(60);
    assert_eq!(unavailable(&world), Some(Unavailable::PermissionDenied));
    set_mode(&one, 0o755);
    fs::remove_dir(&one).unwrap();
    fs::write(&one, "a file").unwrap();
    world.tick(80);
    assert_eq!(unavailable(&world), Some(Unavailable::NotADirectory));
    // One event per transition, whatever the reason becomes.
    let denied = json!({"input_id": "one", "reason": "permission_denied"});
    assert_eq!(world.events("input.unavailable"), [missing, denied]);
}

#[test]
fn low_space_pauses_intake() {
    let mut world = World::new();
    let source = world.drop_file("scan", "x".repeat(1000));
    let other = world.path("two").join(SECRET);
    fs::write(&other, "y").unwrap();
    world.files.set_free_space(GIB + 999);
    world.pass(0);
    world.tick(20);
    assert!(source.exists() && other.exists(), "nothing is taken");
    assert_eq!(world.not_taken(), [(Reason::LowSpace, 1)]);
    let config = world.store.active().unwrap().unwrap();
    let config = config.config.as_ref().unwrap();
    let space = |world: &World| world.intake.monitor().space(config);
    assert_eq!(space(&world), Space::Paused { free: GIB + 999 });
    assert_eq!(
        world.events("intake.paused"),
        [json!({"reason": "low_space", "free_mb": 1024})]
    );

    world.files.set_free_space(GIB + 1000);
    world.tick(40);
    world.tick(42);
    assert_eq!(world.documents().len(), 2);
    assert_eq!(
        world.events("intake.resumed"),
        [json!({"reason": "low_space"})]
    );
    let (free, floor) = (GIB + 1000, GIB);
    assert_eq!(space(&world), Space::Low { free, floor });
    world.files.set_free_space(2 * GIB);
    assert_eq!(space(&world), Space::Enough);

    world.files.set_free_space(GIB - 1);
    world.tick(50);
    world.restart();
    world.tick(60);
    assert_eq!(space(&world), Space::Paused { free: GIB - 1 });
    assert_eq!(world.events("intake.paused").len(), 2, "without any file");
}

#[test]
fn a_file_too_large_stops_pausing_the_others_once_it_is_gone() {
    let mut world = World::new();
    let large = world.drop_file("large", "x".repeat(1000));
    let small = world.path("two").join(SECRET);
    fs::write(&small, "y").unwrap();
    world.files.set_free_space(GIB + 500);
    world.pass(0);
    assert!(small.exists());
    fs::remove_file(large).unwrap();
    world.tick(20);
    world.tick(22);
    assert!(!small.exists());
    assert_eq!(world.documents().len(), 1);
}

#[test]
fn nothing_is_taken_until_the_active_revision_is_valid() {
    let mut world = World::new();
    let valid = world.configuration();
    let source = world.drop_file("scan", "content");
    raw(&world.path("data"))
        .execute("UPDATE config_revisions SET toml = 'schema = 99'", [])
        .unwrap();
    world.restart();
    world.pass(0);
    world.pass(20);
    assert!(source.exists());
    assert_eq!(world.documents().len(), 0);
    let invalid = [json!({"reason": "config_invalid"})];
    assert_eq!(world.events("intake.paused"), invalid);

    world.activate(&valid);
    world.pass(40);
    assert_eq!(world.documents().len(), 1);
    assert_eq!(world.events("intake.resumed"), invalid);
}

#[test]
fn without_revision_nothing_is_taken_or_written() {
    let data = tempfile::tempdir().unwrap();
    let store = Arc::new(Store::open(data.path()).unwrap());
    let mut intake = Intake::new(store).unwrap();
    intake.tick();
    let events: i64 = raw(data.path())
        .query_row("SELECT COUNT(*) FROM journal_events", [], |row| row.get(0))
        .unwrap();
    assert_eq!(events, 0);
}

#[test]
fn no_document_enters_a_queue_removed_while_it_was_copied() {
    let mut world = World::new();
    let source = world.drop_file("scan", "content");
    let database = world.path("data");
    world.files.before(Step::Place, move |_| {
        activate(&Store::open(&database).unwrap(), "schema = 1\n");
        Ok(())
    });
    world.pass(0);
    world.files.repair();
    assert!(source.exists());
    assert_eq!(world.documents().len(), 0);
    assert_eq!(world.count_in("documents"), 1);

    let valid = world.configuration();
    world.activate(&valid);
    world.pass(20);
    assert_eq!(world.contents(), ["content"]);
}

#[test]
fn a_failed_commit_is_tried_again_with_the_same_copy() {
    let mut world = World::new();
    let source = world.drop_file("scan", "content");
    let database = world.path("data");
    let execute = move |sql: &str| raw(&database).execute_batch(sql).unwrap();
    execute(
        "CREATE TRIGGER broken BEFORE INSERT ON documents
         BEGIN SELECT RAISE(ABORT, 'broken'); END",
    );
    world.pass(0);
    for seconds in [12, 14, 16] {
        world.tick(seconds);
    }
    assert!(source.exists());
    assert!(world.status("one").failed);
    assert_eq!(world.count_in("documents"), 1);
    assert_eq!(world.log().matches("intake failed").count(), 1);

    execute("DROP TRIGGER broken");
    world.tick(18);
    assert_eq!(world.contents(), ["content"]);
    assert!(!source.exists());
    assert_eq!(world.count_in("documents"), 1);
}

#[test]
fn the_start_drops_unfinished_copies_and_no_document() {
    let mut world = World::new();
    fs::write(world.path("data/tmp/unfinished"), "x").unwrap();
    fs::create_dir(world.path("data/tmp/@eaDir")).unwrap();
    fs::write(world.path("data/documents/orphan"), "x").unwrap();
    world.restart();
    assert_eq!(world.count_in("tmp"), 1);
    assert_eq!(world.count_in("documents"), 1);
}

#[test]
fn files_are_taken_in_the_order_they_arrived() {
    let mut world = World::new();
    for (age, name) in [(10, "a"), (30, "b"), (20, "c")] {
        set_modified(&world.drop_file(name, name), age);
    }
    world.pass(0);
    assert_eq!(world.contents(), ["b", "c", "a"]);
}

#[test]
fn the_task_runs_until_it_is_stopped() {
    let world = World::new();
    let monitor = world.intake.monitor();
    let clock = Box::new(Instant::now);
    let intake = Intake::with_files(world.store.clone(), world.files.clone(), clock).unwrap();
    assert!(monitor.status().is_empty());
    let monitor = intake.monitor();
    let task = Task::start(intake).unwrap();
    let deadline = Instant::now() + Duration::from_secs(8);
    while monitor.status().len() < 2 && Instant::now() < deadline {
        thread::sleep(Duration::from_millis(5));
    }
    assert_eq!(monitor.status().len(), 2);
    let stopping = Instant::now();
    Task::stop_all([task], Duration::from_secs(8));
    assert!(stopping.elapsed() < Duration::from_secs(8));
}

#[test]
fn a_file_first_seen_after_a_long_copy_waits_its_whole_quiet_period() {
    let mut world = World::new();
    world.drop_file("long", "long");
    let (clock, late) = (world.clock.clone(), world.path("two").join(SECRET));
    let new = late.clone();
    world.files.before(Step::Copy, move |_| {
        *clock.lock().unwrap() += Duration::from_secs(120);
        fs::write(&new, "late")
    });
    world.pass(0);
    world.files.repair();
    assert_eq!(world.contents(), ["long"]);
    // First seen at 130, when the copy ended.
    for seconds in [133, 139] {
        world.tick(seconds);
        assert_eq!(world.documents().len(), 1, "{seconds}");
    }
    world.tick(141);
    assert_eq!(world.contents(), ["long", "late"]);
}

#[test]
fn a_quiet_period_that_starts_again_after_a_long_copy_is_whole() {
    let mut world = World::new();
    let source = world.drop_file("long", "long");
    let clock = world.clock.clone();
    world.files.before(Step::Copy, move |_| {
        *clock.lock().unwrap() += Duration::from_secs(120);
        Err(io::ErrorKind::StorageFull.into())
    });
    world.pass(0);
    world.files.repair();
    for seconds in [133, 139] {
        world.tick(seconds);
        assert!(source.exists(), "{seconds}");
    }
    world.tick(141);
    assert_eq!(world.contents(), ["long"]);
}

#[test]
fn a_source_changed_after_a_failed_commit_is_copied_again() {
    let mut world = World::new();
    let source = world.drop_file("scan", "first");
    let database = world.path("data");
    let execute = move |sql: &str| raw(&database).execute_batch(sql).unwrap();
    execute(
        "CREATE TRIGGER broken BEFORE INSERT ON documents
         BEGIN SELECT RAISE(ABORT, 'broken'); END",
    );
    world.pass(0);
    assert_eq!(world.count_in("documents"), 1);
    execute("DROP TRIGGER broken");

    // After the listing: the copy of the first attempt is read back again.
    let path = source.clone();
    world
        .files
        .before(Step::ReadBack, move |_| fs::write(&path, "second!"));
    world.tick(12);
    world.files.repair();
    assert_eq!(world.documents().len(), 0);
    assert_eq!(world.not_taken(), [(Reason::Waiting, 1)]);
    for seconds in [14, 23] {
        world.tick(seconds);
        assert_eq!(world.documents().len(), 0, "{seconds}");
    }
    world.tick(25);
    assert_eq!(world.contents(), ["second!"]);
    assert!(!source.exists());
}

#[test]
fn a_new_revision_ends_the_scan_at_the_first_copy() {
    let mut world = World::new();
    for name in ["a", "b", "c"] {
        world.drop_file(name, name);
    }
    let text = world.configuration().replace("\"Inbox\"", "\"Mail\"");
    let database = world.path("data");
    world.files.before(Step::Place, move |_| {
        activate(&Store::open(&database).unwrap(), &text);
        Ok(())
    });
    world.pass(0);
    world.files.repair();
    assert_eq!(world.documents().len(), 0);
    assert_eq!(world.count_in("documents"), 1);
    assert_eq!(world.not_taken(), [(Reason::Waiting, 3)]);

    world.tick(12);
    assert_eq!(world.documents().len(), 3);
    assert_eq!(world.count_in("documents"), 3, "the copy was used");
}

#[test]
fn a_pause_ends_while_every_input_is_unavailable() {
    let mut world = World::new();
    let config = world.store.active().unwrap().unwrap();
    let config = config.config.as_ref().unwrap();
    world.files.set_free_space(GIB - 1);
    world.tick(0);
    for input in ["one", "two"] {
        fs::remove_dir(world.path(input)).unwrap();
    }
    world.tick(2);
    let space = |world: &World| world.intake.monitor().space(config);
    assert_eq!(space(&world), Space::Paused { free: GIB - 1 });
    assert_eq!(world.events("intake.resumed").len(), 0);

    world.files.set_free_space(100 * GIB);
    world.tick(4);
    assert_eq!(space(&world), Space::Enough);
    let low_space = json!({"reason": "low_space"});
    assert_eq!(world.events("intake.resumed"), [low_space]);
}

#[test]
fn older_files_are_taken_before_a_large_one_pauses_intake() {
    let mut world = World::new();
    for (age, name, size) in [(30, "a", 1), (20, "b", 2), (10, "large", 1000), (5, "c", 3)] {
        set_modified(&world.drop_file(name, "x".repeat(size)), age);
    }
    world.files.set_free_space(GIB + 500);
    world.pass(0);
    assert_eq!(world.contents(), ["x", "xx"]);
    assert_eq!(world.not_taken(), [(Reason::LowSpace, 2)]);
    assert_eq!(world.events("intake.paused").len(), 1);
}

#[test]
fn a_kept_source_is_recorded_once_the_database_works_again() {
    let mut world = World::new();
    world.drop_file("scan", "content");
    let database = world.path("data");
    let execute = move |sql: &str| raw(&database).execute_batch(sql).unwrap();
    execute(
        "CREATE TRIGGER broken BEFORE INSERT ON journal_events
         WHEN NEW.kind = 'document.source_kept'
         BEGIN SELECT RAISE(ABORT, 'broken'); END",
    );
    world.files.before(
        Step::Delete,
        |_| Err(io::ErrorKind::PermissionDenied.into()),
    );
    world.pass(0);
    assert_eq!(world.documents().len(), 1);
    assert!(world.status("one").failed);
    assert_eq!(world.events("document.source_kept").len(), 0);

    execute("DROP TRIGGER broken");
    world.tick(12);
    world.tick(14);
    assert_eq!(world.events("document.source_kept").len(), 1);
    let kept = Some(SourceKept::PermissionDenied);
    assert_eq!(world.status("one").source_kept, kept);
    assert_eq!(world.documents().len(), 1);
}

/// A mail server that no test talks to.
const MAIL: &str = "[smtp]\nhost = \"mail.example.org\"\nsender = \"pointsman@example.org\"\n\
                    recipient = \"admin@example.org\"\n";

#[test]
fn a_cycle_that_took_documents_notes_their_arrival_once_at_its_end() {
    let mut world = World::new();
    let noted = |world: &World| world.query::<Option<String>>("SELECT noted_at FROM arrivals");
    // How many documents an arrival email would still announce.
    let new = |world: &World| -> i64 {
        world.query(
            "SELECT COUNT(*) FROM documents, arrivals WHERE EXISTS (SELECT 1 FROM journal_events AS taken WHERE taken.document_id = documents.id AND taken.kind = 'document.taken' 
             AND (announced_after IS NULL OR taken.id > announced_after))",
        )[0]
    };
    // Without a mail server nothing is noted, and what was taken is never announced.
    world.drop_file("a", "a");
    world.pass(0);
    assert_eq!(world.documents().len(), 1);
    assert_eq!((noted(&world), new(&world)), (vec![None], 0));

    // With one, and no setting of the arrival email: one note for the two files of a cycle,
    // written after the last of them was taken.
    world.activate(&format!("{}{MAIL}", world.configuration()));
    world.tick(20);
    assert_eq!(noted(&world), [None]);
    world.drop_file("b", "b");
    world.drop_file("c", "c");
    world.pass(30);
    assert_eq!(world.documents().len(), 3);
    assert_eq!(new(&world), 2);
    let at = noted(&world).remove(0).unwrap();
    let last: String = world.query("SELECT MAX(taken_at) FROM documents").remove(0);
    assert!(at >= last, "{at} {last}");
    // A cycle that takes nothing notes nothing.
    world.tick(60);
    assert_eq!(noted(&world), [Some(at)]);

    // With the arrival email off, as without a mail server.
    world.activate(&format!(
        "{}{MAIL}[alerts]\narrival = false\n",
        world.configuration()
    ));
    assert_eq!((noted(&world), new(&world)), (vec![None], 0));
    world.drop_file("d", "d");
    world.pass(70);
    assert_eq!(world.documents().len(), 4);
    assert_eq!((noted(&world), new(&world)), (vec![None], 0));
}
