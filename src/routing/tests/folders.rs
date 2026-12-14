//! Copies into a folder that a person chose among those of a destination.

use std::collections::{BTreeSet, HashSet};
use std::ffi::OsStr;
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::symlink;
use std::sync::mpsc;

use super::undo::{confirmed, kill, revive};
use super::*;
use crate::store::CopyOutcome;

const CHOOSE: &str = "choose_folder = true";
const INCOMING: &str = "choose_folder = true\nsubfolder = \"incoming\"";
const MARKED: &str = "choose_folder = true\nsubfolder = \"incoming\"\nmarker = \".mounted\"";

impl World {
    /// With these settings for `one`, which has the folders `alpha` and `beta` and a file, and
    /// `two`. Nothing depends on the speed of the machine.
    fn choosing(one: &str, two: &str) -> Self {
        let world = Self::new();
        for folder in ["one/alpha", "one/beta"] {
            fs::create_dir(world.path(folder)).unwrap();
        }
        fs::write(world.path("one/.mounted"), "").unwrap();
        world.set(one, two);
        world
    }

    /// Activates other settings.
    fn set(&self, one: &str, two: &str) {
        let text = self.configuration(one, two, "");
        self.activate(&text.replace("copy_timeout = 10", "copy_timeout = 1000"))
            .unwrap();
    }

    fn destination(&self) -> Destination {
        let active = self.store.active().unwrap().unwrap();
        active.config.as_ref().unwrap().destinations[0].clone()
    }

    /// What the page of the current configuration sends for a folder.
    fn folder(&self, name: &str) -> Decisions {
        self.folder_with(name, &[])
    }

    fn folder_with(&self, name: &str, copies: &[(&str, CopyChoice)]) -> Decisions {
        Decisions {
            folder: Some(FolderChoice {
                name: name.to_owned(),
                into: self.destination().place(),
            }),
            ..decisions(copies)
        }
    }

    /// What the page sends for a person who goes on without the copies that nothing tells of.
    fn without_copy(&self, document: &str, name: &str) -> Decisions {
        let steps = self.store.unsettled_steps(document).unwrap();
        Decisions {
            unconfirmed: steps.into_iter().map(|step| step.id).collect(),
            ..self.folder(name)
        }
    }

    /// With `three` at this path, which only this destination of the three may have.
    fn three_at(&self, one: &str, two: &str, path: &str) {
        let text = self.configuration(one, two, "");
        let root = self.root.path().to_str().unwrap();
        let text = text
            .replace("copy_timeout = 10", "copy_timeout = 1000")
            .replace(&format!("{root}/three\""), &format!("{root}/{path}\""));
        self.activate(&text).unwrap();
    }

    fn route_into(&mut self, document: &str, folder: &str) -> Detail {
        let decisions = self.folder(folder);
        self.route_with(document, "both", decisions)
    }

    /// Two documents with the same content, sent into these folders: the first one, and its
    /// routing.
    fn twice(&mut self, one: &str, other: &str) -> (String, String) {
        let first = self.document();
        let routing = self.route_into(&first, one).routing.id;
        let second = self.document();
        let choice = Decisions {
            confirm_hold: true,
            ..self.folder(other)
        };
        let done = self.route_with(&second, "both", choice);
        assert_eq!(done.routing.state, RoutingState::Done);
        (first, routing)
    }

    fn listed(&self) -> Result<Vec<String>, Obstacle> {
        let mut names = self.executor.desk().folders(&self.destination())?;
        names.sort();
        Ok(names)
    }

    /// Every folder and file below `one`, but for its marker.
    fn tree(&self) -> Vec<String> {
        fn add(root: &Path, folder: &Path, all: &mut Vec<String>) {
            for entry in fs::read_dir(folder).unwrap() {
                let path = entry.unwrap().path();
                let name = path.strip_prefix(root).unwrap().to_str().unwrap();
                all.push(name.to_owned());
                if path.is_dir() && !path.is_symlink() {
                    add(root, &path, all);
                }
            }
        }
        let root = self.path("one");
        let mut all = Vec::new();
        add(&root, &root, &mut all);
        all.retain(|name| name != ".mounted");
        all.sort();
        all
    }

    /// The folder, the state and the real place of each copy at `one`.
    fn chosen(&self, document: &str) -> Vec<(Option<String>, CopyState)> {
        let mut copies = self.store.copies(document).unwrap();
        copies.retain(|copy| copy.destination_id == "one");
        let found = copies.into_iter();
        found.map(|copy| (copy.spot().folder, copy.state)).collect()
    }

    /// Leaves the document with a copy in `one/alpha`, and none in `two`.
    fn partly_chosen(&mut self) -> String {
        let document = self.document();
        self.files.plan(fail_publish("two", libc_eio()));
        let failed = self.route_into(&document, "alpha");
        assert_eq!(failed.routing.state, RoutingState::Failed);
        self.files.clear();
        assert_eq!(self.chosen(&document), [there("alpha")]);
        document
    }
}

fn there(folder: &str) -> (Option<String>, CopyState) {
    (Some(folder.to_owned()), CopyState::Present)
}

fn spot(folder: &str) -> Spot {
    Spot {
        folder: Some(folder.to_owned()),
        ..at("one")
    }
}

fn file(folder: &str) -> String {
    format!("{folder}/{NAME}")
}

// ---- the list ----

#[test]
fn only_the_plain_folders_are_listed_as_they_are_now() {
    let world = World::choosing("choose_folder = true\nexclude = [\"old*\", \"@x\"]", "");
    let one = world.path("one");
    for folder in [".hidden", "old-2020", "@x", "Old", "with space", "é"] {
        fs::create_dir(one.join(folder)).unwrap();
    }
    fs::create_dir(one.join(OsStr::from_bytes(b"not-\xff"))).unwrap();
    fs::create_dir(one.join("alpha/deeper")).unwrap();
    fs::write(one.join("file"), "").unwrap();
    symlink(world.path("two"), one.join("link")).unwrap();
    let expected = ["Old", "alpha", "beta", "with space", "é"];
    assert_eq!(world.listed().unwrap(), expected);

    fs::create_dir(one.join("new")).unwrap();
    fs::remove_dir(one.join("beta")).unwrap();
    let expected = ["Old", "alpha", "new", "with space", "é"];
    assert_eq!(world.listed().unwrap(), expected);
}

#[test]
fn a_destination_that_is_not_there_says_why_in_place_of_its_folders() {
    let world = World::choosing(MARKED, "");
    let not_ready = |reason| Err(Obstacle::NotReady(reason));
    fs::remove_file(world.path("one/.mounted")).unwrap();
    assert_eq!(world.listed(), not_ready(Refusal::MarkerMissing));
    fs::write(world.path("one/.mounted"), "").unwrap();
    world
        .files
        .plan(|op, _| (op == Op::Folders).then_some(Fault::Errno(13)));
    assert_eq!(world.listed(), not_ready(Refusal::NotReadable));
    // The share goes while the list is read.
    let marker = world.path("one/.mounted");
    world.files.plan(move |op, _| {
        if op == Op::Folders {
            fs::remove_file(&marker).unwrap();
        }
        None
    });
    assert_eq!(world.listed(), not_ready(Refusal::MarkerMissing));
    world.files.clear();
    fs::rename(world.path("one"), world.path("away")).unwrap();
    assert_eq!(world.listed(), not_ready(Refusal::Missing));
    fs::write(world.path("one"), "").unwrap();
    assert_eq!(world.listed(), not_ready(Refusal::NotADirectory));
}

#[test]
fn a_destination_that_hangs_costs_one_thread_and_the_others_nothing() {
    let world = World::choosing(CHOOSE, "");
    let (release, held) = mpsc::channel::<()>();
    let held = Mutex::new(held);
    let base = world.path("one");
    world.files.plan(move |_, _| None);
    // The plan is under a lock: the operation itself has to wait.
    let files = Hanging {
        fake: world.files.clone(),
        base,
        held: Arc::new(held),
    };
    let (executor, _) = Executor::with(world.store.clone(), Arc::new(files), TIMING);
    let desk = executor.desk();
    let one = world.destination();
    let other = Destination {
        id: "other".to_owned(),
        path: world.path("two").to_str().unwrap().to_owned(),
        ..one.clone()
    };
    fs::create_dir(world.path("two/free")).unwrap();
    thread::scope(|scope| {
        let pages: Vec<_> = (0..20)
            .map(|_| scope.spawn(|| desk.folders(&one)))
            .collect();
        assert_eq!(desk.folders(&other).unwrap(), ["free"]);
        for page in pages {
            assert_eq!(page.join().unwrap(), Err(Obstacle::NoAnswer));
        }
    });
    assert_eq!(desk.health().abandoned, 1);
    // From now on, no page waits.
    for _ in 0..50 {
        assert_eq!(desk.folders(&one), Err(Obstacle::NoAnswer));
    }
    assert_eq!(desk.health().abandoned, 1);
    drop(release);
    wait_until(|| desk.health().abandoned == 0);
    assert_eq!(desk.folders(&one).unwrap().len(), 2);
}

/// Waits where a folder is looked at, opened by its path, or loses a file, until the sender is
/// gone.
pub(super) struct Hanging {
    pub fake: Fake,
    pub base: PathBuf,
    pub held: Arc<Mutex<mpsc::Receiver<()>>>,
}

impl Hanging {
    fn wait(&self, folder: Option<&Path>) {
        if folder == Some(&self.base) {
            let _ = self.held.lock().unwrap().recv();
        }
    }
}

impl DestFs for Hanging {
    fn folders(&self, path: &Path) -> io::Result<Vec<String>> {
        self.wait(Some(path));
        self.fake.folders(path)
    }

    fn open_folder(&self, path: &Path, follows: bool) -> io::Result<File> {
        self.wait(Some(path));
        self.fake.open_folder(path, follows)
    }

    fn set_aside(&self, path: &Path, aside: &Path) -> io::Result<()> {
        self.wait(path.parent());
        self.fake.set_aside(path, aside)
    }
}

// ---- the routing ----

#[test]
fn a_copy_goes_into_the_chosen_folder_or_its_subfolder() {
    for (settings, folder) in [(CHOOSE, "alpha"), (INCOMING, "alpha/incoming")] {
        let mut world = World::choosing(settings, "");
        let document = world.document();
        let routed = world.route_into(&document, "alpha");
        assert_eq!(routed.routing.state, RoutingState::Done);
        assert_eq!(world.read(&format!("one/{}", file(folder))), CONTENT);
        let mut expected = vec!["alpha".to_owned(), file(folder), "beta".to_owned()];
        if folder != "alpha" {
            expected.push(folder.to_owned());
        }
        expected.sort();
        assert_eq!(world.tree(), expected);
        assert_eq!(world.names("two"), [NAME]);
        assert_eq!(world.chosen(&document), [there("alpha")]);
        assert_eq!(routed.lines[0].spot, spot("alpha"));
        assert_eq!(routed.lines[1].spot, at("two"));

        let started = &world.events("routing.started")[0];
        let chosen = json!({"destination_id": "one", "folder": "alpha"});
        assert_eq!(started["chosen"], chosen);
        let copies = &world.events("routing.done")[0]["copies"];
        assert_eq!(copies[0]["chosen_folder"], "alpha");
        assert_eq!(copies[1].get("chosen_folder"), None);
        assert_eq!(world.store.recent_folders("one").unwrap(), ["alpha"]);
        assert!(world.store.recent_folders("two").unwrap().is_empty());
    }
}

#[test]
fn a_subfolder_that_exists_receives_the_copy_as_it_is() {
    let mut world = World::choosing(&format!("{INCOMING}\nfile_mode = \"0640\""), "");
    fs::create_dir(world.path("one/alpha/incoming")).unwrap();
    let mode = |path: &str| fs::metadata(world.path(path)).unwrap().mode() & 0o7777;
    let before = mode("one/alpha/incoming");
    let document = world.document();
    world.route_into(&document, "alpha");
    let mode = |path: &str| fs::metadata(world.path(path)).unwrap().mode() & 0o7777;
    assert_eq!(mode("one/alpha/incoming"), before);
    assert_eq!(mode(&format!("one/alpha/incoming/{NAME}")), 0o640);
    assert!(world.files.calls(Op::MakeFolder).is_empty());
}

#[test]
fn the_new_subfolder_has_the_rights_and_the_group_of_the_files() {
    let group = rustix::process::getegid().as_raw();
    for (file_mode, expected) in [("0664", 0o775), ("0640", 0o750), ("600", 0o700)] {
        let settings = format!("{INCOMING}\nfile_mode = \"{file_mode}\"\nfile_group = {group}");
        let mut world = World::choosing(&settings, "");
        // What the folder above passes on stays.
        let above = world.path("one/alpha");
        fs::set_permissions(&above, fs::Permissions::from_mode(0o2755)).unwrap();
        let document = world.document();
        world.route_into(&document, "alpha");
        let made = fs::metadata(world.path("one/alpha/incoming")).unwrap();
        assert_eq!(made.mode() & 0o7777, 0o2000 | expected, "{file_mode}");
        assert_eq!(made.gid(), group);
        // For the folder, then for the file; the folder above is on disk before the file.
        assert_eq!(world.files.calls(Op::SetGroup).len(), 2);
        assert_eq!(fs::metadata(&above).unwrap().mode() & 0o7777, 0o2755);
        assert!(is_in(&world.files.calls(Op::SyncFolder)[0], "alpha"));
    }
}

/// What the routing refuses, with the files as they were.
#[track_caller]
fn refused_into(world: &mut World, folder: &str, code: &str) {
    let before = (world.tree(), world.names("two"));
    // Each one has other content: the same would be held.
    let content = format!("{folder} {code} {}", world.events("routing.refused").len());
    let document = add_file(&world.store, NAME, content.as_bytes());
    let refused = world.route_into(&document, folder);
    assert_eq!(refused.routing.state, RoutingState::Refused, "{folder}");
    assert_eq!(refused.routing.reason.as_deref(), Some(code), "{folder}");
    assert_eq!(refused.routing.reason_spot, Some(spot(folder)));
    let reason = json!([{"destination_id": "one", "chosen_folder": folder, "code": code}]);
    assert_eq!(refused.end["reasons"], reason);
    assert_eq!(world.state(&document), "queued");
    assert_eq!((world.tree(), world.names("two")), before, "{folder}");
    assert!(world.files.calls(Op::Create).is_empty());
    assert!(world.files.calls(Op::MakeFolder).is_empty());
}

#[test]
fn only_a_folder_that_the_list_has_now_is_accepted() {
    let mut world = World::choosing(&format!("{INCOMING}\nexclude = [\"old*\"]"), "");
    let one = world.path("one");
    fs::create_dir(one.join("old")).unwrap();
    fs::create_dir(one.join(".hidden")).unwrap();
    fs::create_dir(one.join("alpha/deeper")).unwrap();
    fs::write(one.join("file"), "").unwrap();
    symlink(world.path("two"), one.join("link")).unwrap();
    symlink(one.join("alpha"), one.join("other-link")).unwrap();
    for name in [
        "gone",
        "old",
        ".hidden",
        "file",
        "link",
        "other-link",
        ".",
        "..",
        "../two",
        "alpha/deeper",
        "alpha/",
        "/",
        "/tmp",
        "ALPHA",
        " alpha",
        "alpha\0",
        "incoming",
    ] {
        refused_into(&mut world, name, "folder_missing");
    }
    let absolute = world.path("two").to_str().unwrap().to_owned();
    refused_into(&mut world, &absolute, "folder_missing");
    // It was there when the page was made.
    fs::remove_dir_all(one.join("alpha")).unwrap();
    refused_into(&mut world, "alpha", "folder_missing");
    // No page can have shown these.
    for name in [String::new(), "a".repeat(256)] {
        let document = add_file(&world.store, NAME, format!("x{name}").as_bytes());
        let (outcome, _) = world.choose(&document, "both", world.folder(&name));
        let expected = Outcome::NotStarted(NotStarted::FolderUndecided);
        assert_eq!(outcome, expected);
    }
}

#[test]
fn what_stands_in_the_place_of_the_subfolder_is_never_followed() {
    let mut world = World::choosing(INCOMING, "");
    let place = world.path("one/alpha/incoming");
    symlink(world.path("three"), &place).unwrap();
    refused_into(&mut world, "alpha", "subfolder_unusable");
    fs::remove_file(&place).unwrap();
    symlink(world.path("nowhere"), &place).unwrap();
    refused_into(&mut world, "alpha", "subfolder_unusable");
    fs::remove_file(&place).unwrap();
    fs::write(&place, "").unwrap();
    refused_into(&mut world, "alpha", "subfolder_unusable");
    assert!(world.names("three").is_empty());
    assert!(!world.path("nowhere").exists());
}

#[test]
fn a_chosen_folder_that_may_not_be_written_to_is_refused() {
    let mut world = World::choosing(INCOMING, "");
    world.files.plan(|op, path| {
        (op == Op::MayWrite && path.ends_with("alpha")).then_some(Fault::Errno(13))
    });
    refused_into(&mut world, "alpha", "not_writable");
    let place = world.path("one/alpha/incoming");
    fs::create_dir(&place).unwrap();
    world.files.plan(|op, path| {
        (op == Op::MayWrite && path.ends_with("incoming")).then_some(Fault::Errno(13))
    });
    refused_into(&mut world, "alpha", "not_writable");
}

#[test]
fn where_the_share_is_not_mounted_no_folder_is_created() {
    let mut world = World::choosing(MARKED, "");
    // Below the share, there is a folder of the same name.
    fs::remove_file(world.path("one/.mounted")).unwrap();
    refused_into(&mut world, "alpha", "marker_missing");
    fs::write(world.path("one/.mounted"), "").unwrap();

    // It goes after the checks, at any moment until the folder would be made.
    for op in [Op::OpenFolder, Op::MayWrite] {
        for number in 1..20 {
            let mut world = World::choosing(MARKED, "");
            let (one, away) = (world.path("one"), world.path("away"));
            let mut count = 0;
            world.files.plan(move |found, _| {
                count += i32::from(found == op);
                if found == op && count == number {
                    fs::rename(&one, &away).unwrap();
                    fs::create_dir(&one).unwrap();
                }
                None
            });
            let document = world.document();
            let ended = world.route_into(&document, "alpha");
            if !world.path("away").exists() {
                break;
            }
            assert!(world.tree().is_empty(), "{op:?} {number}");
            // A folder that is open stays the one that it was, and a file there has no name
            // at the destination: it counts as a copy only when its folder was there.
            if ended.routing.state == RoutingState::Done {
                assert_eq!(
                    world.read(&format!("away/{}", file("alpha/incoming"))),
                    CONTENT
                );
            }
        }
    }
}

#[test]
fn all_destinations_are_checked_before_a_subfolder_is_made() {
    let mut world = World::choosing(INCOMING, "");
    fs::remove_dir(world.path("two")).unwrap();
    let document = world.document();
    let refused = world.route_into(&document, "alpha");
    assert_eq!(refused.routing.reason.as_deref(), Some("missing"));
    assert_eq!(world.tree(), ["alpha", "beta"]);
}

#[test]
fn a_subfolder_that_cannot_be_made_fails_the_copy() {
    let group = rustix::process::getegid().as_raw();
    let settings = format!("{INCOMING}\nfile_mode = \"0664\"\nfile_group = {group}");
    for (op, is_made) in [
        (Op::MakeFolder, false),
        (Op::SetGroup, true),
        (Op::SetMode, true),
        (Op::SyncFolder, true),
    ] {
        let mut world = World::choosing(&settings, "");
        let document = world.document();
        let mut is_first = true;
        world.files.plan(move |found, _| {
            (found == op && std::mem::take(&mut is_first)).then_some(Fault::Errno(5))
        });
        let failed = world.route_into(&document, "alpha");
        assert_eq!(failed.routing.state, RoutingState::Failed, "{op:?}");
        assert_eq!(failed.routing.reason.as_deref(), Some("io_error"));
        assert_eq!(failed.routing.reason_spot, Some(spot("alpha")));
        assert_eq!(world.path("one/alpha/incoming").exists(), is_made);
        assert!(world.files.calls(Op::Create).is_empty(), "{op:?}");
        assert!(world.names("two").is_empty());
        let event = &world.events("routing.failed")[0];
        assert_eq!(event["chosen_folder"], "alpha");
        assert_eq!(event["chosen"]["folder"], "alpha");
        assert!(world.chosen(&document).is_empty());
        world.files.clear();
        let done = world.route_into(&document, "alpha");
        assert_eq!(done.routing.state, RoutingState::Done);
    }
}

#[test]
fn a_document_without_its_stored_file_creates_nothing() {
    let mut world = World::choosing(INCOMING, "");
    let document = world.document();
    fs::remove_file(world.store.documents_folder().join(&document)).unwrap();
    let failed = world.route_into(&document, "alpha");
    assert_eq!(failed.routing.reason.as_deref(), Some("source_unreadable"));
    assert_eq!(world.tree(), ["alpha", "beta"]);
}

#[test]
fn a_group_that_pointsman_may_not_give_leaves_no_subfolder() {
    if rustix::process::geteuid().is_root() {
        return;
    }
    let mut world = World::choosing(&format!("{INCOMING}\nfile_group = 4000000001"), "");
    let document = world.document();
    let failed = world.route_into(&document, "alpha");
    assert_eq!(failed.routing.state, RoutingState::Failed);
    assert_eq!(world.tree(), ["alpha", "beta"]);
}

#[test]
fn a_subfolder_that_somebody_makes_just_now_is_used() {
    let mut world = World::choosing(&format!("{INCOMING}\nfile_mode = \"0600\""), "");
    let place = world.path("one/alpha/incoming");
    let made = place.clone();
    world.files.plan(move |op, _| {
        if op == Op::MakeFolder {
            fs::create_dir(&made).unwrap();
            fs::set_permissions(&made, fs::Permissions::from_mode(0o770)).unwrap();
        }
        None
    });
    let document = world.document();
    assert_eq!(
        world.route_into(&document, "alpha").routing.state,
        RoutingState::Done
    );
    assert_eq!(fs::metadata(place).unwrap().mode() & 0o777, 0o770);
}

#[test]
fn with_a_staging_folder_only_the_finished_file_enters_the_chosen_one() {
    let staging = format!("{INCOMING}\nstaging = \"$/staging\"");
    let mut world = World::choosing(&staging, "");
    let document = world.document();
    world.route_into(&document, "alpha");
    assert!(is_in(&world.files.calls(Op::Create)[0], "staging"));
    assert!(world.names("staging").is_empty());
    assert_eq!(world.names("one/alpha/incoming"), [NAME]);
}

// ---- the place of a copy ----

#[test]
fn a_folder_has_its_copy_once_and_another_one_asks() {
    let mut world = World::choosing(INCOMING, "");
    let document = world.partly_chosen();
    // The same folder counts on its copy, taken or not.
    fs::remove_file(world.path("one").join(file("alpha/incoming"))).unwrap();
    let other = world.folder("beta");
    let (outcome, _) = world.choose(&document, "both", other);
    let expected = Outcome::NotStarted(NotStarted::CopyUndecided);
    assert_eq!(outcome, expected);
    assert!(world.names("one/beta").is_empty());

    let done = world.route_into(&document, "alpha");
    assert_eq!(done.routing.state, RoutingState::Done);
    assert_eq!(done.lines[0].step, StepState::Skipped);
    assert_eq!(done.lines[0].earlier, Some(CopyState::Gone));
    assert!(world.names("one/alpha/incoming").is_empty(), "not twice");
    assert_eq!(world.names("two"), [NAME]);
}

#[test]
fn the_copy_in_the_former_folder_is_left_or_removed() {
    for choice in [CopyChoice::Leave, CopyChoice::Remove] {
        let mut world = World::choosing(INCOMING, "");
        let document = world.partly_chosen();
        let copy = world.store.copies(&document).unwrap().remove(0).id;
        let decisions = world.folder_with("beta", &[(&copy, choice)]);
        let done = world.route_with(&document, "both", decisions);
        assert_eq!(done.routing.state, RoutingState::Done);
        assert_eq!(world.names("one/beta/incoming"), [NAME]);
        let is_left = choice == CopyChoice::Leave;
        let former = if is_left {
            CopyState::Left
        } else {
            CopyState::Removed
        };
        assert_eq!(
            world.chosen(&document),
            [(Some("alpha".to_owned()), former), there("beta")]
        );
        assert_eq!(world.names("one/alpha/incoming").is_empty(), !is_left);
        assert_eq!(done.decided.len(), 1);
        assert_eq!(done.decided[0].spot, spot("alpha"));
        // The recent folders, the last one first.
        assert_eq!(
            world.store.recent_folders("one").unwrap(),
            ["beta", "alpha"]
        );
    }
}

#[test]
fn a_former_copy_that_cannot_be_removed_is_named_with_its_folder() {
    let mut world = World::choosing(INCOMING, "");
    let document = world.partly_chosen();
    let copy = world.store.copies(&document).unwrap().remove(0).id;
    world
        .files
        .plan(|op, _| (op == Op::SetAside).then_some(Fault::Errno(13)));
    let decisions = world.folder_with("beta", &[(&copy, CopyChoice::Remove)]);
    let failed = world.route_with(&document, "both", decisions);
    assert_eq!(failed.routing.state, RoutingState::Failed);
    assert_eq!(failed.routing.reason_spot, Some(spot("alpha")));
    assert_eq!(failed.lines[0].spot, spot("beta"));
    assert_eq!(world.names("one/alpha/incoming"), [NAME]);
    assert!(!world.path("one/beta/incoming").exists());
}

#[test]
fn a_choice_made_under_another_configuration_writes_nowhere() {
    let mut world = World::choosing(INCOMING, "");
    let document = world.document();
    let chosen = world.folder("alpha");
    let undecided = Outcome::NotStarted(NotStarted::FolderUndecided);
    let before = world.tree();
    for (settings, is_refused) in [
        ("choose_folder = true\nsubfolder = \"other\"", true),
        (CHOOSE, true),
        ("", true),
        // These change no place.
        (
            "choose_folder = true\nsubfolder = \"incoming\"\nlabel = \"One\"",
            false,
        ),
    ] {
        world.set(settings, "");
        if is_refused {
            let outcome = world.choose(&document, "both", chosen.clone()).0;
            assert_eq!(outcome, undecided, "{settings}");
            assert_eq!(world.tree(), before);
        }
    }
    // Another folder at the same id.
    let text = world.configuration(INCOMING, "", "");
    fs::create_dir(world.path("elsewhere")).unwrap();
    fs::create_dir(world.path("elsewhere/alpha")).unwrap();
    world
        .activate(&text.replacen("/one\"", "/elsewhere\"", 1))
        .unwrap();
    let outcome = world.choose(&document, "both", chosen.clone()).0;
    assert_eq!(outcome, undecided);
    assert!(world.names("elsewhere/alpha").is_empty());
    // An exclusion counts at once.
    world.set(&format!("{INCOMING}\nexclude = [\"al*\"]"), "");
    refused_into(&mut world, "alpha", "folder_missing");
    // No choice at all.
    world.set(INCOMING, "");
    let outcome = world.choose(&document, "both", Decisions::default()).0;
    assert_eq!(outcome, undecided);
    // The place is the same again.
    let done = world.route_with(&document, "both", chosen);
    assert_eq!(done.routing.state, RoutingState::Done);
}

#[test]
fn two_folders_for_one_document_start_one_routing() {
    let mut world = World::choosing(INCOMING, "");
    let document = world.document();
    let first = world.submit(&document, "both", world.folder("alpha"));
    let second = world.submit(&document, "both", world.folder("beta"));
    assert_eq!(first.routing_id, second.routing_id);
    world.executor.tick();
    assert!(world.executor.next().is_none());
    assert_eq!(world.events("routing.started").len(), 1);
    assert_eq!(world.chosen(&document), [there("alpha")]);
    assert!(world.names("one/beta").is_empty());
}

#[test]
fn an_undo_finds_its_copy_after_every_change_of_the_configuration() {
    for settings in [
        INCOMING,
        CHOOSE,
        "",
        "choose_folder = true\nsubfolder = \"other\"",
        "choose_folder = true\nsubfolder = \"incoming\"\nexclude = [\"alpha\"]",
        "staging = \"$/staging\"",
        "path",
    ] {
        let mut world = World::choosing(INCOMING, "");
        let document = world.document();
        let routing = world.route_into(&document, "alpha").routing.id;
        // Files of the same name everywhere else.
        for path in [
            file("one"),
            file("one/alpha"),
            file("one/beta"),
            file("three"),
        ] {
            fs::write(world.path(&path), CONTENT).unwrap();
        }
        if settings == "path" {
            // The staging folder belongs to the new place only, and is not there.
            let staging = format!("{INCOMING}\nstaging = \"$/nowhere\"");
            let text = world.configuration(&staging, "", "");
            fs::create_dir(world.path("elsewhere")).unwrap();
            let text = text.replacen("/one\"", "/elsewhere\"", 1);
            world
                .activate(&text.replace("copy_timeout = 10", "copy_timeout = 1000"))
                .unwrap();
        } else {
            world.set(settings, "");
        }
        let removed = [("one", CopyChoice::Remove), ("two", CopyChoice::Remove)];
        let outcomes = world.undone(&routing, &removed);
        let expected = ["one", "two"].map(|id| (id.to_owned(), CopyOutcome::Removed));
        assert_eq!(outcomes, expected, "{settings}");
        assert!(world.names("one/alpha/incoming").is_empty(), "{settings}");
        for path in [
            file("one"),
            file("one/alpha"),
            file("one/beta"),
            file("three"),
        ] {
            assert_eq!(world.read(&path), CONTENT, "{settings}: {path}");
        }
        // No folder goes with it.
        assert!(world.path("one/alpha/incoming").exists());
        let undone = world.store.routing(&routing).unwrap().unwrap();
        assert_eq!(undone.undo.unwrap().copies[0].spot, spot("alpha"));
        let event = &world.events("routing.undone")[0];
        assert_eq!(event["copies"][0]["chosen_folder"], "alpha");
    }
}

#[test]
fn a_chosen_folder_that_is_gone_takes_its_copy_along_only_with_a_marker() {
    let mut world = World::choosing(MARKED, "");
    let document = world.document();
    let routing = world.route_into(&document, "alpha").routing.id;
    fs::remove_dir_all(world.path("one/alpha")).unwrap();
    let outcomes = world.undone(&routing, &[("two", CopyChoice::Remove)]);
    let expected = [
        ("one".to_owned(), CopyOutcome::Gone),
        ("two".to_owned(), CopyOutcome::Removed),
    ];
    assert_eq!(outcomes, expected);
    let incidents = world.store.open_incidents().unwrap();
    assert_eq!(incidents.len(), 1);
    assert_eq!(incidents[0].kind, IncidentKind::CorrectionNeeded);
    assert_eq!(incidents[0].spot, Some(spot("alpha")));
    let opened = &world.events("incident.opened")[0];
    assert_eq!(opened["chosen_folder"], "alpha");
    assert!(!world.path("one/alpha").exists());

    // Without one, the share may not be mounted.
    for (gone, refusal) in [
        ("one/alpha", Refusal::FolderMissing),
        ("the share", Refusal::FolderMissing),
        ("one", Refusal::Missing),
    ] {
        let mut world = World::choosing(INCOMING, "");
        let document = world.document();
        let routing = world.route_into(&document, "alpha").routing.id;
        if gone == "the share" {
            fs::remove_dir_all(world.path("one")).unwrap();
            fs::create_dir(world.path("one")).unwrap();
        } else {
            fs::remove_dir_all(world.path(gone)).unwrap();
        }
        let before = world.everything();
        let answer = world.undo(&routing, &[("one", CopyChoice::Remove)]);
        let why = Obstacle::NotReady(refusal);
        let expected = TakeBackRefusal::Destinations(vec![(spot("alpha"), why)]);
        assert!(matches!(answer, UndoAnswer::Refused(found) if found == expected));
        assert_eq!(world.everything(), before);
    }
}

#[test]
fn a_link_in_the_place_of_a_folder_never_leads_a_removal_elsewhere() {
    for (replaced, to) in [
        ("one/alpha", "other"),
        ("one/alpha/incoming", "other/incoming"),
    ] {
        let mut world = World::choosing(&format!("{MARKED}\nallow_delete = true"), "");
        let document = world.document();
        let routing = world.route_into(&document, "alpha").routing.id;
        fs::create_dir_all(world.path("other/incoming")).unwrap();
        fs::write(world.path("other/incoming").join(NAME), CONTENT).unwrap();
        fs::remove_dir_all(world.path(replaced)).unwrap();
        symlink(world.path(to), world.path(replaced)).unwrap();
        let outcomes = world.undone(&routing, &[("two", CopyChoice::Remove)]);
        assert_eq!(outcomes[0], ("one".to_owned(), CopyOutcome::Gone));
        assert_eq!(world.names("other/incoming"), [NAME], "{replaced}");
    }
}

/// The folder is replaced by a link between a look at the copy and its removal.
#[test]
fn a_link_that_comes_during_a_removal_leads_nowhere() {
    for number in 1..200 {
        let mut world = World::choosing(&format!("{MARKED}\nallow_delete = true"), "");
        let document = world.document();
        let routing = world.route_into(&document, "alpha").routing.id;
        fs::create_dir_all(world.path("other/incoming")).unwrap();
        fs::write(world.path("other/incoming").join(NAME), CONTENT).unwrap();
        let (alpha, other, away) = (
            world.path("one/alpha"),
            world.path("other"),
            world.path("away"),
        );
        let mut count = 0;
        world.files.plan(move |_, _| {
            count += 1;
            if count == number {
                fs::rename(&alpha, &away).unwrap();
                symlink(&other, &alpha).unwrap();
            }
            None
        });
        world.undo(&routing, &[("two", CopyChoice::Leave)]);
        world.files.clear();
        assert_eq!(world.names("other/incoming"), [NAME], "{number}");
        if !world.path("away").exists() {
            return;
        }
    }
    panic!("more operations than expected");
}

#[test]
fn late_copies_are_watched_in_every_chosen_folder() {
    let settings = format!("{MARKED}\nconsumer = \"takes\"\nexpect_taken_within = 60");
    let mut world = World::choosing(&settings, "");
    for folder in ["alpha", "beta"] {
        let document = add_file(&world.store, NAME, folder.as_bytes());
        world.route_into(&document, folder);
    }
    raw(world.store.data_folder())
        .execute(
            "UPDATE copies SET published_at = '2026-01-01T00:00:00.000Z'",
            [],
        )
        .unwrap();
    let late = |world: &World| -> HashSet<Option<String>> {
        world.executor.watch().tick();
        let incidents = world.store.open_incidents().unwrap().into_iter();
        let copies = incidents.map(|incident| {
            assert_eq!(incident.kind, IncidentKind::CopyNotTaken);
            incident.spot.unwrap().folder
        });
        let copies: Vec<_> = copies.collect();
        assert_eq!(copies.len(), copies.iter().collect::<HashSet<_>>().len());
        copies.into_iter().collect()
    };
    let named = |folders: &[&str]| -> HashSet<Option<String>> {
        folders
            .iter()
            .map(|name| Some((*name).to_owned()))
            .collect()
    };
    assert_eq!(late(&world), named(&["alpha", "beta"]));
    // Also when the subfolder is another one by now.
    world.set(&settings.replace("incoming", "other"), "");
    assert_eq!(late(&world), named(&["alpha", "beta"]));
    fs::remove_file(world.path("one").join(file("alpha/incoming"))).unwrap();
    assert_eq!(late(&world), named(&["beta"]));
    fs::remove_dir_all(world.path("one/beta")).unwrap();
    assert_eq!(late(&world), named(&[]));
}

#[test]
fn a_share_that_comes_back_during_a_look_takes_no_copy_away() {
    let settings = format!("{MARKED}\nconsumer = \"takes\"\nexpect_taken_within = 60");
    let mut world = World::choosing(&settings, "");
    let document = world.document();
    world.route_into(&document, "alpha");
    raw(world.store.data_folder())
        .execute(
            "UPDATE copies SET published_at = '2026-01-01T00:00:00.000Z'",
            [],
        )
        .unwrap();
    // It is away when the folder is opened, and back when the marker is looked for.
    let (one, away) = (world.path("one"), world.path("away"));
    fs::rename(&one, &away).unwrap();
    fs::create_dir(&one).unwrap();
    let back = world.path("away");
    world.files.plan(move |op, _| {
        if op == Op::Exists && back.exists() {
            fs::remove_dir(&one).unwrap();
            fs::rename(&back, &one).unwrap();
        }
        None
    });
    world.executor.watch().tick();
    assert!(!away.exists());
    assert_eq!(world.chosen(&document), [there("alpha")]);
}

// ---- one file that is the copy of two places ----

#[test]
fn a_file_that_is_two_copies_of_a_document_stays_while_one_of_them_counts() {
    // A link leads the second destination into a folder of the first one.
    let mut world = World::choosing(CHOOSE, "");
    symlink(world.path("one/alpha"), world.path("link")).unwrap();
    world.three_at(CHOOSE, "", "link");
    let document = world.document();
    let choice = world.folder("alpha");
    let routing = world.route_with(&document, "all", choice).routing.id;
    let remove = [("one", CopyChoice::Remove), ("two", CopyChoice::Remove)];
    let outcomes = world.undone(&routing, &remove);
    let expected = [
        ("one".to_owned(), CopyOutcome::Left),
        ("two".to_owned(), CopyOutcome::Removed),
        ("three".to_owned(), CopyOutcome::AlreadyPresent),
    ];
    assert_eq!(outcomes, expected);
    let done = world.route(&document, "only-three");
    assert_eq!(done.routing.state, RoutingState::Done);
    assert_eq!(world.names("one/alpha"), [NAME], "done without a copy");
}

#[test]
fn a_routing_never_removes_the_file_that_it_counts_on() {
    for by_link in [true, false] {
        let mut world = World::choosing(CHOOSE, "");
        let document = world.document();
        if by_link {
            symlink(world.path("one/alpha"), world.path("link")).unwrap();
            world.three_at(CHOOSE, "", "link");
        } else {
            // Before, nobody chose a folder in `one`.
            world.three_at("", "", "one/alpha");
        }
        let sent = world.route(&document, "only-three").routing.id;
        world.undone(&sent, &[("three", CopyChoice::Leave)]);
        let three = world.store.copies(&document).unwrap()[0].clone();
        world.three_at(CHOOSE, "", if by_link { "link" } else { "three" });
        // The choice finds the same file there, then fails at `two`.
        world.files.plan(fail_publish("two", libc_eio()));
        let left = world.folder_with("alpha", &[(&three.id, CopyChoice::Leave)]);
        let failed = world.route_with(&document, "both", left);
        assert_eq!(failed.routing.state, RoutingState::Failed);
        world.files.clear();
        assert_eq!(world.chosen(&document), [there("alpha")]);
        // Nor does a person who has it removed while the document waits.
        let desk = world.executor.desk();
        let answer = desk.remove_copy(&document, &three.id, &PersonActor::local());
        assert!(matches!(answer.unwrap(), RemovalAnswer::Shared));
        assert_eq!(world.names("one/alpha"), [NAME]);
        let remove = world.folder_with("alpha", &[(&three.id, CopyChoice::Remove)]);
        let done = world.route_with(&document, "both", remove);
        assert_eq!(done.routing.state, RoutingState::Done);
        assert_eq!(world.names("one/alpha"), [NAME], "by link: {by_link}");
    }
}

#[test]
fn a_folder_that_only_changed_its_capitals_is_the_same_one() {
    let mut world = World::choosing(INCOMING, "");
    fs::create_dir(world.path("one/\u{c9}lan")).unwrap();
    let first = world.document();
    let routing = world.route_into(&first, "\u{c9}lan").routing.id;
    // Such a file system finds the folder under both names; here it gets its first one back.
    let (old, new) = (world.path("one/\u{c9}lan"), world.path("one/e\u{301}LAN"));
    fs::rename(&old, &new).unwrap();
    let second = world.document();
    let choice = Decisions {
        confirm_hold: true,
        ..world.folder("e\u{301}LAN")
    };
    let done = world.route_with(&second, "both", choice);
    assert_eq!(done.lines[0].step, StepState::AlreadyPresent);
    fs::rename(&new, &old).unwrap();
    let outcomes = world.undone(&routing, &[("one", CopyChoice::Remove)]);
    assert_eq!(outcomes[0], ("one".to_owned(), CopyOutcome::Left));
    assert_eq!(world.names("one/\u{c9}lan/incoming"), [NAME]);
}

#[test]
fn the_same_file_in_another_folder_keeps_a_copy_only_while_it_may_be_the_same() {
    // Without a marker, the share of a folder that is not there may not be mounted.
    for (settings, other, expected) in [
        (INCOMING, "there", CopyOutcome::Removed),
        (INCOMING, "silent", CopyOutcome::Left),
        (INCOMING, "gone", CopyOutcome::Left),
        (MARKED, "gone", CopyOutcome::Removed),
    ] {
        let mut world = World::choosing(settings, "");
        let (_, routing) = world.twice("alpha", "beta");
        match other {
            "silent" => world.files.plan(|op, path| {
                let is_other = op == Op::OpenFolder && path.ends_with("beta/incoming");
                is_other.then_some(Fault::Errno(5))
            }),
            "gone" => fs::rename(world.path("one/beta"), world.path("away")).unwrap(),
            _ => {}
        }
        let is_left = expected == CopyOutcome::Left;
        let found = world.executor.desk().survey_undo(&routing).unwrap();
        let found = found.unwrap().unwrap()[0].1;
        let told = [Found::Asks, Found::Unchecked][usize::from(is_left)];
        assert_eq!(found, told, "{other}");
        let outcomes = world.undone(&routing, &[("one", CopyChoice::Remove)]);
        assert_eq!(outcomes[0], ("one".to_owned(), expected), "{other}");
        let is_there = !world.names("one/alpha/incoming").is_empty();
        assert_eq!(is_there, is_left, "{other}");
    }
}

#[test]
fn a_removal_that_was_cut_short_ends_also_when_the_folder_of_another_copy_is_gone() {
    let mut world = World::choosing(INCOMING, "");
    let (first, routing) = world.twice("alpha", "beta");
    let database = raw(world.store.data_folder());
    database
        .execute_batch(
            "CREATE TRIGGER crash BEFORE UPDATE ON copies WHEN NEW.state = 'removed'
             BEGIN SELECT RAISE(ABORT, 'crash'); END",
        )
        .unwrap();
    world.undo(
        &routing,
        &[("one", CopyChoice::Remove), ("two", CopyChoice::Leave)],
    );
    database.execute_batch("DROP TRIGGER crash").unwrap();
    assert!(!world.path("one/alpha/incoming").join(NAME).exists());
    // One that does not answer may be the same: nothing is told yet.
    world.files.plan(|op, path| {
        (op == Op::OpenFolder && path.ends_with("beta/incoming")).then_some(Fault::Errno(5))
    });
    let answer = world.undo(&routing, &[]);
    assert!(matches!(answer, UndoAnswer::Refused(_)), "{answer:?}");
    world.files.clear();
    fs::rename(world.path("one/beta"), world.path("away")).unwrap();
    world.undone(&routing, &[("two", CopyChoice::Leave)]);
    let (_, state) = world.chosen(&first).remove(0);
    assert_eq!(state, CopyState::Removed);
}

#[test]
fn a_folder_that_hangs_holds_the_comparison_of_copies_once() {
    let mut world = World::choosing(CHOOSE, "");
    let (first, routing) = world.twice("alpha", "beta");
    world.undone(&routing, &[("one", CopyChoice::Leave)]);
    let (release, held) = mpsc::channel::<()>();
    let files = Hanging {
        fake: world.files.clone(),
        base: world.path("one/beta"),
        held: Arc::new(Mutex::new(held)),
    };
    world.executor = Executor::with(world.store.clone(), Arc::new(files), TIMING).0;
    let desk = world.executor.desk();
    let copy = world.store.copies(&first).unwrap().remove(0);
    assert_eq!(copy.spot(), spot("alpha"));
    let remove = || {
        let answer = desk.remove_copy(&first, &copy.id, &PersonActor::local());
        answer.unwrap()
    };
    for _ in 0..5 {
        assert!(matches!(remove(), RemovalAnswer::Unchecked));
        assert_eq!(desk.health().abandoned, 1);
    }
    assert_eq!(world.names("one/alpha"), [NAME]);
    drop(release);
    wait_until(|| desk.health().abandoned == 0);
    assert!(matches!(remove(), RemovalAnswer::Done));
    assert!(world.names("one/alpha").is_empty());
    assert_eq!(world.names("one/beta"), [NAME]);
}

#[test]
fn folders_whose_names_differ_only_in_capitals_lose_their_own_copies() {
    let mut world = World::choosing(CHOOSE, "");
    fs::create_dir(world.path("one/Alpha")).unwrap();
    let document = world.document();
    let routing = world.route_into(&document, "alpha").routing.id;
    world.undone(
        &routing,
        &[("one", CopyChoice::Leave), ("two", CopyChoice::Remove)],
    );
    let copy = world.store.copies(&document).unwrap()[0].id.clone();
    let choice = world.folder_with("Alpha", &[(&copy, CopyChoice::Leave)]);
    let routing = world.route_with(&document, "both", choice).routing.id;
    let copies = world.store.copies(&document).unwrap();
    let copy = copies.iter().find(|copy| copy.spot() == spot("Alpha"));
    let choices = BTreeMap::from([(copy.unwrap().id.clone(), CopyChoice::Remove)]);
    let told = copies.iter().map(|copy| copy.id.clone()).collect();
    let desk = world.executor.desk();
    let person = PersonActor::local();
    let mut choices = choices;
    for copy in copies.iter().filter(|copy| copy.spot() != spot("Alpha")) {
        choices.insert(copy.id.clone(), CopyChoice::Leave);
    }
    let answer = desk.undo(&routing, &choices, &told, &person).unwrap();
    assert!(matches!(answer, UndoAnswer::Ended), "{answer:?}");
    assert!(world.names("one/Alpha").is_empty());
    assert_eq!(world.names("one/alpha"), [NAME]);
}

/// A file system that ignores capitals gives one file under both names, as a second link does here.
#[test]
fn one_file_under_two_names_stays_while_one_of_them_counts() {
    for is_one_file in [true, false] {
        let mut world = World::choosing(CHOOSE, "");
        let first = world.document();
        let routing = world.route_into(&first, "alpha").routing.id;
        let name = NAME.to_uppercase();
        let (path, other) = (world.path("one/alpha").join(NAME), world.path("one/alpha"));
        if is_one_file {
            fs::hard_link(path, other.join(&name)).unwrap();
        } else {
            fs::copy(path, other.join(&name)).unwrap();
        }
        let second = add_file(&world.store, &name, CONTENT);
        let choice = Decisions {
            confirm_hold: true,
            ..world.folder("alpha")
        };
        let done = world.route_with(&second, "both", choice);
        assert_eq!(done.lines[0].step, StepState::AlreadyPresent);
        let remove = [("one", CopyChoice::Remove), ("two", CopyChoice::Leave)];
        let outcomes = world.undone(&routing, &remove);
        let expected = if is_one_file {
            CopyOutcome::Left
        } else {
            CopyOutcome::Removed
        };
        assert_eq!(outcomes[0], ("one".to_owned(), expected));
    }
}

#[test]
fn a_waiting_document_gets_again_the_copy_that_went_through_a_link() {
    let mut world = World::choosing(CHOOSE, "");
    symlink(world.path("one/alpha"), world.path("link")).unwrap();
    world.three_at(CHOOSE, "", "link");
    let first = world.document();
    let routing = world.route_into(&first, "alpha").routing.id;
    let second = world.document();
    let other = world.route_with(&second, "only-three", confirmed()).routing;
    world.undone(&other.id, &[]);
    let remove = [("one", CopyChoice::Remove), ("two", CopyChoice::Remove)];
    let outcomes = world.undone(&routing, &remove);
    assert_eq!(outcomes[0], ("one".to_owned(), CopyOutcome::Removed));
    let gone = ("three".to_owned(), CopyState::Removed, true);
    assert_eq!(world.copies(&second), [gone]);
    let done = world.route(&second, "only-three");
    assert_eq!(done.routing.state, RoutingState::Done);
    assert_eq!(world.names("one/alpha"), [NAME], "done without a copy");
}

#[test]
fn a_waiting_document_gets_again_the_copy_that_went_with_another_one() {
    for is_cut_short in [false, true] {
        let mut world = World::choosing(INCOMING, "");
        let first = world.document();
        let routing = world.route_into(&first, "alpha").routing.id;
        let second = world.document();
        let confirm = Decisions {
            confirm_hold: true,
            ..world.folder("alpha")
        };
        fs::remove_file(world.path("two").join(NAME)).unwrap();
        world.files.plan(fail_publish("two", libc_eio()));
        let failed = world.route_with(&second, "both", confirm);
        assert_eq!(failed.routing.state, RoutingState::Failed);
        world.files.clear();
        assert_eq!(world.chosen(&second), [there("alpha")]);

        // The second one keeps the file only while it is being routed.
        let copies = world.store.copies(&first).unwrap();
        let in_alpha = copies.iter().find(|copy| copy.destination_id == "one");
        let twins = || {
            let twins = world.store.removal_twins(&in_alpha.unwrap().into());
            let twins = twins.unwrap().into_iter();
            let of_second = twins.filter(|twin| twin.document_id == second);
            of_second.filter(|twin| twin.is_counted_on).count()
        };
        assert_eq!(twins(), 0);
        let database = raw(world.store.data_folder());
        let becomes = |state: &str| {
            let change = "UPDATE documents SET state = ?2 WHERE id = ?1";
            database.execute(change, [second.as_str(), state]).unwrap();
        };
        becomes("routing");
        assert_eq!(twins(), 1);
        becomes("queued");

        let remove = [("one", CopyChoice::Remove)];
        if is_cut_short {
            // The file is gone from its name, and the store does not know it yet.
            database
                .execute_batch(
                    "CREATE TRIGGER crash BEFORE UPDATE ON copies WHEN NEW.state = 'removed'
                     BEGIN SELECT RAISE(ABORT, 'crash'); END",
                )
                .unwrap();
            let choices = BTreeMap::from([(in_alpha.unwrap().id.clone(), CopyChoice::Remove)]);
            let desk = world.executor.desk();
            let undo = desk.undo(&routing, &choices, &BTreeSet::new(), &PersonActor::local());
            undo.unwrap();
            assert!(!world.path("one/alpha/incoming").join(NAME).exists());
            assert_eq!(world.chosen(&second), [there("alpha")]);
            database.execute_batch("DROP TRIGGER crash").unwrap();
        }
        world.undone(&routing, &remove);
        assert!(world.names("one/alpha/incoming").is_empty());
        let done = world.route_into(&second, "alpha");
        assert_eq!(done.routing.state, RoutingState::Done);
        assert_eq!(world.names("one/alpha/incoming"), [NAME]);
    }
}

#[test]
fn a_staging_folder_inside_the_destination_is_never_offered() {
    let mut world = World::choosing(CHOOSE, "");
    for folder in ["one/work", "one/deep/er"] {
        fs::create_dir_all(world.path(folder)).unwrap();
    }
    symlink(world.path("one/beta"), world.path("link")).unwrap();
    let root = world.root.path().to_str().unwrap().to_owned();
    for (staging, offered) in [
        ("one/work", ["alpha", "beta", "deep"]),
        ("one/deep/er", ["alpha", "beta", "work"]),
        ("link", ["alpha", "deep", "work"]),
    ] {
        world.set(&format!("{CHOOSE}\nstaging = \"{root}/{staging}\""), "");
        assert_eq!(world.listed().unwrap(), offered, "{staging}");
    }
    let document = world.document();
    let refused = world.route_into(&document, "beta");
    assert_eq!(refused.routing.reason.as_deref(), Some("folder_missing"));
    let done = world.route_into(&document, "alpha");
    assert_eq!(done.routing.state, RoutingState::Done);
    assert_eq!(world.names("one/alpha"), [NAME]);
    assert!(world.names("one/beta").is_empty());
}

// ---- a stop at any point ----

/// What must hold once Pointsman is back: nothing is lost, the copies that it knows are
/// where they are, no other folder was made, and the same choice ends without a second copy.
fn recovers(world: &mut World, document: &str, at: &str) {
    revive(world.store.data_folder());
    world.files.clear();
    let before = world.tree();
    world.restart();
    let original = world.store.documents_folder().join(document);
    assert_eq!(fs::read(original).unwrap(), CONTENT, "{at}");
    for made in [&before, &world.tree()] {
        let folders = ["alpha", "alpha/incoming", "beta"];
        let foreign = made
            .iter()
            .find(|name| !folders.contains(&name.as_str()) && !name.starts_with("alpha/incoming/"));
        assert_eq!(foreign, None, "{at}");
    }
    let is_there = world.path("one").join(file("alpha/incoming")).exists();
    if world.state(document) == "queued" {
        assert_eq!(!world.chosen(document).is_empty(), is_there, "{at}");
        let done = world.route_into(document, "alpha");
        assert_eq!(done.routing.state, RoutingState::Done, "{at}");
        assert_eq!(done.lines[0].step == StepState::Skipped, is_there, "{at}");
    }
    assert_eq!(world.state(document), "routed", "{at}");
    assert_eq!(world.chosen(document), [there("alpha")], "{at}");
    assert_eq!(world.names("one/alpha/incoming"), [NAME], "{at}");
    assert_eq!(world.names("two"), [NAME], "{at}");
    world.restart();
    assert_eq!(world.names("one/alpha/incoming"), [NAME], "{at}");
    assert!(world.store.leftover_parts().unwrap().is_empty(), "{at}");
}

#[test]
fn a_stop_at_any_file_operation_is_settled_at_the_next_start() {
    let mut stops = 0;
    for happens in [false, true] {
        for operation in 0.. {
            let settings = format!("{MARKED}\nfile_mode = \"0660\"");
            let mut world = World::choosing(&settings, "");
            let document = world.document();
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
            let decisions = world.folder("alpha");
            world.choose(&document, "both", decisions);
            if !*reached.lock().unwrap() {
                break;
            }
            stops += 1;
            let at = format!("operation {operation}, done: {happens}");
            recovers(&mut world, &document, &at);
        }
    }
    assert!(stops > 40, "{stops}");
}

#[test]
fn a_stop_at_any_write_is_settled_at_the_next_start() {
    for (change, when) in [
        ("INSERT ON routings", "1"),
        ("INSERT ON steps", "NEW.chosen_folder IS NOT NULL"),
        ("INSERT ON journal_events", "NEW.kind = 'routing.started'"),
        // Where the step gets the place that a look at the disk found.
        (
            "UPDATE ON steps",
            "NEW.destination_path IS NOT OLD.destination_path",
        ),
        ("UPDATE ON steps", "NEW.state = 'staged'"),
        ("UPDATE ON steps", "NEW.state = 'publishing'"),
        ("INSERT ON copies", "NEW.chosen_folder IS NOT NULL"),
        ("INSERT ON copies", "NEW.chosen_folder IS NULL"),
        ("UPDATE ON routings", "NEW.state = 'done'"),
        ("INSERT ON journal_events", "NEW.kind = 'routing.done'"),
    ] {
        let mut world = World::choosing(MARKED, "");
        let document = world.document();
        let mut triggers = format!(
            "CREATE TRIGGER crash BEFORE {change} WHEN {when}
             BEGIN SELECT RAISE(ABORT, 'crash'); END;"
        );
        // Neither can it write that it stopped.
        for state in ["failed", "refused", "incomplete"] {
            triggers += &format!(
                "CREATE TRIGGER mute_{state} BEFORE UPDATE ON routings WHEN NEW.state = '{state}'
                 BEGIN SELECT RAISE(ABORT, 'crash'); END;"
            );
        }
        let database = raw(world.store.data_folder());
        database.execute_batch(&triggers).unwrap();
        let decisions = world.folder("alpha");
        let outcome = world.choose(&document, "both", decisions).0;
        assert_eq!(outcome, Outcome::Broken, "{change} {when}");
        recovers(&mut world, &document, &format!("{change} {when}"));
    }
}

#[test]
fn a_stop_while_the_share_goes_leaves_the_step_open_until_it_is_back() {
    let mut world = World::choosing(MARKED, "");
    let document = world.document();
    kill_at_copy(&mut world, &document);
    fs::rename(world.path("one"), world.path("away")).unwrap();
    fs::create_dir(world.path("one")).unwrap();
    world.restart();
    assert!(world.chosen(&document).is_empty());
    // Also for a person who would go on without the copy: the share only has to come back.
    for decisions in [world.folder("beta"), world.without_copy(&document, "beta")] {
        let outcome = world.choose(&document, "both", decisions).0;
        let uncertain = NotStarted::Uncertain(vec![spot("alpha")]);
        assert_eq!(outcome, Outcome::NotStarted(uncertain));
        assert!(world.tree().is_empty());
    }

    fs::remove_dir(world.path("one")).unwrap();
    fs::rename(world.path("away"), world.path("one")).unwrap();
    // The other folder: its copy in the first one is known by now.
    let outcome = world.choose(&document, "both", world.folder("beta")).0;
    assert_eq!(outcome, Outcome::NotStarted(NotStarted::CopyUndecided));
    assert_eq!(world.chosen(&document), [there("alpha")]);
    assert_eq!(world.events("routing.settled")[0]["chosen_folder"], "alpha");
    let done = world.route_into(&document, "alpha");
    assert_eq!(done.lines[0].step, StepState::Skipped);
    assert_eq!(world.names("one/alpha/incoming"), [NAME]);
}

/// The folder went after a stop that came before or after the rename: nothing tells which.
#[test]
fn a_copy_that_nothing_tells_of_is_made_again_only_when_a_person_says_so() {
    for (settings, published, comes_back) in [
        (MARKED, false, true),
        (MARKED, false, false),
        (MARKED, true, true),
        (MARKED, true, false),
        (INCOMING, false, false),
        (INCOMING, true, false),
    ] {
        let at = format!("{settings}, published: {published}, comes back: {comes_back}");
        let mut world = World::choosing(settings, "");
        let document = world.document();
        if published {
            kill_at_copy(&mut world, &document);
        } else {
            kill_before_publish(&mut world, &document);
        }
        fs::rename(world.path("one/alpha"), world.path("away")).unwrap();
        world.restart();
        assert!(world.chosen(&document).is_empty(), "{at}");
        let lost = NotStarted::CopyUnconfirmed(vec![spot("alpha")]);
        let lost = Outcome::NotStarted(lost);
        for folder in ["alpha", "beta"] {
            let choice = world.folder(folder);
            let outcome = world.choose(&document, "both", choice).0;
            assert_eq!(outcome, lost, "{at}");
        }
        assert!(world.names("one/beta").is_empty(), "{at}");

        if comes_back {
            // Pointsman finds out by itself.
            fs::rename(world.path("away"), world.path("one/alpha")).unwrap();
            let done = world.route_into(&document, "alpha");
            assert_eq!(done.routing.state, RoutingState::Done, "{at}");
            assert_eq!(done.lines[0].step == StepState::Skipped, published, "{at}");
        } else {
            // Another folder of the same name tells nothing either.
            fs::create_dir_all(world.path("one/alpha/incoming")).unwrap();
            let choice = world.folder("alpha");
            assert_eq!(world.choose(&document, "both", choice).0, lost, "{at}");
            let choice = world.without_copy(&document, "alpha");
            let done = world.route_with(&document, "both", choice);
            assert_eq!(done.routing.state, RoutingState::Done, "{at}");
            assert_eq!(done.lines[0].step, StepState::Published, "{at}");
            let without = json!([{"destination_id": "one", "chosen_folder": "alpha"}]);
            let started = world.events("routing.started");
            assert_eq!(started.last().unwrap()["unconfirmed"], without, "{at}");
            assert_eq!(started[0].get("unconfirmed"), None, "{at}");
        }
        assert_eq!(world.chosen(&document), [there("alpha")], "{at}");
        assert_eq!(world.names("one/alpha/incoming"), [NAME], "{at}");
        world.restart();
        assert!(world.store.leftover_parts().unwrap().is_empty(), "{at}");
    }
}

#[test]
fn a_person_goes_on_without_a_folder_that_is_gone() {
    for settings in [MARKED, INCOMING] {
        for discards in [false, true] {
            let mut world = World::choosing(settings, "");
            let document = world.document();
            kill_before_publish(&mut world, &document);
            fs::rename(world.path("one/alpha"), world.path("away")).unwrap();
            world.restart();
            let first = world.store.last_routing(&document).unwrap().unwrap().id;
            if discards {
                let none = BTreeMap::new();
                let nothing = BTreeSet::new();
                let person = PersonActor::local();
                let desk = world.executor.desk();
                let answer = desk.discard_document(&document, &none, &nothing, &nothing, &person);
                let why = vec![(spot("alpha"), Obstacle::NoAnswer)];
                let refused = DiscardAnswer::Refused(TakeBackRefusal::Destinations(why));
                assert_eq!(format!("{:?}", answer.unwrap()), format!("{refused:?}"));
                let answer = world.discard_with(&document, &[]);
                assert!(matches!(answer, DiscardAnswer::Discarded(_)), "{answer:?}");
            } else {
                let choice = world.without_copy(&document, "beta");
                let done = world.route_with(&document, "both", choice);
                assert_eq!(done.routing.state, RoutingState::Done);
                assert_eq!(world.names("one/beta/incoming"), [NAME]);
            }
            // It goes on saying that nobody knows, until the folder is back with the unfinished
            // file, which goes.
            let told = |world: &World| {
                let told = world.store.routing(&first).unwrap().unwrap();
                told.lines[0].step
            };
            world.restart();
            assert_eq!(told(&world), StepState::Uncertain);
            fs::rename(world.path("away"), world.path("one/alpha")).unwrap();
            assert_eq!(world.names("one/alpha/incoming").len(), 1);
            world.restart();
            assert!(world.names("one/alpha/incoming").is_empty());
            assert_eq!(told(&world), StepState::NotPublished);
            assert!(world.store.leftover_parts().unwrap().is_empty());
        }
    }
}

#[test]
fn a_routing_into_a_folder_that_came_back_cleans_it_up() {
    let mut world = World::choosing(MARKED, "");
    let document = world.document();
    kill_before_publish(&mut world, &document);
    fs::rename(world.path("one/alpha"), world.path("away")).unwrap();
    world.restart();
    // The entry that goes elsewhere fails, and the first folder comes back.
    let goes_on = Decisions {
        folder: None,
        ..world.without_copy(&document, "beta")
    };
    world.files.plan(fail_publish("three", libc_eio()));
    let failed = world.route_with(&document, "only-three", goes_on);
    assert_eq!(failed.routing.state, RoutingState::Failed);
    world.files.clear();
    fs::rename(world.path("away"), world.path("one/alpha")).unwrap();
    let done = world.route_into(&document, "alpha");
    assert_eq!(done.routing.state, RoutingState::Done);
    assert_eq!(world.names("one/alpha/incoming"), [NAME]);
}

#[test]
fn an_unfinished_file_in_a_folder_that_went_is_deleted_once_it_is_back() {
    let mut world = World::choosing(MARKED, "");
    let document = world.document();
    let (alpha, away) = (world.path("one/alpha"), world.path("away"));
    world.files.plan(move |op, path| {
        let is_two = op == Op::Create && is_in(path, "two");
        if is_two {
            fs::rename(&alpha, &away).unwrap();
        }
        is_two.then_some(Fault::Errno(5))
    });
    let failed = world.route_into(&document, "alpha");
    assert_eq!(failed.routing.state, RoutingState::Failed);
    world.files.clear();
    world.restart();
    assert_eq!(world.names("away/incoming").len(), 1);
    fs::rename(world.path("away"), world.path("one/alpha")).unwrap();
    world.restart();
    assert!(world.names("one/alpha/incoming").is_empty());
    assert!(world.store.leftover_parts().unwrap().is_empty());
}

/// What a person says of a copy that nothing tells of counts once, for what they asked then.
#[test]
fn a_confirmation_counts_only_for_the_action_that_it_was_given_to() {
    for action in [
        "refused routing",
        "failed routing",
        "undone routing",
        "refused discard",
        "returned discard",
    ] {
        for comes_back in [true, false] {
            let at = format!("{action}, comes back: {comes_back}");
            let mut world = World::choosing(MARKED, "");
            let document = world.document();
            // A copy that stays, for a discard that can be refused.
            let sent = world.route(&document, "only-three").routing.id;
            world.undone(&sent, &[("three", CopyChoice::Leave)]);
            let three = world.store.copies(&document).unwrap()[0].id.clone();
            let leaves = |choice: Decisions| Decisions {
                copies: BTreeMap::from([(three.clone(), CopyChoice::Leave)]),
                ..choice
            };
            let choice = leaves(world.folder("alpha"));
            kill_at_copy_with(&mut world, &document, choice);
            fs::rename(world.path("one/alpha"), world.path("away")).unwrap();
            world.restart();
            let steps = world.store.unsettled_steps(&document).unwrap();
            let steps: BTreeSet<_> = steps.into_iter().map(|step| step.id).collect();
            assert_eq!(steps.len(), 1);

            let without = leaves(world.without_copy(&document, "beta"));
            let left = BTreeMap::from([(three.clone(), CopyChoice::Leave)]);
            let told = BTreeSet::from([three.clone()]);
            let person = PersonActor::local();
            let discard = |world: &World| {
                let desk = world.executor.desk();
                desk.discard_document(&document, &left, &told, &steps, &person)
                    .unwrap()
            };
            match action {
                "refused routing" => {
                    fs::rename(world.path("two"), world.path("two away")).unwrap();
                    let refused = world.route_with(&document, "both", without);
                    assert_eq!(refused.routing.state, RoutingState::Refused, "{at}");
                    fs::rename(world.path("two away"), world.path("two")).unwrap();
                }
                "failed routing" => {
                    world.files.plan(fail_publish("incoming", libc_eio()));
                    let failed = world.route_with(&document, "both", without);
                    assert_eq!(failed.routing.state, RoutingState::Failed, "{at}");
                    world.files.clear();
                }
                "undone routing" => {
                    let done = world.route_with(&document, "both", without);
                    assert_eq!(done.routing.state, RoutingState::Done, "{at}");
                    let choices = [
                        ("one", CopyChoice::Remove),
                        ("two", CopyChoice::Remove),
                        ("three", CopyChoice::Leave),
                    ];
                    world.undone(&done.routing.id, &choices);
                }
                "refused discard" => {
                    fs::rename(world.path("three"), world.path("three away")).unwrap();
                    let answer = discard(&world);
                    assert!(matches!(answer, DiscardAnswer::Refused(_)), "{answer:?}");
                    fs::rename(world.path("three away"), world.path("three")).unwrap();
                }
                _ => {
                    let DiscardAnswer::Discarded(id) = discard(&world) else {
                        panic!("not discarded");
                    };
                    let event = &world.events("document.discarded")[0];
                    let without = json!([{"destination_id": "one", "chosen_folder": "alpha"}]);
                    assert_eq!(event["unconfirmed"], without);
                    let desk = world.executor.desk();
                    let answer = desk.return_document(&id, &person).unwrap();
                    assert!(matches!(answer, ReturnAnswer::Returned), "{answer:?}");
                }
            }

            let expected = if comes_back {
                // Pointsman finds the copy by itself, and the person decides about it.
                fs::rename(world.path("away"), world.path("one/alpha")).unwrap();
                NotStarted::CopyUndecided
            } else {
                NotStarted::CopyUnconfirmed(vec![spot("alpha")])
            };
            let choice = leaves(world.folder("beta"));
            let outcome = world.choose(&document, "both", choice).0;
            assert_eq!(outcome, Outcome::NotStarted(expected), "{at}");
            assert!(world.names("two").is_empty(), "{at}");
            let found = world.chosen(&document).contains(&there("alpha"));
            assert_eq!(found, comes_back, "{at}");
        }
    }
}

#[test]
fn a_copy_that_nothing_tells_of_is_never_taken_for_a_later_one_of_the_same_folder() {
    let mut world = World::choosing(MARKED, "");
    let document = world.document();
    kill_at_copy(&mut world, &document);
    fs::rename(world.path("one/alpha"), world.path("away")).unwrap();
    world.restart();
    fs::create_dir(world.path("one/alpha")).unwrap();
    let choice = world.without_copy(&document, "alpha");
    let done = world.route_with(&document, "both", choice);
    assert_eq!(done.routing.state, RoutingState::Done);
    // The file that has the name is the new copy.
    for _ in 0..2 {
        world.restart();
        assert_eq!(world.chosen(&document), [there("alpha")]);
        assert_eq!(world.store.unsettled_steps(&document).unwrap().len(), 1);
    }
    let remove = [("one", CopyChoice::Remove), ("two", CopyChoice::Remove)];
    world.undone(&done.routing.id, &remove);
    assert!(world.names("one/alpha/incoming").is_empty());
}

#[test]
fn an_undo_finds_a_copy_that_came_back_and_leaves_it() {
    let mut world = World::choosing(MARKED, "");
    let document = world.document();
    kill_at_copy(&mut world, &document);
    fs::rename(world.path("one/alpha"), world.path("away")).unwrap();
    world.restart();
    let choice = world.without_copy(&document, "beta");
    let done = world.route_with(&document, "both", choice);
    fs::rename(world.path("away"), world.path("one/alpha")).unwrap();
    let copies = world.store.copies(&document).unwrap();
    let choices = copies
        .iter()
        .map(|copy| (copy.id.clone(), CopyChoice::Remove));
    let told = copies.iter().map(|copy| copy.id.clone()).collect();
    let (desk, person) = (world.executor.desk(), PersonActor::local());
    let answer = desk.undo(&done.routing.id, &choices.collect(), &told, &person);
    assert!(matches!(answer.unwrap(), UndoAnswer::Ended));
    assert_eq!(world.names("one/alpha/incoming"), [NAME]);
    assert!(world.names("one/beta/incoming").is_empty());
    // It counts as delivered, and the next choice asks about it.
    let outcome = world.choose(&document, "both", world.folder("beta")).0;
    assert_eq!(outcome, Outcome::NotStarted(NotStarted::CopyUndecided));
}

/// Another folder has the name by now, with a file that has the name of the copy.
#[test]
fn a_file_with_other_content_tells_nothing_of_a_copy_in_a_chosen_folder() {
    for published in [false, true] {
        let mut world = World::choosing(MARKED, "");
        let document = world.document();
        if published {
            kill_at_copy(&mut world, &document);
        } else {
            kill_before_publish(&mut world, &document);
        }
        fs::rename(world.path("one/alpha"), world.path("away")).unwrap();
        fs::create_dir_all(world.path("one/alpha/incoming")).unwrap();
        let other = world.path("one/alpha/incoming").join(NAME);
        fs::write(&other, "another scan").unwrap();
        world.restart();
        let outcome = world.choose(&document, "both", world.folder("alpha")).0;
        let lost = NotStarted::CopyUnconfirmed(vec![spot("alpha")]);
        assert_eq!(outcome, Outcome::NotStarted(lost), "{published}");
        let choice = world.without_copy(&document, "alpha");
        let done = world.route_with(&document, "both", choice);
        assert_eq!(done.lines[0].step, StepState::Published);
        assert_eq!(world.names("one/alpha/incoming").len(), 2);
        assert_eq!(fs::read(other).unwrap(), b"another scan");
    }
}

#[test]
fn a_file_found_after_a_look_that_found_nothing_is_never_deleted() {
    for is_first_look in [false, true] {
        let mut world = World::choosing(MARKED, "");
        let document = world.document();
        kill_at_copy(&mut world, &document);
        if !is_first_look {
            fs::rename(world.path("one/alpha"), world.path("away")).unwrap();
            world.restart();
            // A person puts the document there by hand.
            fs::create_dir_all(world.path("one/alpha/incoming")).unwrap();
            let file = world.path("one/alpha/incoming").join(NAME);
            fs::write(file, CONTENT).unwrap();
        }
        world.restart();
        let done = world.route_into(&document, "alpha");
        assert_eq!(done.lines[0].step, StepState::Skipped);
        let copies = world.copies(&document);
        let found = ("one".to_owned(), CopyState::Present, !is_first_look);
        assert!(copies.contains(&found), "{copies:?}");
        assert!(world.store.leftover_parts().unwrap().is_empty());
        let remove = [("one", CopyChoice::Remove), ("two", CopyChoice::Remove)];
        world.undone(&done.routing.id, &remove);
        let is_gone = world.names("one/alpha/incoming").is_empty();
        assert_eq!(is_gone, is_first_look);
    }
}

#[test]
fn a_document_whose_lost_copy_has_no_destination_any_more_can_still_be_sent() {
    let mut world = World::choosing(MARKED, "");
    let document = world.document();
    kill_at_copy(&mut world, &document);
    fs::rename(world.path("one/alpha"), world.path("away")).unwrap();
    world.restart();
    let DiscardAnswer::Discarded(id) = world.discard_with(&document, &[]) else {
        panic!("not discarded");
    };
    let text = world.configuration(MARKED, "", "");
    let text = text.replace("id = \"one\"", "id = \"new\"");
    let text = text.replace("copy = \"one\"", "copy = \"new\"");
    world.activate(&text).unwrap();
    let person = PersonActor::local();
    let desk = world.executor.desk();
    desk.return_document(&id, &person).unwrap();
    let outcome = world
        .choose(&document, "only-three", Decisions::default())
        .0;
    let lost = NotStarted::CopyUnconfirmed(vec![spot("alpha")]);
    assert_eq!(outcome, Outcome::NotStarted(lost));
    let choice = Decisions {
        folder: None,
        ..world.without_copy(&document, "beta")
    };
    let done = world.route_with(&document, "only-three", choice);
    assert_eq!(done.routing.state, RoutingState::Done);
}

/// The share of the former folder of the destination does not come back.
#[test]
fn a_document_whose_lost_copy_was_at_a_former_place_can_still_be_sent() {
    let mut world = World::choosing(MARKED, "");
    let document = world.document();
    kill_at_copy(&mut world, &document);
    fs::rename(world.path("one"), world.path("moved")).unwrap();
    fs::remove_dir_all(world.path("moved/alpha")).unwrap();
    world.restart();
    let outcome = world.choose(&document, "both", world.folder("beta")).0;
    let uncertain = NotStarted::Uncertain(vec![spot("alpha")]);
    assert_eq!(outcome, Outcome::NotStarted(uncertain));

    let text = world.configuration(MARKED, "", "");
    world
        .activate(&text.replacen("/one\"", "/moved\"", 1))
        .unwrap();
    let outcome = world.choose(&document, "both", world.folder("beta")).0;
    let lost = NotStarted::CopyUnconfirmed(vec![spot("alpha")]);
    assert_eq!(outcome, Outcome::NotStarted(lost));
    let choice = world.without_copy(&document, "beta");
    let done = world.route_with(&document, "both", choice);
    assert_eq!(done.routing.state, RoutingState::Done);
    assert_eq!(world.names("moved/beta/incoming"), [NAME]);
}

/// Ends the process once the copy is ready in the chosen folder, without its name.
fn kill_before_publish(world: &mut World, document: &str) {
    let folder = world.store.data_folder().to_owned();
    let mut is_dead = false;
    world.files.plan(move |op, _| {
        if op == Op::Publish && !is_dead {
            is_dead = true;
            kill(&folder);
        }
        (is_dead && op != Op::ReadBack).then_some(Fault::Errno(5))
    });
    let decisions = world.folder("alpha");
    assert_eq!(world.choose(document, "both", decisions).0, Outcome::Broken);
    revive(world.store.data_folder());
    world.files.clear();
    let names = world.names("one/alpha/incoming");
    assert!(names.len() == 1 && names[0].ends_with(".part"), "{names:?}");
}

/// Ends the process once the chosen folder has its copy, before the store knows it.
fn kill_at_copy(world: &mut World, document: &str) {
    let decisions = world.folder("alpha");
    kill_at_copy_with(world, document, decisions);
}

fn kill_at_copy_with(world: &mut World, document: &str, decisions: Decisions) {
    let database = raw(world.store.data_folder());
    database
        .execute_batch(
            "CREATE TRIGGER crash BEFORE INSERT ON copies
             BEGIN SELECT RAISE(ABORT, 'crash'); END",
        )
        .unwrap();
    assert_eq!(world.choose(document, "both", decisions).0, Outcome::Broken);
    database.execute_batch("DROP TRIGGER crash").unwrap();
}
