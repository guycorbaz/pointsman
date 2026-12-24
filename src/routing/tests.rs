use std::collections::BTreeMap;
use std::fs::{self, File};
use std::io;
use std::os::unix::fs::{MetadataExt, PermissionsExt};
use std::thread;

use serde_json::{Value, json};
use tempfile::TempDir;
use tracing::subscriber::DefaultGuard;

use super::*;
use crate::auth::ConfigActor;
use crate::config::Code;
use crate::intake::tests::Log;
use crate::store::tests::{add_file, raw};
use crate::store::{ActivationError, CopyChoice, Detail, IncidentKind, RoutingState, Source};

mod discard;
mod folders;
mod moves;
mod undo;
mod watch;

const CONTENT: &[u8] = b"the content of a document";
const NAME: &str = "secret scan.pdf";

/// A `copy_timeout` of 10 lasts 1.5 s here. The deadlines are short enough for the tests that
/// let one pass, and long enough for a slow disk: only an operation that a plan slows down may
/// pass one.
const TIMING: Timing = Timing {
    answer: Duration::from_millis(50),
    second: Duration::from_millis(150),
    // One for all the copies of an undo or a discard.
    page: Duration::from_secs(5),
    short: Duration::from_secs(1),
    beat: Duration::from_millis(20),
    silence: Duration::from_secs(60),
    margin: Duration::from_millis(500),
    // At every tick.
    look: Duration::ZERO,
    list: Duration::from_secs(2),
};

/// How long an operation takes that passes the deadline of a copy, and `short`.
const TOO_LONG: Duration = Duration::from_secs(3);

/// How long a removal takes that passes its deadline, which is `page`.
const PAST_A_PAGE: Duration = Duration::from_secs(6);

/// How long an operation takes that is slow, but passes no deadline.
const A_WHILE: Duration = Duration::from_millis(300);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Op {
    IsFolder,
    Create,
    Write,
    SetMode,
    SetGroup,
    ReadBack,
    Publish,
    SyncFolder,
    SetAside,
    Remove,
    Size,
    Exists,
    MayWrite,
    Folders,
    OpenFolder,
    MakeFolder,
}

enum Fault {
    /// The operation fails with this error number, and does nothing.
    Errno(i32),
    /// The operation answers after this time, as if nothing had happened.
    Slow(Duration),
    /// The operation works, and fails all the same.
    ThenErrno(i32),
    /// The file reads back as another one.
    Corrupt,
}

type Plan = Box<dyn FnMut(Op, &Path) -> Option<Fault> + Send>;

/// The real file operations, with the faults of a plan.
#[derive(Clone, Default)]
struct Fake {
    plan: Arc<Mutex<Option<Plan>>>,
    calls: Arc<Mutex<Vec<(Op, PathBuf)>>>,
    mounts: Arc<Mutex<Option<String>>>,
    stop: Arc<Mutex<Arc<AtomicBool>>>,
}

impl Fake {
    fn plan(&self, plan: impl FnMut(Op, &Path) -> Option<Fault> + Send + 'static) {
        *self.plan.lock().unwrap() = Some(Box::new(plan));
    }

    fn clear(&self) {
        *self.plan.lock().unwrap() = None;
        self.calls.lock().unwrap().clear();
    }

    fn calls(&self, op: Op) -> Vec<PathBuf> {
        let calls = self.calls.lock().unwrap();
        let of_kind = calls.iter().filter(|(kind, _)| *kind == op);
        of_kind.map(|(_, path)| path.clone()).collect()
    }

    fn run<T>(&self, op: Op, path: &Path, work: impl FnOnce() -> io::Result<T>) -> io::Result<T> {
        let path = &named(path);
        self.calls.lock().unwrap().push((op, path.to_owned()));
        let fault = match &mut *self.plan.lock().unwrap() {
            Some(plan) => plan(op, path),
            None => None,
        };
        match fault {
            None | Some(Fault::Corrupt) => work(),
            Some(Fault::Errno(errno)) => Err(io::Error::from_raw_os_error(errno)),
            Some(Fault::Slow(time)) => {
                thread::sleep(time);
                work()
            }
            Some(Fault::ThenErrno(errno)) => {
                work()?;
                Err(io::Error::from_raw_os_error(errno))
            }
        }
    }
}

impl DestFs for Fake {
    fn mounts(&self) -> io::Result<String> {
        match &*self.mounts.lock().unwrap() {
            Some(mounts) => Ok(mounts.clone()),
            None => System.mounts(),
        }
    }
    fn is_folder(&self, path: &Path) -> io::Result<bool> {
        self.run(Op::IsFolder, path, || System.is_folder(path))
    }
    fn size(&self, path: &Path) -> io::Result<Option<u64>> {
        self.run(Op::Size, path, || System.size(path))
    }
    fn create(&self, part: &Path) -> io::Result<File> {
        self.run(Op::Create, part, || System.create(part))
    }
    fn write(&self, part: &mut File, bytes: &[u8]) -> io::Result<()> {
        self.run(Op::Write, Path::new(""), || System.write(part, bytes))
    }
    fn set_group(&self, part: &File, group: u32) -> io::Result<()> {
        self.run(Op::SetGroup, Path::new(""), || {
            System.set_group(part, group)
        })
    }
    fn set_mode(&self, part: &File, mode: u32) -> io::Result<()> {
        self.run(Op::SetMode, Path::new(""), || System.set_mode(part, mode))
    }
    fn read_back(&self, path: &Path) -> io::Result<String> {
        let real = named(path);
        self.calls
            .lock()
            .unwrap()
            .push((Op::ReadBack, real.clone()));
        let corrupt = matches!(
            self.plan
                .lock()
                .unwrap()
                .as_mut()
                .map(|plan| plan(Op::ReadBack, &real)),
            Some(Some(Fault::Corrupt))
        );
        let found = System.read_back(path)?;
        Ok(if corrupt { "0".repeat(64) } else { found })
    }
    fn publish(&self, part: &Path, target: &Path) -> io::Result<()> {
        self.run(Op::Publish, target, || System.publish(part, target))
    }
    fn sync_folder(&self, path: &Path) -> io::Result<()> {
        self.run(Op::SyncFolder, path, || System.sync_folder(path))
    }
    fn set_aside(&self, path: &Path, aside: &Path) -> io::Result<()> {
        self.run(Op::SetAside, path, || System.set_aside(path, aside))
    }
    fn remove(&self, path: &Path) -> io::Result<()> {
        self.run(Op::Remove, path, || System.remove(path))
    }
    fn exists(&self, path: &Path) -> io::Result<bool> {
        self.run(Op::Exists, path, || System.exists(path))
    }
    fn may_write(&self, folder: &Path) -> bool {
        let may = self.run(Op::MayWrite, folder, || Ok(System.may_write(folder)));
        may.unwrap_or(false)
    }
    fn folders(&self, path: &Path) -> io::Result<Vec<String>> {
        self.run(Op::Folders, path, || System.folders(path))
    }
    fn open_folder(&self, path: &Path, follows: bool) -> io::Result<File> {
        self.run(Op::OpenFolder, path, || System.open_folder(path, follows))
    }
    fn make_folder(&self, path: &Path) -> io::Result<()> {
        self.run(Op::MakeFolder, path, || System.make_folder(path))
    }
}

/// The path behind an address in an open folder, as the plans and the calls tell it.
fn named(path: &Path) -> PathBuf {
    let Ok(rest) = path.strip_prefix("/proc/self/fd") else {
        return path.to_owned();
    };
    let mut parts = rest.iter();
    let open = Path::new("/proc/self/fd").join(parts.next().unwrap());
    let folder = fs::read_link(open).unwrap();
    let rest = parts.as_path();
    if rest.as_os_str().is_empty() {
        folder
    } else {
        folder.join(rest)
    }
}

/// The folders `one`, `two`, `three` and `staging`, each a destination but the last,
/// and the entries of `ENTRIES`. When it ends, it checks that its log holds no name and
/// no path.
struct World {
    root: TempDir,
    store: Arc<Store>,
    executor: Executor,
    files: Fake,
    log: Log,
    _guard: DefaultGuard,
}

const ENTRIES: &str = r#"
[[queue]]
id = "inbox"
label = "Inbox"
[[entry]]
id = "both"
queue = "inbox"
label = "Both"
description = "One and two"
route = [{ copy = "one" }, { copy = "two" }, { release = true }]
[[entry]]
id = "only-three"
queue = "inbox"
label = "Only three"
description = "Three"
route = [{ copy = "three" }, { release = true }]
[[entry]]
id = "all"
queue = "inbox"
label = "All"
description = "One, two and three"
route = [{ copy = "one" }, { copy = "two" }, { copy = "three" }, { release = true }]
"#;

impl World {
    fn new() -> Self {
        Self::with("", "", "")
    }

    /// With these settings for `one`, `two` and `three`, where `$` is the root.
    fn with(one: &str, two: &str, three: &str) -> Self {
        let (log, guard) = Log::capture();
        let root = tempfile::tempdir().unwrap();
        for folder in ["data", "one", "two", "three", "staging"] {
            fs::create_dir(root.path().join(folder)).unwrap();
        }
        // For the destinations whose marker is in the folder above.
        fs::write(root.path().join(".watched"), b"").unwrap();
        let store = Arc::new(Store::open(&root.path().join("data")).unwrap());
        let files = Fake::default();
        let (executor, _) = Executor::with(store.clone(), Arc::new(files.clone()), TIMING);
        *files.stop.lock().unwrap() = executor.stopping.clone();
        let world = Self {
            root,
            store,
            executor,
            files,
            log,
            _guard: guard,
        };
        world
            .activate(&world.configuration(one, two, three))
            .unwrap();
        world
    }

    fn configuration(&self, one: &str, two: &str, three: &str) -> String {
        let mut text = "schema = 1\n".to_owned();
        for (id, settings) in [("one", one), ("two", two), ("three", three)] {
            text += &format!(
                "[[destination]]\nid = \"{id}\"\npath = \"$/{id}\"\ncopy_timeout = 10\n{settings}\n"
            );
        }
        (text + ENTRIES).replace('$', self.root.path().to_str().unwrap())
    }

    fn activate(&self, text: &str) -> Result<(), ActivationError> {
        let actor = ConfigActor::from(PersonActor::local());
        self.store
            .activate_revision(text, Source::Import, None, &actor)
            .map(|_| ())
    }

    fn path(&self, name: &str) -> PathBuf {
        self.root.path().join(name)
    }

    /// The files of a folder, in order.
    fn names(&self, folder: &str) -> Vec<String> {
        let entries = fs::read_dir(self.path(folder)).unwrap();
        let mut names: Vec<_> = entries
            .map(|entry| entry.unwrap().file_name().into_string().unwrap())
            .collect();
        names.sort();
        names
    }

    fn read(&self, path: &str) -> Vec<u8> {
        fs::read(self.path(path)).unwrap()
    }

    fn document(&self) -> String {
        add_file(&self.store, NAME, CONTENT)
    }

    fn submit(&self, document: &str, entry: &str, decisions: Decisions) -> Ticket {
        let active = self.store.active().unwrap().unwrap();
        let config = active.config.as_ref().unwrap();
        let entry = config.entries.iter().find(|one| one.id == entry).unwrap();
        let desk = self.executor.desk();
        taken(desk.submit(document, entry, decisions, PersonActor::local(), None))
    }

    fn choose(&mut self, document: &str, entry: &str, decisions: Decisions) -> (Outcome, String) {
        let ticket = self.submit(document, entry, decisions);
        self.executor.tick();
        (ticket.outcome().unwrap(), ticket.routing_id)
    }

    /// Runs a routing that begins, and returns what the store tells of it.
    fn route(&mut self, document: &str, entry: &str) -> Detail {
        self.route_with(document, entry, Decisions::default())
    }

    fn route_with(&mut self, document: &str, entry: &str, decisions: Decisions) -> Detail {
        let (outcome, id) = self.choose(document, entry, decisions);
        assert_eq!(outcome, Outcome::Ended);
        self.store.routing(&id).unwrap().unwrap()
    }

    /// What a new process makes of the same folders.
    fn restart(&mut self) {
        let store = Arc::new(Store::open(&self.path("data")).unwrap());
        let (executor, _) = Executor::with(store.clone(), Arc::new(self.files.clone()), TIMING);
        *self.files.stop.lock().unwrap() = executor.stopping.clone();
        self.store = store;
        self.executor = executor;
        self.executor.recover().unwrap();
    }

    fn state(&self, document: &str) -> String {
        let query = "SELECT state FROM documents WHERE id = ?1";
        raw(self.store.data_folder())
            .query_row(query, [document], |row| row.get(0))
            .unwrap()
    }

    /// The data of the events of a kind.
    fn events(&self, kind: &str) -> Vec<Value> {
        raw(self.store.data_folder())
            .prepare("SELECT data FROM journal_events WHERE kind = ?1 ORDER BY id")
            .unwrap()
            .query_map([kind], |row| row.get::<_, String>(0))
            .unwrap()
            .map(|data| serde_json::from_str(&data.unwrap()).unwrap())
            .collect()
    }

    /// The data of the events of this kind about the incidents of this one.
    fn incident_events(&self, event: &str, kind: IncidentKind) -> Vec<Value> {
        let mut events = self.events(event);
        events.retain(|event| event["kind"] == kind.as_str());
        events
    }

    /// The destination, state and origin of every copy.
    fn copies(&self, document: &str) -> Vec<(String, CopyState, bool)> {
        let copies = self.store.copies(document).unwrap();
        copies
            .into_iter()
            .map(|copy| (copy.destination_id, copy.state, copy.already_present))
            .collect()
    }

    fn is_partly_delivered(&self, document: &str) -> bool {
        match self.store.find_document(document).unwrap().unwrap() {
            DocumentPlace::InQueue(document) => document.partly_delivered,
            _ => false,
        }
    }

    /// Leaves the document with its copy in `one`, and none in `two`.
    fn partly_deliver(&mut self) -> String {
        let document = self.document();
        self.files.plan(fail_publish("two", libc_eio()));
        assert_eq!(
            self.route(&document, "both").routing.state,
            RoutingState::Failed
        );
        self.files.clear();
        assert!(self.is_partly_delivered(&document));
        document
    }
}

impl Drop for World {
    fn drop(&mut self) {
        if !thread::panicking() {
            let log = self.log.text();
            let root = self.root.path().to_str().unwrap();
            assert!(!log.contains("secret") && !log.contains(root), "{log}");
        }
    }
}

fn taken(submission: Result<Submission, crate::store::Error>) -> Ticket {
    match submission.unwrap() {
        Submission::Taken(ticket) => ticket,
        other => panic!("{other:?}"),
    }
}

fn libc_eio() -> i32 {
    rustix::io::Errno::IO.raw_os_error()
}

fn is_in(path: &Path, folder: &str) -> bool {
    path.parent().is_some_and(|parent| parent.ends_with(folder))
}

fn fail_publish(folder: &'static str, errno: i32) -> impl FnMut(Op, &Path) -> Option<Fault> {
    move |op, path| (op == Op::Publish && is_in(path, folder)).then_some(Fault::Errno(errno))
}

fn decisions(copies: &[(&str, CopyChoice)]) -> Decisions {
    Decisions {
        confirm_hold: false,
        copies: copies
            .iter()
            .map(|(id, choice)| ((*id).to_owned(), *choice))
            .collect::<BTreeMap<_, _>>(),
        ..Decisions::default()
    }
}

/// The place of a copy that goes into the folder of the destination itself.
fn at(destination: &str) -> Spot {
    Spot {
        destination_id: destination.to_owned(),
        folder: None,
    }
}

fn present(destination: &str) -> (String, CopyState, bool) {
    (destination.to_owned(), CopyState::Present, false)
}

#[test]
fn routed_only_after_all_verified() {
    let mut world = World::with("", "consumer = \"takes\"\nstaging = \"$/staging\"", "");
    let document = world.document();
    let person = PersonActor::local();
    world.store.claim(&document, person.actor()).unwrap();
    let routed = world.route(&document, "both");
    assert_eq!(routed.routing.state, RoutingState::Done);
    assert_eq!(world.state(&document), "routed");
    for folder in ["one", "two"] {
        assert_eq!(world.names(folder), [NAME]);
        assert_eq!(world.read(&format!("{folder}/{NAME}")), CONTENT);
    }
    assert!(world.names("staging").is_empty());
    let parts = world.files.calls(Op::Create);
    assert!(is_in(&parts[0], "one") && is_in(&parts[1], "staging"));
    assert!(parts.iter().all(|part| {
        let name = part.file_name().unwrap().to_str().unwrap();
        name.starts_with(".pointsman-") && name.ends_with(".part")
    }));
    // The consumer that takes files gets its copy first, though it is listed last.
    let published = world.files.calls(Op::Publish);
    assert!(is_in(&published[0], "two") && is_in(&published[1], "one"));

    let copy = |id: &str| {
        json!({"destination_id": id, "final_name": NAME, "already_present": false,
            "delivered_earlier": false})
    };
    let done = [json!({"copies": [copy("one"), copy("two")]})];
    assert_eq!(world.events("routing.done"), done);
    let started = json!({"queue_id": "inbox", "entry_id": "both", "entry_label": "Both",
        "skipped": []});
    assert_eq!(world.events("routing.started"), [started]);
    // The original stays.
    let original = world.store.documents_folder().join(&document);
    assert_eq!(fs::read(original).unwrap(), CONTENT);
    // One triage time, and nothing that tells whose or of what.
    let counted: (i64, i64) = raw(world.store.data_folder())
        .query_row(
            "SELECT COUNT(*), SUM(count) FROM triage_time_counts",
            [],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .unwrap();
    assert_eq!(counted, (1, 1));
    let not_queued = world.choose(&document, "both", Decisions::default()).0;
    assert_eq!(not_queued, Outcome::NotStarted(NotStarted::NotQueued));
}

#[test]
fn stage_fails_second_destination() {
    let mut world = World::new();
    let document = world.document();
    let mut writes = 0;
    world.files.plan(move |op, _| {
        writes += i32::from(op == Op::Write);
        (op == Op::Write && writes == 2).then_some(Fault::Errno(28))
    });
    let failed = world.route(&document, "both");
    assert_eq!(failed.routing.state, RoutingState::Failed);
    assert_eq!(failed.routing.reason.as_deref(), Some("io_error"));
    assert!(world.names("one").is_empty() && world.names("two").is_empty());
    assert_eq!(world.state(&document), "queued");
    assert!(!world.is_partly_delivered(&document));
    let event = json!({"failed_step": 1, "destination_id": "two", "code": "io_error",
        "phase": "stage", "removed": [], "kept": [], "uncertain": []});
    assert_eq!(world.events("routing.failed"), [event]);
}

#[test]
fn publish_fails_copy_kept_without_leave() {
    let mut world = World::new();
    let document = world.partly_deliver();
    assert_eq!(world.names("one"), [NAME]);
    assert!(world.names("two").is_empty());
    assert_eq!(world.state(&document), "queued");
    assert_eq!(world.copies(&document), [present("one")]);
    let event = &world.events("routing.failed")[0];
    assert_eq!(event["phase"], "publish");
    let kept = json!([{"destination_id": "one", "final_name": NAME, "why": "not_allowed"}]);
    assert_eq!(event["kept"], kept);
    assert_eq!(event["removed"], json!([]));
    assert_eq!(world.store.waiting().unwrap()["inbox"].partial, 1);
}

#[test]
fn publish_fails_copy_removed_with_leave() {
    let mut world = World::with("allow_delete = true", "", "");
    let document = world.document();
    world.files.plan(fail_publish("two", libc_eio()));
    world.route(&document, "both");
    assert!(world.names("one").is_empty() && world.names("two").is_empty());
    let removed = [("one".to_owned(), CopyState::Removed, false)];
    assert_eq!(world.copies(&document), removed);
    assert!(!world.is_partly_delivered(&document));
    assert_eq!(world.events("routing.failed")[0]["removed"], json!(["one"]));
    assert_eq!(
        world.events("copy.removed")[0]["confirmed_by_person"],
        false
    );

    // Nothing is delivered, so both receive it now.
    world.files.clear();
    world.route(&document, "both");
    assert_eq!(world.names("one"), [NAME]);
    assert_eq!(world.state(&document), "routed");
}

#[test]
fn a_copy_taken_or_changed_before_the_failure_is_not_removed() {
    for change in [None, Some("other")] {
        let mut world = World::with("allow_delete = true", "", "");
        let document = world.document();
        let copy = world.path("one").join(NAME);
        world.files.plan(move |op, path| {
            if op != Op::Publish || !is_in(path, "two") {
                return None;
            }
            match change {
                None => fs::remove_file(&copy).unwrap(),
                Some(content) => fs::write(&copy, content).unwrap(),
            }
            Some(Fault::Errno(libc_eio()))
        });
        world.route(&document, "both");
        let (state, why) = match change {
            None => (CopyState::Gone, "missing"),
            Some(_) => (CopyState::Changed, "changed"),
        };
        assert_eq!(world.copies(&document), [("one".to_owned(), state, false)]);
        assert_eq!(world.events("routing.failed")[0]["kept"][0]["why"], why);
        assert!(
            world.is_partly_delivered(&document),
            "delivered all the same"
        );
        if let Some(content) = change {
            assert_eq!(world.read(&format!("one/{NAME}")), content.as_bytes());
        }
    }
}

#[test]
fn publish_order_takes_first() {
    let mut world = World::with("consumer = \"keeps\"", "consumer = \"takes\"", "");
    let document = world.document();
    world.files.plan(fail_publish("one", libc_eio()));
    world.route(&document, "both");
    assert_eq!(world.names("two"), [NAME]);
    assert!(world.names("one").is_empty());
    assert_eq!(world.copies(&document), [present("two")]);
}

#[test]
fn already_present_never_deleted() {
    let mut world = World::with("allow_delete = true", "", "");
    let document = world.document();
    fs::write(world.path("one").join(NAME), CONTENT).unwrap();
    let inode = fs::metadata(world.path("one").join(NAME)).unwrap().ino();
    world.files.plan(fail_publish("two", libc_eio()));
    let failed = world.route(&document, "both");
    assert_eq!(failed.lines[0].step, StepState::AlreadyPresent);
    let found = [("one".to_owned(), CopyState::Present, true)];
    assert_eq!(world.copies(&document), found);

    // Neither does a person have it removed.
    world.files.clear();
    let id = &world.store.copies(&document).unwrap()[0].id;
    let person = PersonActor::local();
    let answer = world.executor.desk().remove_copy(&document, id, &person);
    assert!(matches!(answer.unwrap(), RemovalAnswer::Done));
    assert_eq!(world.copies(&document)[0].1, CopyState::Present);
    assert_eq!(world.names("one"), [NAME], "and no temporary file");
    let found = fs::metadata(world.path("one").join(NAME)).unwrap().ino();
    assert_eq!(found, inode);
}

#[test]
fn reroute_delivers_only_missing() {
    let mut world = World::new();
    let document = world.partly_deliver();
    let done = world.route(&document, "both");
    assert_eq!(done.routing.state, RoutingState::Done);
    assert!(done.routing.only_missing);
    assert_eq!(world.names("one"), [NAME], "no second file");
    assert_eq!(world.names("two"), [NAME]);
    assert_eq!(world.files.calls(Op::Create).len(), 1);
    let copies = &world.events("routing.done")[0]["copies"];
    assert_eq!(copies[0]["delivered_earlier"], true);
    assert_eq!(copies[1]["delivered_earlier"], false);
    assert_eq!(
        world.events("routing.started")[1]["skipped"],
        json!(["one"])
    );
}

#[test]
fn a_delivered_copy_that_is_gone_or_changed_is_not_delivered_again() {
    for (change, state, kind) in [
        (None, CopyState::Gone, "copy.gone"),
        (Some("other"), CopyState::Changed, "copy.changed"),
    ] {
        let mut world = World::new();
        let document = world.partly_deliver();
        let copy = world.path("one").join(NAME);
        match change {
            None => fs::remove_file(&copy).unwrap(),
            Some(content) => fs::write(&copy, content).unwrap(),
        }
        let done = world.route(&document, "both");
        assert_eq!(done.routing.state, RoutingState::Done);
        assert_eq!(world.files.calls(Op::Create).len(), 1);
        assert_eq!(world.events(kind).len(), 1);
        let copies = world.copies(&document);
        assert_eq!(copies, [("one".to_owned(), state, false), present("two")]);
        assert_eq!(world.names("one").len(), usize::from(change.is_some()));
    }
}

#[test]
fn a_document_delivered_everywhere_is_done_without_a_copy() {
    let mut world = World::new();
    let document = world.partly_deliver();
    // The entry lost its missing destination since.
    let text = world.configuration("", "", "").replace(
        "route = [{ copy = \"one\" }, { copy = \"two\" }, { release",
        "route = [{ copy = \"one\" }, { release",
    );
    world.activate(&text).unwrap();
    let done = world.route(&document, "both");
    assert_eq!(done.routing.state, RoutingState::Done);
    assert!(world.files.calls(Op::Create).is_empty());
    assert_eq!(world.state(&document), "routed");
}

#[test]
fn other_entry_requires_decision() {
    let mut world = World::new();
    let document = world.partly_deliver();
    let events = world.events("routing.started").len();
    let refused = world
        .choose(&document, "only-three", Decisions::default())
        .0;
    assert_eq!(refused, Outcome::NotStarted(NotStarted::CopyUndecided));
    assert_eq!(world.events("routing.started").len(), events);
    assert_eq!(world.copies(&document), [present("one")]);
    assert_eq!(world.state(&document), "queued");
    // An entry that covers the copy asks nothing.
    assert_eq!(
        world.route(&document, "all").routing.state,
        RoutingState::Done
    );
    assert_eq!(world.names("one"), [NAME]);
}

#[test]
fn a_copy_that_another_entry_leaves_out_is_left_or_removed() {
    for (choice, state, kind) in [
        (CopyChoice::Leave, CopyState::Left, "copy.left"),
        (CopyChoice::Remove, CopyState::Removed, "copy.removed"),
    ] {
        let mut world = World::new();
        let document = world.partly_deliver();
        let id = world.store.copies(&document).unwrap()[0].id.clone();
        // A refused routing deletes nothing and decides nothing.
        fs::rename(world.path("three"), world.path("away")).unwrap();
        let refused = world.route_with(&document, "only-three", decisions(&[(&id, choice)]));
        assert_eq!(refused.routing.state, RoutingState::Refused);
        assert_eq!(world.copies(&document), [present("one")]);
        assert_eq!(world.names("one"), [NAME]);

        fs::rename(world.path("away"), world.path("three")).unwrap();
        let done = world.route_with(&document, "only-three", decisions(&[(&id, choice)]));
        assert_eq!(done.routing.state, RoutingState::Done);
        let copies = [("one".to_owned(), state, false), present("three")];
        assert_eq!(world.copies(&document), copies);
        let kept = usize::from(choice == CopyChoice::Leave);
        assert_eq!(world.names("one").len(), kept);
        assert_eq!(world.events(kind).len(), 1);
    }
}

#[test]
fn a_copy_that_cannot_be_removed_stops_the_routing_before_any_copy() {
    let mut world = World::new();
    let document = world.partly_deliver();
    let id = world.store.copies(&document).unwrap()[0].id.clone();
    world
        .files
        .plan(|op, _| (op == Op::SetAside).then_some(Fault::Errno(13)));
    let remove = decisions(&[(&id, CopyChoice::Remove)]);
    let failed = world.route_with(&document, "only-three", remove.clone());
    assert_eq!(failed.routing.state, RoutingState::Failed);
    assert_eq!(failed.routing.reason_spot, Some(at("one")));
    assert_eq!(world.names("one"), [NAME]);
    assert!(world.names("three").is_empty());
    assert_eq!(world.copies(&document), [present("one")]);
    world.files.clear();
    world.route_with(&document, "only-three", remove);
    assert!(world.names("one").is_empty());
}

#[test]
fn confirmed_removal_only_if_unchanged() {
    let person = PersonActor::local();
    for (change, state) in [
        (None, CopyState::Removed),
        (Some(None), CopyState::Gone),
        (Some(Some("other")), CopyState::Changed),
    ] {
        let mut world = World::new();
        let document = world.partly_deliver();
        let copy = world.path("one").join(NAME);
        match change {
            None => {}
            Some(None) => fs::remove_file(&copy).unwrap(),
            Some(Some(content)) => fs::write(&copy, content).unwrap(),
        }
        let id = world.store.copies(&document).unwrap()[0].id.clone();
        let desk = world.executor.desk();
        desk.remove_copy(&document, &id, &person).unwrap();
        assert_eq!(world.copies(&document), [("one".to_owned(), state, false)]);
        match state {
            CopyState::Changed => assert_eq!(world.read(&format!("one/{NAME}")), b"other"),
            _ => assert!(world.names("one").is_empty()),
        }
        assert_eq!(
            world.is_partly_delivered(&document),
            state != CopyState::Removed
        );
        let removed = world.events("copy.removed");
        assert_eq!(removed.len(), usize::from(state == CopyState::Removed));
        assert!(
            removed
                .iter()
                .all(|event| event["confirmed_by_person"] == true)
        );
        // Again, or for a document that does not have it: nothing more.
        desk.remove_copy(&document, &id, &person).unwrap();
        let unknown = desk.remove_copy(&world.document(), &id, &person).unwrap();
        assert!(matches!(unknown, RemovalAnswer::NotFound));
    }
}

#[test]
fn a_removal_on_a_share_that_is_gone_or_hangs_tells_nothing() {
    let mut world = World::with("marker = \".mounted\"", "", "");
    fs::write(world.path("one/.mounted"), "").unwrap();
    let document = world.partly_deliver();
    let id = world.store.copies(&document).unwrap()[0].id.clone();
    let person = PersonActor::local();
    let failed = |world: &World| {
        let answer = world.executor.desk().remove_copy(&document, &id, &person);
        matches!(answer.unwrap(), RemovalAnswer::Done)
            && world.copies(&document) == [present("one")]
    };
    fs::rename(world.path("one"), world.path("away")).unwrap();
    fs::create_dir(world.path("one")).unwrap();
    assert!(failed(&world));
    assert_eq!(world.copies(&document), [present("one")]);

    fs::remove_dir(world.path("one")).unwrap();
    fs::rename(world.path("away"), world.path("one")).unwrap();
    world.files.plan(|op, path| {
        let hangs = op == Op::SetAside && is_in(path, "one");
        hangs.then_some(Fault::Slow(PAST_A_PAGE))
    });
    assert!(failed(&world));
    // The call that hangs may still do it: nothing is asked of the copy meanwhile.
    world.files.clear();
    assert!(failed(&world));
    let uncertain = world.choose(&document, "both", Decisions::default()).0;
    let expected = NotStarted::Uncertain(vec![at("one")]);
    assert_eq!(uncertain, Outcome::NotStarted(expected));
    wait_until(|| {
        world
            .names("one")
            .iter()
            .any(|name| name.contains("removed"))
    });
    wait_until(|| {
        !matches!(
            world.choose(&document, "both", Decisions::default()).0,
            Outcome::NotStarted(_)
        )
    });
    // The copy was removed after all, so both get it now.
    let copies = world.copies(&document);
    assert_eq!(copies[0], ("one".to_owned(), CopyState::Removed, false));
    assert_eq!(world.names("one"), [".mounted", NAME]);
    assert_eq!(world.state(&document), "routed");
}

/// Has the first copy of a document removed by a person.
fn remove(world: &World, document: &str) {
    let id = world.store.copies(document).unwrap()[0].id.clone();
    let person = PersonActor::local();
    let answer = world.executor.desk().remove_copy(document, &id, &person);
    assert!(matches!(answer.unwrap(), RemovalAnswer::Done));
}

#[test]
fn a_second_removal_first_settles_the_one_that_did_not_answer() {
    let mut world = World::new();
    let document = world.partly_deliver();
    world
        .files
        .plan(|op, _| (op == Op::SetAside).then_some(Fault::Slow(PAST_A_PAGE)));
    remove(&world, &document);
    assert_eq!(world.copies(&document), [present("one")]);
    assert_eq!(world.executor.desk().health().abandoned, 1);
    // The rename happens after the deadline.
    wait_until(|| world.executor.desk().health().abandoned == 0);
    assert!(world.names("one")[0].contains("removed"));
    world.files.clear();
    removed_at_the_second_demand(&mut world, &document);
}

#[test]
fn a_second_removal_first_settles_the_one_that_a_stop_cut_short() {
    let mut world = World::new();
    let document = world.partly_deliver();
    let database = raw(world.store.data_folder());
    database
        .execute_batch(
            "CREATE TRIGGER crash BEFORE UPDATE ON copies
             BEGIN SELECT RAISE(ABORT, 'crash'); END",
        )
        .unwrap();
    let id = world.store.copies(&document).unwrap()[0].id.clone();
    let person = PersonActor::local();
    let desk = world.executor.desk();
    assert!(desk.remove_copy(&document, &id, &person).is_err());
    database.execute_batch("DROP TRIGGER crash").unwrap();
    assert!(world.names("one")[0].contains("removed"));
    world.restart();
    removed_at_the_second_demand(&mut world, &document);
}

fn removed_at_the_second_demand(world: &mut World, document: &str) {
    remove(world, document);
    let removed = ("one".to_owned(), CopyState::Removed, false);
    assert_eq!(world.copies(document), [removed]);
    assert!(world.names("one").is_empty());
    assert!(world.store.leftover_parts().unwrap().is_empty());
    assert_eq!(world.events("routing.settled")[0]["state"], "removed");
    world.route(document, "both");
    assert_eq!(world.names("one"), [NAME]);
    assert_eq!(world.names("two"), [NAME]);
}

#[test]
fn a_copy_to_remove_goes_through_the_staging_folder() {
    let mut world = World::with("staging = \"$/staging\"", "", "");
    let document = world.partly_deliver();
    let asides = Arc::new(Mutex::new(Vec::new()));
    let (seen, staging) = (asides.clone(), world.path("staging"));
    world.files.plan(move |op, path| {
        if op == Op::Remove && path.exists() {
            seen.lock().unwrap().push(path.to_owned());
        }
        (op == Op::Remove).then_some(Fault::Errno(5))
    });
    remove(&world, &document);
    assert!(world.names("one").is_empty());
    let asides = asides.lock().unwrap().clone();
    assert!(asides.len() == 1 && asides[0].parent() == Some(&staging));
    assert_eq!(world.names("staging").len(), 1);
    // The start finds what was left there.
    world.files.clear();
    world.restart();
    assert!(world.names("staging").is_empty());
    assert!(world.store.leftover_parts().unwrap().is_empty());
}

#[test]
fn a_missing_staging_folder_never_says_that_a_copy_is_gone() {
    let mut world = World::with("staging = \"$/staging\"", "", "");
    let document = world.partly_deliver();
    // Nothing can move: the copy stays.
    fs::rename(world.path("staging"), world.path("away")).unwrap();
    remove(&world, &document);
    assert_eq!(world.names("one"), [NAME]);
    assert_eq!(world.copies(&document), [present("one")]);
    assert!(world.store.unsettled_steps(&document).unwrap().is_empty());
    fs::rename(world.path("away"), world.path("staging")).unwrap();

    // The copy moved, and its folder goes before anything is recorded.
    world
        .files
        .plan(|op, _| (op == Op::SetAside).then_some(Fault::Slow(PAST_A_PAGE)));
    remove(&world, &document);
    wait_until(|| world.executor.desk().health().abandoned == 0);
    world.files.clear();
    assert_eq!(world.names("staging").len(), 1);
    fs::rename(world.path("staging"), world.path("away")).unwrap();
    remove(&world, &document);
    assert_eq!(world.copies(&document), [present("one")]);
    world.restart();
    let uncertain = world.choose(&document, "both", Decisions::default()).0;
    let expected = NotStarted::Uncertain(vec![at("one")]);
    assert_eq!(uncertain, Outcome::NotStarted(expected));

    fs::rename(world.path("away"), world.path("staging")).unwrap();
    remove(&world, &document);
    assert_eq!(world.copies(&document)[0].1, CopyState::Removed);
    assert!(world.names("staging").is_empty());
}

fn wait_until(mut condition: impl FnMut() -> bool) {
    let deadline = Instant::now() + Duration::from_secs(30);
    while !condition() {
        assert!(Instant::now() < deadline, "it never happened");
        thread::sleep(Duration::from_millis(10));
    }
}

#[test]
fn verify_mismatch_never_publishes() {
    let mut world = World::new();
    let document = world.document();
    world
        .files
        .plan(|op, path| (op == Op::ReadBack && is_in(path, "two")).then_some(Fault::Corrupt));
    let failed = world.route(&document, "both");
    assert_eq!(failed.routing.reason.as_deref(), Some("verify_mismatch"));
    assert!(world.files.calls(Op::Publish).is_empty());
    assert!(world.names("one").is_empty() && world.names("two").is_empty());
    assert_eq!(world.state(&document), "queued");
}

#[test]
fn a_document_without_its_stored_file_is_not_copied() {
    for damage in [true, false] {
        let mut world = World::new();
        let document = world.document();
        let stored = world.store.documents_folder().join(&document);
        if damage {
            fs::write(stored, "damaged").unwrap();
        } else {
            fs::remove_file(stored).unwrap();
        }
        let failed = world.route(&document, "both");
        assert_eq!(failed.routing.reason.as_deref(), Some("source_unreadable"));
        assert_eq!(failed.routing.reason_spot, None);
        assert_eq!(failed.end["destination_id"], Value::Null);
        assert_eq!(failed.end["failed_step"], 0);
        assert!(world.names("one").is_empty());
    }
}

#[test]
fn held_routes_only_with_confirmation() {
    let mut world = World::new();
    let first = world.partly_deliver();
    let held = world.document();
    assert_eq!(world.state(&held), "held");
    let refused = world.choose(&held, "both", Decisions::default()).0;
    assert_eq!(refused, Outcome::NotStarted(NotStarted::HoldUnconfirmed));
    assert!(world.events("document.confirmed").is_empty());

    let confirm = Decisions {
        confirm_hold: true,
        ..Decisions::default()
    };
    let done = world.route_with(&held, "only-three", confirm);
    assert_eq!(done.routing.state, RoutingState::Done);
    assert_eq!(done.routing.confirmed_by.as_deref(), Some("local"));
    let confirmed = world.events("document.confirmed");
    assert_eq!(confirmed, [json!({"reason": "duplicate"})]);
    assert!(
        world.is_partly_delivered(&first),
        "the other one is untouched"
    );
}

#[test]
fn one_confirmation_covers_a_hold_and_the_delivered_copies() {
    let mut world = World::new();
    let document = world.partly_deliver();
    raw(world.store.data_folder())
        .execute(
            "UPDATE documents SET state = 'held', held_reason = 'restored' WHERE id = ?1",
            [&document],
        )
        .unwrap();
    let id = world.store.copies(&document).unwrap()[0].id.clone();
    let mut both = decisions(&[(&id, CopyChoice::Leave)]);
    let refused = world.choose(&document, "only-three", both.clone()).0;
    assert_eq!(refused, Outcome::NotStarted(NotStarted::HoldUnconfirmed));
    both.confirm_hold = true;
    world.route_with(&document, "only-three", both);
    assert_eq!(world.state(&document), "routed");
    assert_eq!(
        world.events("document.confirmed"),
        [json!({"reason": "restored"})]
    );
}

/// Routes to both destinations and expects a refusal that creates nothing.
fn refused(world: &mut World, reasons: &Value) {
    let document = world.document();
    let refused = world.route(&document, "both");
    assert_eq!(refused.routing.state, RoutingState::Refused);
    assert_eq!(refused.end["reasons"], *reasons);
    assert_eq!(world.state(&document), "queued");
    assert!(world.files.calls(Op::Create).is_empty());
    assert!(world.store.leftover_parts().unwrap().is_empty());
}

#[test]
fn missing_destination_refused() {
    let mut world = World::new();
    fs::remove_dir(world.path("two")).unwrap();
    refused(
        &mut world,
        &json!([{"destination_id": "two", "code": "missing"}]),
    );

    // Every one that is not ready is named.
    let mut world = World::new();
    fs::remove_dir(world.path("one")).unwrap();
    fs::write(world.path("one"), "").unwrap();
    fs::remove_dir(world.path("two")).unwrap();
    let reasons = json!([{"destination_id": "one", "code": "not_a_directory"},
        {"destination_id": "two", "code": "missing"}]);
    refused(&mut world, &reasons);
}

#[test]
fn a_destination_that_has_its_copy_is_checked_too() {
    let mut world = World::new();
    let document = world.partly_deliver();
    fs::rename(world.path("one"), world.path("away")).unwrap();
    let refused = world.route(&document, "both");
    assert_eq!(refused.routing.state, RoutingState::Refused);
    assert!(world.names("two").is_empty());
    assert_eq!(
        world.copies(&document),
        [present("one")],
        "nothing is concluded"
    );
}

#[test]
fn missing_marker_refused() {
    let reasons = json!([{"destination_id": "two", "code": "marker_missing"}]);
    let mut world = World::with("", "marker = \".mounted\"", "");
    refused(&mut world, &reasons);

    let mut world = World::with("", "marker = \".mounted\"\nmarker_in_parent = true", "");
    fs::write(world.path("two/.mounted"), "").unwrap();
    refused(&mut world, &reasons);
    fs::write(world.path(".mounted"), "").unwrap();
    let document = add_file(&world.store, NAME, b"another");
    assert_eq!(
        world.route(&document, "both").routing.state,
        RoutingState::Done
    );
}

#[test]
fn readonly_destination_refused() {
    let mut world = World::new();
    let set = |mode| fs::set_permissions(world.path("two"), fs::Permissions::from_mode(mode));
    set(0o555).unwrap();
    if File::create(world.path("two/probe")).is_ok() {
        // As root every folder is writable.
        return;
    }
    refused(
        &mut world,
        &json!([{"destination_id": "two", "code": "not_writable"}]),
    );
    fs::set_permissions(world.path("two"), fs::Permissions::from_mode(0o755)).unwrap();
}

#[test]
fn staging_other_mount_refused() {
    let reasons = json!([{"destination_id": "two", "code": "staging_unusable"}]);
    let mut world = World::with("", "staging = \"$/staging\"", "");
    let staging = fs::canonicalize(world.path("staging")).unwrap();
    let mounts = format!(
        "1 0 8:1 / / rw - ext4 x rw\n2 1 8:1 / {} rw - ext4 x rw\n",
        staging.display()
    );
    *world.files.mounts.lock().unwrap() = Some(mounts);
    refused(&mut world, &reasons);

    let mut world = World::with("", "staging = \"$/staging\"", "");
    fs::remove_dir(world.path("staging")).unwrap();
    refused(&mut world, &reasons);
}

#[test]
fn a_destination_check_that_hangs_fails_the_routing() {
    let mut world = World::new();
    let document = world.document();
    world.files.plan(|op, path| {
        (op == Op::IsFolder && path.ends_with("two")).then_some(Fault::Slow(TOO_LONG))
    });
    let failed = world.route(&document, "both");
    assert_eq!(failed.routing.state, RoutingState::Failed);
    assert_eq!(failed.routing.reason.as_deref(), Some("timeout"));
    assert_eq!(failed.routing.reason_spot, Some(at("two")));
    assert_eq!(failed.end["destination_id"], "two");
    assert_eq!(failed.end["failed_step"], Value::Null);
    assert_eq!(failed.lines[1].step, StepState::Planned);
    assert!(world.files.calls(Op::Create).is_empty());
}

#[test]
fn no_routing_starts_with_an_invalid_configuration() {
    let mut world = World::new();
    let document = world.document();
    let ticket = world.submit(&document, "both", Decisions::default());
    raw(world.store.data_folder())
        .execute(
            "INSERT INTO config_revisions SELECT 'x', 2, 1, 'schema = 99', 'cli', 'system', 'cli',
                 created_at FROM config_revisions",
            [],
        )
        .unwrap();
    world.executor.tick();
    let expected = Outcome::NotStarted(NotStarted::ConfigInvalid);
    assert_eq!(ticket.outcome(), Some(expected));
    assert!(world.events("routing.started").is_empty());
    assert_eq!(world.state(&document), "queued");
    // A page that polls finds the answer for a while.
    let kept = world.executor.desk().ticket_of(&ticket.routing_id).unwrap();
    assert_eq!(kept.outcome(), ticket.outcome());
}

#[test]
fn existing_name_never_overwritten() {
    let mut world = World::new();
    let document = world.document();
    fs::write(world.path("one").join(NAME), "other").unwrap();
    fs::write(world.path("one/secret scan (2).pdf"), "another").unwrap();
    let done = world.route(&document, "both");
    assert_eq!(done.routing.state, RoutingState::Done);
    let names = ["secret scan (2).pdf", "secret scan (3).pdf", NAME];
    assert_eq!(world.names("one"), names);
    assert_eq!(world.read(&format!("one/{NAME}")), b"other");
    assert_eq!(world.read("one/secret scan (2).pdf"), b"another");
    assert_eq!(world.read("one/secret scan (3).pdf"), CONTENT);
}

#[test]
fn a_folder_or_a_link_with_the_name_is_other_content() {
    let mut world = World::new();
    let document = world.document();
    fs::create_dir(world.path("one").join(NAME)).unwrap();
    let target = world.path("target");
    fs::write(&target, CONTENT).unwrap();
    std::os::unix::fs::symlink(&target, world.path("two").join(NAME)).unwrap();
    assert_eq!(
        world.route(&document, "both").routing.state,
        RoutingState::Done
    );
    for folder in ["one", "two"] {
        assert_eq!(world.names(folder), ["secret scan (2).pdf", NAME]);
    }
}

#[test]
fn name_taken_refuse_policy() {
    let mut world = World::with("", "on_name_taken = \"refuse\"", "");
    let document = world.document();
    fs::write(world.path("two").join(NAME), "other").unwrap();
    let failed = world.route(&document, "both");
    assert_eq!(failed.routing.reason.as_deref(), Some("name_taken"));
    assert_eq!(failed.end["final_name"], NAME);
    assert_eq!(world.names("two"), [NAME]);
    assert_eq!(world.read(&format!("two/{NAME}")), b"other");
}

#[test]
fn ninety_nine_names_are_tried() {
    let mut world = World::new();
    // Each name is recorded in the database: a slow machine needs more than 300 ms.
    let text = world.configuration("", "", "");
    let text = text.replace("copy_timeout = 10", "copy_timeout = 1000");
    world.activate(&text).unwrap();
    let document = world.document();
    for number in 1..=99 {
        let name = super::fs::candidate(NAME, number);
        std::fs::write(world.path("three").join(name), "other").unwrap();
    }
    let failed = world.route(&document, "only-three");
    assert_eq!(failed.routing.reason.as_deref(), Some("name_exhausted"));
    assert_eq!(world.names("three").len(), 99);
}

#[test]
fn rename_unsupported_fails_publish() {
    for errno in [22, 18, 38, 1] {
        let mut world = World::new();
        let document = world.document();
        world.files.plan(fail_publish("two", errno));
        let failed = world.route(&document, "both");
        assert_eq!(
            failed.routing.reason.as_deref(),
            Some("publish_unsupported")
        );
        assert!(world.names("two").is_empty());
        assert_eq!(world.copies(&document), [present("one")]);
        let links = fs::metadata(world.path("one").join(NAME)).unwrap().nlink();
        assert_eq!(links, 1);
        assert_eq!(world.state(&document), "queued");
    }
}

#[test]
fn mode_and_group_are_set_or_the_copy_fails() {
    // The group of the process: the one of a new folder.
    let group = fs::metadata(tempfile::tempdir().unwrap().path())
        .unwrap()
        .gid();
    let settings = format!("file_mode = \"0640\"\nfile_group = {group}");
    let mut world = World::with(&settings, "", "");
    let document = world.document();
    world.route(&document, "both");
    let metadata = fs::metadata(world.path("one").join(NAME)).unwrap();
    assert_eq!((metadata.mode() & 0o7777, metadata.gid()), (0o640, group));

    for op in [Op::SetMode, Op::SetGroup] {
        let mut world = World::with(&settings, "", "");
        let document = world.document();
        world
            .files
            .plan(move |found, _| (found == op).then_some(Fault::Errno(1)));
        let failed = world.route(&document, "both");
        assert_eq!(failed.routing.reason.as_deref(), Some("io_error"));
        assert!(world.names("one").is_empty() && world.names("two").is_empty());
    }
}

#[test]
fn a_rename_that_works_and_reports_an_error_counts() {
    let mut world = World::new();
    let document = world.document();
    world
        .files
        .plan(|op, path| (op == Op::Publish && is_in(path, "two")).then_some(Fault::ThenErrno(5)));
    assert_eq!(
        world.route(&document, "both").routing.state,
        RoutingState::Done
    );
    assert_eq!(world.copies(&document), [present("one"), present("two")]);
}

#[test]
fn a_copy_whose_folder_is_not_durable_fails_and_stays_known() {
    let mut world = World::new();
    let document = world.document();
    world
        .files
        .plan(|op, path| (op == Op::SyncFolder && is_in(path, "one")).then_some(Fault::Errno(5)));
    let failed = world.route(&document, "both");
    assert_eq!(failed.routing.state, RoutingState::Failed);
    assert_eq!(world.copies(&document), [present("one")]);
    assert!(world.names("two").is_empty());
}

#[test]
fn stop_mid_routing_reported_incomplete() {
    let mut world = World::new();
    let document = world.document();
    let mut reads = 0;
    let stop = world.files.stop.lock().unwrap().clone();
    world.files.plan(move |op, _| {
        reads += i32::from(op == Op::ReadBack);
        if reads == 1 {
            stop.store(true, Ordering::SeqCst);
        }
        None
    });
    let ticket = world.submit(&document, "both", Decisions::default());
    world.executor.tick();
    assert_eq!(ticket.outcome(), None);
    assert_eq!(world.state(&document), "routing");
    assert_eq!(world.names("one").len(), 1, "staged");
    world.files.clear();
    world.restart();
    assert_eq!(world.state(&document), "queued");
    assert!(world.names("one").is_empty() && world.names("two").is_empty());
    assert!(!world.is_partly_delivered(&document));
    let incomplete = json!({"copies": [], "parts_removed": 1, "probed": 0, "uncertain": []});
    assert_eq!(world.events("routing.incomplete"), [incomplete]);
    world.restart();
    assert_eq!(world.events("routing.incomplete").len(), 1);
    assert!(world.store.leftover_parts().unwrap().is_empty());
    assert_eq!(
        world.route(&document, "both").routing.state,
        RoutingState::Done
    );
}

/// Ends the process once `one` has its copy, before the store knows it.
fn crash_after_publish(world: &mut World) -> String {
    let document = world.document();
    let database = raw(world.store.data_folder());
    database
        .execute_batch(
            "CREATE TRIGGER crash BEFORE INSERT ON copies
             BEGIN SELECT RAISE(ABORT, 'crash'); END",
        )
        .unwrap();
    let outcome = world.choose(&document, "both", Decisions::default()).0;
    assert_eq!(outcome, Outcome::Broken);
    database.execute_batch("DROP TRIGGER crash").unwrap();
    let step = &world.store.running_routings().unwrap()[0].2[0];
    assert_eq!(step.state, StepState::Publishing);
    assert!(world.names("one").iter().any(|name| name == NAME));
    world.files.clear();
    document
}

#[test]
fn crash_between_publish_and_commit() {
    let mut world = World::new();
    let document = crash_after_publish(&mut world);
    world.restart();
    assert_eq!(world.copies(&document), [present("one")]);
    assert!(world.is_partly_delivered(&document));
    assert!(world.names("two").is_empty());
    let event = &world.events("routing.incomplete")[0];
    let copy = json!({"destination_id": "one", "final_name": NAME, "state": "present"});
    assert_eq!(event["copies"], json!([copy]));
    assert_eq!(event["probed"], 1);
    world.route(&document, "both");
    assert_eq!(world.names("one"), [NAME]);
    assert_eq!(world.names("two"), [NAME]);
}

#[test]
fn crash_between_publish_and_commit_consumed() {
    let mut world = World::new();
    let document = crash_after_publish(&mut world);
    fs::remove_file(world.path("one").join(NAME)).unwrap();
    world.restart();
    let gone = ("one".to_owned(), CopyState::Gone, false);
    assert_eq!(world.copies(&document), [gone]);
    let routing = world.store.last_routing(&document).unwrap().unwrap();
    assert_eq!(routing.state, RoutingState::Incomplete);
    let detail = world.store.routing(&routing.id).unwrap().unwrap();
    assert_eq!(detail.lines[0].step, StepState::Published);
    world.route(&document, "both");
    assert!(world.names("one").is_empty(), "not delivered twice");
    assert_eq!(world.names("two"), [NAME]);
    assert_eq!(world.state(&document), "routed");
}

#[test]
fn a_document_cut_short_before_a_restore_is_held_too() {
    let mut world = World::new();
    let document = crash_after_publish(&mut world);
    raw(world.store.data_folder())
        .execute(
            "INSERT INTO meta VALUES ('restored_mark', '2026-12-10T02:00:00.000Z')",
            [],
        )
        .unwrap();
    // The order of the start, as in `main`.
    world.restart();
    assert_eq!(world.store.hold_after_restore().unwrap(), Some(1));
    assert_eq!(world.state(&document), "held");
    assert!(world.is_partly_delivered(&document));
}

#[test]
fn a_share_that_is_gone_at_the_start_leaves_its_step_open() {
    for hangs in [false, true] {
        let mut world = World::with("marker = \".mounted\"", "", "");
        fs::write(world.path("one/.mounted"), "").unwrap();
        let document = crash_after_publish(&mut world);
        if hangs {
            world.files.plan(|op, path| {
                (op == Op::IsFolder && path.ends_with("one")).then_some(Fault::Slow(TOO_LONG))
            });
        } else {
            fs::rename(world.path("one"), world.path("away")).unwrap();
            fs::create_dir(world.path("one")).unwrap();
        }
        world.restart();
        assert_eq!(world.state(&document), "queued");
        assert!(world.copies(&document).is_empty());
        let detail = {
            let last = world.store.last_routing(&document).unwrap().unwrap();
            world.store.routing(&last.id).unwrap().unwrap()
        };
        assert_eq!(detail.lines[0].step, StepState::Uncertain);
        assert_eq!(detail.end["uncertain"], json!(["one"]));

        let before = world.events("routing.started").len();
        let refused = world.choose(&document, "both", Decisions::default()).0;
        let uncertain = NotStarted::Uncertain(vec![at("one")]);
        assert_eq!(refused, Outcome::NotStarted(uncertain));
        assert_eq!(world.events("routing.started").len(), before);
        assert!(world.events("routing.settled").is_empty());

        // The share comes back, and tells.
        world.files.clear();
        if !hangs {
            fs::remove_dir(world.path("one")).unwrap();
            fs::rename(world.path("away"), world.path("one")).unwrap();
        }
        assert_eq!(
            world.route(&document, "both").routing.state,
            RoutingState::Done
        );
        assert_eq!(world.names("one"), [".mounted", NAME]);
        assert_eq!(world.events("routing.settled")[0]["state"], "present");
    }
}

#[test]
fn publish_deadline_uncertain_then_probed() {
    // The rename ends after the deadline, and before or after somebody looks.
    for late in [true, false] {
        let mut world = World::new();
        let document = world.document();
        world.files.plan(move |op, path| {
            (op == Op::Publish && is_in(path, "two")).then_some(Fault::Slow(if late {
                TOO_LONG * 2
            } else {
                TOO_LONG
            }))
        });
        let failed = world.route(&document, "both");
        assert_eq!(failed.routing.reason.as_deref(), Some("timeout"));
        assert_eq!(failed.lines[1].step, StepState::Uncertain);
        assert_eq!(failed.end["uncertain"], json!(["two"]));
        assert_eq!(world.state(&document), "queued");
        if !late {
            let target = world.path("two").join(NAME);
            wait_until(|| target.exists());
        }
        world.files.clear();
        let done = world.route(&document, "both");
        assert_eq!(done.routing.state, RoutingState::Done);
        assert_eq!(world.names("two"), [NAME]);
        let settled = if late { "not_published" } else { "present" };
        assert_eq!(world.events("routing.settled")[0]["state"], settled);
        assert_eq!(done.lines[1].step == StepState::Skipped, !late);
        if late {
            // The abandoned rename finds nothing to rename.
            wait_until(|| world.files.calls(Op::Publish).len() == 1);
            wait_until(|| world.executor.desk().health().abandoned == 0);
            assert_eq!(world.names("two"), [NAME]);
        }
    }
}

#[test]
fn a_copy_past_its_deadline_fails_and_leaves_nothing() {
    let mut world = World::new();
    let document = world.document();
    world
        .files
        .plan(|op, path| (op == Op::Create && is_in(path, "two")).then_some(Fault::Slow(TOO_LONG)));
    let failed = world.route(&document, "both");
    assert_eq!(failed.routing.reason.as_deref(), Some("timeout"));
    assert_eq!(failed.end["phase"], "stage");
    assert!(world.names("one").is_empty());
    // The abandoned copy creates its file late, and removes it itself.
    wait_until(|| {
        let removed = world.files.calls(Op::Remove);
        let after = removed.iter().filter(|path| is_in(path, "two")).count();
        after >= 4
    });
    // The call is noted before the file goes.
    wait_until(|| world.executor.desk().health().abandoned == 0);
    assert!(world.names("two").is_empty());
}

#[test]
fn a_temporary_file_that_could_not_be_deleted_goes_at_the_next_start() {
    let mut world = World::new();
    let document = world.document();
    world.files.plan(|op, path| match op {
        Op::Publish if is_in(path, "two") => Some(Fault::Errno(22)),
        Op::Remove => Some(Fault::Errno(5)),
        _ => None,
    });
    world.route(&document, "both");
    assert_eq!(world.names("two").len(), 1);
    world.files.clear();
    world.restart();
    assert!(world.names("two").is_empty());
    assert!(world.store.leftover_parts().unwrap().is_empty());
    assert_eq!(world.names("one"), [NAME]);
}

#[test]
fn a_stop_during_the_cleanup_never_makes_a_failed_copy_count_as_delivered() {
    for is_taken in [false, true] {
        let settings = "on_name_taken = \"refuse\"";
        let mut world = World::with("allow_delete = true", settings, "");
        let document = world.document();
        if is_taken {
            fs::write(world.path("two").join(NAME), "other").unwrap();
        } else {
            world.files.plan(fail_publish("two", 22));
        }
        let database = raw(world.store.data_folder());
        database
            .execute_batch(
                "CREATE TRIGGER crash BEFORE UPDATE ON routings WHEN NEW.state = 'failed'
                 BEGIN SELECT RAISE(ABORT, 'crash'); END",
            )
            .unwrap();
        let outcome = world.choose(&document, "both", Decisions::default()).0;
        assert_eq!(outcome, Outcome::Broken);
        database.execute_batch("DROP TRIGGER crash").unwrap();
        world.files.clear();
        world.restart();
        let removed = ("one".to_owned(), CopyState::Removed, false);
        assert_eq!(world.copies(&document), [removed]);
        assert!(!world.is_partly_delivered(&document));
        if is_taken {
            fs::remove_file(world.path("two").join(NAME)).unwrap();
        }
        assert_eq!(
            world.route(&document, "both").routing.state,
            RoutingState::Done
        );
        assert_eq!(world.read(&format!("two/{NAME}")), CONTENT);
        assert_eq!(world.names("one"), [NAME]);
    }
}

#[test]
fn a_stop_before_the_cleanup_leaves_files_that_the_start_deletes() {
    let mut world = World::new();
    let document = world.document();
    world.files.plan(|op, path| match op {
        Op::Publish if is_in(path, "two") => Some(Fault::Errno(22)),
        Op::Remove => Some(Fault::Errno(5)),
        _ => None,
    });
    let database = raw(world.store.data_folder());
    database
        .execute_batch(
            "CREATE TRIGGER crash BEFORE UPDATE ON routings WHEN NEW.state = 'failed'
             BEGIN SELECT RAISE(ABORT, 'crash'); END",
        )
        .unwrap();
    world.choose(&document, "both", Decisions::default());
    database.execute_batch("DROP TRIGGER crash").unwrap();
    assert_eq!(world.names("two").len(), 1);
    world.files.clear();
    world.restart();
    assert!(world.names("two").is_empty());
    assert_eq!(world.events("routing.incomplete")[0]["parts_removed"], 1);
    assert_eq!(world.copies(&document), [present("one")]);
}

#[test]
fn a_routing_that_cannot_be_ended_shows_as_stalled() {
    let mut world = World::new();
    let document = world.document();
    let database = raw(world.store.data_folder());
    database
        .execute_batch(
            "CREATE TRIGGER broken BEFORE UPDATE ON routings
             BEGIN SELECT RAISE(ABORT, 'broken'); END",
        )
        .unwrap();
    let outcome = world.choose(&document, "both", Decisions::default()).0;
    assert_eq!(outcome, Outcome::Broken);
    let desk = world.executor.desk();
    world.executor.tick();
    assert_eq!(desk.health().activity, Activity::Stalled);
    database.execute_batch("DROP TRIGGER broken").unwrap();
    world.executor.tick();
    assert_eq!(desk.health().activity, Activity::Idle);
    assert_eq!(world.state(&document), "queued");
}

#[test]
fn a_routing_that_the_store_refused_returns_the_document_to_its_queue() {
    let mut world = World::new();
    let document = world.document();
    let ticket = world.submit(&document, "both", Decisions::default());
    raw(world.store.data_folder())
        .execute_batch(
            "CREATE TRIGGER broken BEFORE UPDATE ON steps WHEN NEW.state = 'staged'
             BEGIN SELECT RAISE(ABORT, 'broken'); END",
        )
        .unwrap();
    world.executor.tick();
    assert_eq!(ticket.outcome(), Some(Outcome::Broken));
    assert_eq!(world.state(&document), "routing");
    raw(world.store.data_folder())
        .execute_batch("DROP TRIGGER broken")
        .unwrap();
    world.executor.tick();
    assert_eq!(world.state(&document), "queued");
    assert!(world.names("one").is_empty());
    assert_eq!(
        world.route(&document, "both").routing.state,
        RoutingState::Done
    );
}

#[test]
fn a_panic_returns_the_document_to_its_queue() {
    let mut world = World::new();
    let document = world.document();
    let ticket = world.submit(&document, "both", Decisions::default());
    let job = world.executor.next().unwrap();
    assert!(matches!(world.executor.begin(&job), Ok(Ok(_))));
    // What `Task` does once the panic unwound.
    drop(job);
    world.executor.reset();
    assert_eq!(world.state(&document), "routing");
    assert!(world.executor.desk().ticket(&document).is_none());
    assert_eq!(world.executor.desk().health().activity, Activity::Idle);
    drop(ticket);
    world.executor.tick();
    assert_eq!(world.state(&document), "queued");
    assert_eq!(
        world.route(&document, "both").routing.state,
        RoutingState::Done
    );
}

#[test]
fn a_choice_wakes_the_task_at_once() {
    let world = World::new();
    let document = world.document();
    let root = world.root.path().to_owned();
    let (mut executor, bell) =
        Executor::with(world.store.clone(), Arc::new(world.files.clone()), TIMING);
    executor.stopping = Arc::default();
    let desk = executor.desk();
    let task = crate::task::Task::start_with(executor, bell).unwrap();
    // The first look is over: the next one would come after a second.
    thread::sleep(Duration::from_millis(100));
    let active = world.store.active().unwrap().unwrap();
    let entry = &active.config.as_ref().unwrap().entries[0];
    let person = PersonActor::local();
    let start = Instant::now();
    let ticket = taken(desk.submit(&document, entry, Decisions::default(), person, None));
    // Its first file operation tells that it woke; the routing itself may take longer.
    wait_until(|| !world.files.calls(Op::IsFolder).is_empty());
    assert!(start.elapsed() < Duration::from_millis(800));
    wait_until(|| ticket.outcome().is_some());
    assert!(root.join("one").join(NAME).exists());
    let start = Instant::now();
    crate::task::Task::stop_all([task], Duration::from_secs(5));
    assert!(
        start.elapsed() < Duration::from_millis(800),
        "woken to stop"
    );
    assert_eq!(desk.health().activity, Activity::Over);
}

#[test]
fn a_second_choice_for_a_document_joins_the_first() {
    let mut world = World::new();
    let document = world.document();
    fs::remove_dir(world.path("two")).unwrap();
    let first = world.submit(&document, "both", Decisions::default());
    let second = world.submit(&document, "only-three", Decisions::default());
    assert_eq!(first.routing_id, second.routing_id);
    world.executor.tick();
    assert_eq!(second.outcome(), Some(Outcome::Ended));
    assert_eq!(world.events("routing.started").len(), 1);
    assert!(world.names("three").is_empty());

    // A tap on the page from before the routing starts nothing either.
    let active = world.store.active().unwrap().unwrap();
    let entry = &active.config.as_ref().unwrap().entries[1];
    let desk = world.executor.desk();
    let submit = |known| {
        let person = PersonActor::local();
        desk.submit(&document, entry, Decisions::default(), person, Some(known))
    };
    let late = submit("").unwrap();
    assert!(matches!(late, Submission::Overtaken(id) if id == first.routing_id));
    assert!(world.executor.next().is_none());
    // One on the page that shows how it ended does.
    assert_ne!(
        taken(submit(&first.routing_id)).routing_id,
        first.routing_id
    );
}

#[test]
fn routings_run_one_after_the_other_in_the_order_of_the_choices() {
    let mut world = World::new();
    let first = world.document();
    let second = add_file(&world.store, "secret other.pdf", b"other");
    let tickets = [&first, &second].map(|id| world.submit(id, "both", Decisions::default()));
    let desk = world.executor.desk();
    assert!(tickets.iter().all(|ticket| desk.is_waiting(ticket)));
    // Neither is offered to triage any more.
    let person = PersonActor::local();
    let oldest = world.store.open_oldest("inbox", person.actor()).unwrap();
    assert_eq!(oldest, None);

    let (seen, watched, others) = (Arc::new(Mutex::new(None)), desk.clone(), tickets.clone());
    let noted = seen.clone();
    world.files.plan(move |op, _| {
        if op == Op::Create && noted.lock().unwrap().is_none() {
            let waiting = others.clone().map(|ticket| watched.is_waiting(&ticket));
            *noted.lock().unwrap() = Some((waiting, watched.health()));
        }
        None
    });
    world.executor.tick();
    let (waiting, health) = seen.lock().unwrap().take().unwrap();
    assert_eq!(waiting, [false, true]);
    assert_eq!(health.activity, Activity::Running);
    assert_eq!(health.running.unwrap().0, tickets[0].routing_id);
    for ticket in tickets {
        assert_eq!(ticket.outcome(), Some(Outcome::Ended));
    }
    assert_eq!(desk.health().activity, Activity::Idle);
    let copies = world.files.calls(Op::Create);
    assert_eq!(copies.len(), 4);
}

#[test]
fn a_routing_past_its_alarm_time_or_silent_is_stalled() {
    let world = World::new();
    let desk = world.executor.desk();
    let running = |since: Instant, alarm| {
        let mut state = world.executor.shared.state();
        state.current = Some("routing".to_owned());
        state.running = Some(Running { since, alarm });
    };
    let now = Instant::now();
    running(now, Duration::from_secs(60));
    assert_eq!(desk.health().activity, Activity::Running);
    running(now - Duration::from_secs(61), Duration::from_secs(60));
    assert_eq!(desk.health().activity, Activity::Stalled);
    running(now, Duration::from_secs(600));
    let silent = now - TIMING.silence - Duration::from_secs(1);
    *world.executor.shared.heartbeat.lock().unwrap() = silent;
    assert_eq!(desk.health().activity, Activity::Stalled);
    drop(world);
    assert_eq!(desk.health().activity, Activity::Over);
}

/// Notes the alarm time of what runs at the first operation of this kind.
fn alarm_at(world: &World, kind: Op) -> Arc<Mutex<Option<Option<Duration>>>> {
    let noted = Arc::new(Mutex::new(None));
    let (note, shared) = (noted.clone(), world.executor.shared.clone());
    world.files.plan(move |op, _| {
        if op == kind {
            let running = shared.state().running;
            let alarm = running.map(|running| running.alarm);
            note.lock().unwrap().get_or_insert(alarm);
        }
        None
    });
    noted
}

#[test]
fn the_alarm_time_counts_skipped_copies_and_removals() {
    let copy = TIMING.second * 10;
    let mut world = World::new();
    let document = world.partly_deliver();
    let alarm = alarm_at(&world, Op::Create);
    world.route(&document, "both");
    let expected = copy * 2 * 2 + TIMING.margin;
    assert_eq!(*alarm.lock().unwrap(), Some(Some(expected)));

    let mut world = World::new();
    let document = world.partly_deliver();
    let id = world.store.copies(&document).unwrap()[0].id.clone();
    let alarm = alarm_at(&world, Op::Create);
    let remove = decisions(&[(&id, CopyChoice::Remove)]);
    world.route_with(&document, "only-three", remove);
    assert_eq!(*alarm.lock().unwrap(), Some(Some(expected)));
}

#[test]
fn the_executor_runs_while_it_settles_earlier_steps() {
    let mut world = World::new();
    let document = world.document();
    world.files.plan(|op, path| {
        (op == Op::Publish && is_in(path, "two")).then_some(Fault::Slow(TOO_LONG))
    });
    world.route(&document, "both");
    wait_until(|| world.executor.desk().health().abandoned == 0);
    world.files.clear();
    let alarm = alarm_at(&world, Op::IsFolder);
    world.route(&document, "both");
    let expected = (TIMING.second * 10 + TIMING.short) * 2 + TIMING.margin;
    assert_eq!(*alarm.lock().unwrap(), Some(Some(expected)));
    assert_eq!(world.executor.desk().health().activity, Activity::Idle);
}

#[test]
fn a_document_being_routed_is_not_partly_delivered() {
    let mut world = World::new();
    let document = world.document();
    let seen = Arc::new(Mutex::new(None));
    let (note, store, id) = (seen.clone(), world.store.clone(), document.clone());
    world.files.plan(move |op, path| {
        if op == Op::Publish && is_in(path, "two") {
            assert_eq!(store.copies(&id).unwrap().len(), 1);
            let partly = match store.find_document(&id).unwrap() {
                Some(DocumentPlace::InQueue(document)) => document.partly_delivered,
                other => panic!("{other:?}"),
            };
            *note.lock().unwrap() = Some((partly, store.waiting().unwrap()["inbox"].partial));
        }
        None
    });
    world.route(&document, "both");
    assert_eq!(*seen.lock().unwrap(), Some((false, 0)));
}

#[test]
fn a_revision_cannot_drop_what_a_document_still_needs() {
    let mut world = World::new();
    let names = |error: ActivationError| -> Vec<(String, String)> {
        let ActivationError::Refused(findings) = error else {
            panic!("{error:?}");
        };
        assert!(findings.iter().all(|one| one.code == Code::StateInUse));
        let value = |one: &crate::config::Finding, name: &str| {
            let found = one.args.iter().find(|(key, _)| *key == name);
            found.unwrap().1.clone()
        };
        findings
            .iter()
            .map(|one| (value(one, "kind"), value(one, "id")))
            .collect()
    };
    let queue_only = "schema = 1\n[[queue]]\nid = \"inbox\"\nlabel = \"Inbox\"\n";
    let expected = |list: &[(&str, &str)]| -> Vec<(String, String)> {
        let owned = |(kind, id): &(&str, &str)| ((*kind).to_owned(), (*id).to_owned());
        list.iter().map(owned).collect()
    };

    // A choice that waits its turn.
    let document = world.document();
    world.submit(&document, "only-three", Decisions::default());
    let error = world.activate(queue_only).unwrap_err();
    let found = names(error);
    assert_eq!(
        found,
        expected(&[("destination", "three"), ("entry", "only-three")])
    );
    // A running routing.
    let mut refused = Some((world.store.clone(), queue_only));
    let running = Arc::new(Mutex::new(None));
    let noted = running.clone();
    world.files.plan(move |op, _| {
        if op == Op::Create
            && let Some((store, text)) = refused.take()
        {
            let config = crate::config::parse_toml(text, &[]).unwrap().config;
            *noted.lock().unwrap() = Some(store.removed_in_use(&config).unwrap().len());
        }
        None
    });
    world.executor.tick();
    assert_eq!(*running.lock().unwrap(), Some(2));
    world.files.clear();
    // Nothing is left of it.
    world.activate(queue_only).unwrap();
    world.activate(&world.configuration("", "", "")).unwrap();

    // A copy of a document that still waits, and a publish that did not answer.
    let document = add_file(&world.store, NAME, b"another");
    world.files.plan(|op, path| {
        (op == Op::Publish && is_in(path, "two")).then_some(Fault::Slow(TOO_LONG))
    });
    world.route(&document, "both");
    let error = world.activate(queue_only).unwrap_err();
    let found = names(error);
    assert_eq!(
        found,
        expected(&[("destination", "one"), ("destination", "two")])
    );
}

#[test]
fn a_hung_operation_never_holds_the_routing_past_its_deadline() {
    let mut world = World::new();
    let document = world.document();
    world.files.plan(|op, path| {
        (op == Op::Create && is_in(path, "one")).then_some(Fault::Slow(TOO_LONG * 5))
    });
    let start = Instant::now();
    world.route(&document, "both");
    assert!(start.elapsed() < TOO_LONG * 3);
}
