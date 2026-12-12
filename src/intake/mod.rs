//! Takes the files of the inputs into the data folder, as documents.
//!
//! A source is deleted last: its copy was read back, is in place, and its document is
//! committed. Whatever goes wrong before leaves the source where it is. No message
//! logged here holds a file name or a path.

mod files;
mod status;

use std::cell::Cell;
use std::collections::{HashMap, HashSet};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::time::{Duration, Instant};
use std::{fs, io, thread};

use globset::{Glob, GlobSet, GlobSetBuilder};

use crate::config::{Config, Input};
use crate::store::{Error, NewDocument, Pause, Store, Taking};
use files::{CopyError, Files, Found, Identity, Kind, System};
pub use status::{InputStatus, MIB, Monitor, Reason, SourceKept, Space, Unavailable};

/// How often the task looks for an input whose scan is due.
const TICK: Duration = Duration::from_secs(1);

/// Folder of the unfinished copies in the data folder.
const COPIES_FOLDER: &str = "tmp";

/// A file takes part in at least this many scans before it is taken.
const SCANS: u32 = 2;

/// Tells the time; a test gives its own.
type Clock = Box<dyn Fn() -> Instant + Send>;

pub struct Intake {
    store: Arc<Store>,
    clock: Clock,
    monitor: Monitor,
    inputs: HashMap<String, Watched>,
    /// Set when the process stops: no other file is started.
    stopping: Arc<AtomicBool>,
    /// The last tick could not read or write the database.
    failing: bool,
    /// The last pause or resumption written for each cause.
    invalid: Cell<Option<bool>>,
    low_space: Cell<Option<bool>>,
}

/// What intake remembers of an input. A restart forgets it.
#[derive(Default)]
struct Watched {
    last_scan: Option<Instant>,
    files: HashMap<PathBuf, Observation>,
    /// The last availability written to the journal.
    available: Option<bool>,
    /// Size of the next file when the free space is too small to take it, or 0.
    blocked: u64,
}

struct Observation {
    identity: Identity,
    /// First seen like this.
    since: Instant,
    scans: u32,
    /// The last attempt to take it failed for this reason.
    problem: Option<Problem>,
    /// The document taken from it, when it could not be deleted.
    document: Option<(String, SourceKept)>,
    /// Its copy is in place, but the document was not committed.
    placed: Option<Copied>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Problem {
    Unreadable,
    /// The data folder or the copy in it.
    Internal,
}

#[derive(Clone)]
struct Copied {
    id: String,
    fingerprint: String,
}

impl Observation {
    fn new(identity: Identity, now: Instant) -> Self {
        Self {
            identity,
            since: now,
            scans: 1,
            problem: None,
            document: None,
            placed: None,
        }
    }

    /// What to count the file as while it waits.
    fn waiting_reason(&self) -> Reason {
        match self.problem {
            Some(Problem::Unreadable) => Reason::Unreadable,
            _ => Reason::Waiting,
        }
    }

    /// Starts a new quiet period.
    fn restart(&mut self, now: Instant, problem: Option<Problem>) {
        *self = Self {
            problem,
            ..Self::new(self.identity, now)
        };
    }
}

/// One scan: what does not change while it runs.
struct Scan<'a> {
    revision: i64,
    input: &'a Input,
    floor: u64,
    /// When the scan started. Later moments are read from the clock: a copy can last.
    now: Instant,
}

impl Intake {
    /// Prepares the folders of the data folder and drops unfinished copies.
    pub fn new(store: Arc<Store>) -> io::Result<Self> {
        Self::with_files(store, System, Box::new(Instant::now))
    }

    fn with_files(
        store: Arc<Store>,
        files: impl Files + 'static,
        clock: Clock,
    ) -> io::Result<Self> {
        let copies = store.data_folder().join(COPIES_FOLDER);
        for folder in [&copies, &store.documents_folder()] {
            match fs::create_dir(folder) {
                Err(error) if error.kind() != io::ErrorKind::AlreadyExists => return Err(error),
                _ => {}
            }
        }
        fs::File::open(store.data_folder())?.sync_all()?;
        for copy in fs::read_dir(&copies)? {
            let copy = copy?;
            // Some systems add their own folders everywhere.
            if !copy.file_type()?.is_dir() {
                fs::remove_file(copy.path())?;
            }
        }
        Ok(Self {
            monitor: Monitor::new(store.data_folder().to_owned(), files),
            store,
            clock,
            inputs: HashMap::new(),
            stopping: Arc::default(),
            failing: false,
            invalid: Cell::default(),
            low_space: Cell::default(),
        })
    }

    pub fn monitor(&self) -> Monitor {
        self.monitor.clone()
    }

    /// Runs on its own thread until the returned handle stops it.
    pub fn start(mut self) -> io::Result<Task> {
        let stopping = self.stopping.clone();
        let (stop, stopped) = mpsc::channel();
        let (end, ended) = mpsc::channel();
        thread::Builder::new()
            .name("intake".to_owned())
            .spawn(move || {
                // Dropped with the thread, which tells the other end.
                let _end: Sender<()> = end;
                loop {
                    if catch_unwind(AssertUnwindSafe(|| self.tick())).is_err() {
                        tracing::error!("intake panicked and starts again");
                        self.inputs.clear();
                    }
                    if stopped.recv_timeout(TICK) != Err(RecvTimeoutError::Timeout) {
                        return;
                    }
                }
            })?;
        Ok(Task {
            stopping,
            stop,
            ended,
        })
    }

    /// Scans each input whose scan is due.
    fn tick(&mut self) {
        let result = self.try_tick();
        match &result {
            // Once, not at each tick.
            Err(error) if !self.failing => tracing::error!(%error, "intake failed"),
            Ok(()) if self.failing => tracing::info!("intake works again"),
            _ => {}
        }
        self.failing = result.is_err();
    }

    fn try_tick(&mut self) -> Result<(), Error> {
        let Some(revision) = self.store.active()? else {
            return Ok(());
        };
        let Ok(config) = &revision.config else {
            return self.record_pause(&self.invalid, Pause::ConfigInvalid, true);
        };
        self.record_pause(&self.invalid, Pause::ConfigInvalid, false)?;
        if config.inputs.is_empty() {
            // No scan is left to notice that space is back.
            self.monitor.lock().low_space = false;
        }

        let configured = |id: &String| config.inputs.iter().any(|input| input.id == *id);
        self.inputs.retain(|id, _| configured(id));
        self.monitor.lock().inputs.retain(|id, _| configured(id));

        let mut result = Ok(());
        for input in &config.inputs {
            if self.stopping.load(Ordering::Relaxed) {
                break;
            }
            let interval = Duration::from_secs(input.scan_interval.unsigned_abs());
            // For each input: the one before may have copied for minutes.
            let now = (self.clock)();
            let watched = self.inputs.entry(input.id.clone()).or_default();
            if watched
                .last_scan
                .is_some_and(|last| now.saturating_duration_since(last) < interval)
            {
                continue;
            }
            watched.last_scan = Some(now);
            let scanned = self.scan_once(config, revision.number, input, now);
            result = result.and(scanned);
        }
        result
    }

    /// Lists one input once, and takes what is ready.
    fn scan_once(
        &mut self,
        config: &Config,
        revision: i64,
        input: &Input,
        now: Instant,
    ) -> Result<(), Error> {
        let scan = Scan {
            revision,
            input,
            floor: status::floor(config),
            now,
        };
        // Taken out, so that the methods below can borrow the rest.
        let mut watched = self.inputs.remove(&input.id).unwrap_or_default();
        let mut status = InputStatus::default();
        let result = self.scan(&scan, &mut watched, &mut status);
        status.failed |= result.is_err();
        for observation in watched.files.values() {
            status.failed |= observation.problem == Some(Problem::Internal);
            if let Some((_, reason)) = &observation.document {
                status.source_kept = Some(*reason);
            }
        }
        self.inputs.insert(input.id.clone(), watched);
        self.monitor.lock().inputs.insert(input.id.clone(), status);
        result
    }

    fn scan(
        &self,
        scan: &Scan,
        watched: &mut Watched,
        status: &mut InputStatus,
    ) -> Result<(), Error> {
        let input = scan.input;
        watched.blocked = 0;
        let folder = Path::new(&input.path);
        let found = match self.files().list(folder) {
            Ok(found) => found,
            Err(error) => {
                watched.files.clear();
                let reason = Unavailable::from(error.kind());
                status.unavailable = Some(reason);
                let id = &input.id;
                if self
                    .status_of(id)
                    .is_none_or(|last| last.unavailable.is_none())
                {
                    tracing::warn!(input_id = id, reason = reason.as_str(), "input unavailable");
                }
                if watched.available != Some(false) {
                    self.store.record_availability(id, Some(reason.as_str()))?;
                    watched.available = Some(false);
                }
                // Nothing to take, but a pause may start or end.
                return self.take_ready(scan, Vec::new(), watched, status);
            }
        };
        if watched.available != Some(true) {
            self.store.record_availability(&input.id, None)?;
            watched.available = Some(true);
        }

        // After the listing, so that a quiet period never starts before the file was seen.
        let seen = (self.clock)();
        let candidates = self.sort_out(folder, found, &input.ignore, status);
        let present: HashSet<&PathBuf> = candidates.iter().map(|(path, _)| path).collect();
        watched.files.retain(|path, _| present.contains(path));

        let mut ready = Vec::new();
        for (path, identity) in candidates {
            let observation = watched
                .files
                .entry(path.clone())
                .and_modify(|observation| observation.scans += 1)
                .or_insert_with(|| Observation::new(identity, seen));
            if observation.identity != identity {
                *observation = Observation::new(identity, seen);
            }
            if let Some((id, reason)) = observation.document.clone() {
                if reason != SourceKept::Unverified
                    && self.delete_source(scan, &id, &path, observation)?
                {
                    watched.files.remove(&path);
                }
                continue;
            }
            let reason = match self.not_ready(scan, &path, observation) {
                Some(reason) => Some(reason),
                None => match self.finish_earlier(scan, &path, observation)? {
                    Earlier::New => None,
                    Earlier::Kept => continue,
                    Earlier::Gone => {
                        watched.files.remove(&path);
                        continue;
                    }
                    Earlier::Wait(reason) => Some(reason),
                },
            };
            match reason {
                Some(reason) => status.count(reason, 1),
                None => ready.push((path, identity)),
            }
        }
        // In the order the files arrived, as far as their times tell.
        ready.sort_by(|(a, x), (b, y)| (x.version.modified_ns, a).cmp(&(y.version.modified_ns, b)));
        self.take_ready(scan, ready, watched, status)
    }

    /// Counts what is never taken, by reason, and returns the other files.
    fn sort_out(
        &self,
        folder: &Path,
        found: Vec<Found>,
        ignore: &[String],
        status: &mut InputStatus,
    ) -> Vec<(PathBuf, Identity)> {
        let ignored = ignored_names(ignore);
        let is_ignored =
            |name: &str| name.starts_with('.') || name.starts_with("~$") || ignored.is_match(name);
        let mut candidates = Vec::new();
        for Found { name, kind } in found {
            let path = folder.join(&name);
            let name = name.to_str();
            match (kind, name) {
                (Kind::Folder, _) => {
                    if !name.is_some_and(is_ignored)
                        && let Ok(inside) = self.files().list(&path)
                    {
                        let files = inside.iter().filter(|inner| inner.kind != Kind::Folder);
                        status.count(Reason::Subfolder, files.count() as u64);
                    }
                }
                (_, None) => status.count(Reason::UnreadableName, 1),
                (_, Some(name)) if is_ignored(name) => status.count(Reason::Ignored, 1),
                (Kind::Other, _) => status.count(Reason::Unreadable, 1),
                (Kind::File(identity), _) if identity.version.size == 0 => {
                    status.count(Reason::Empty, 1);
                }
                (Kind::File(identity), _) => candidates.push((path, identity)),
            }
        }
        candidates
    }

    /// Why a file cannot be taken yet, if so.
    fn not_ready(&self, scan: &Scan, path: &Path, observation: &mut Observation) -> Option<Reason> {
        let quiet = Duration::from_secs(scan.input.quiet_period.unsigned_abs());
        let unchanged = scan.now.saturating_duration_since(observation.since);
        if observation.scans < SCANS || unchanged < quiet {
            return Some(observation.waiting_reason());
        }
        if !scan.input.check_complete {
            return None;
        }
        match self.files().is_complete(path) {
            Ok(true) => None,
            Ok(false) => Some(Reason::PossiblyIncomplete),
            Err(error) => {
                self.unreadable(scan, observation, error.kind());
                Some(observation.waiting_reason())
            }
        }
    }

    /// Deletes a source that already is a document: the process stopped between the
    /// commit and the deletion.
    fn finish_earlier(
        &self,
        scan: &Scan,
        path: &Path,
        observation: &mut Observation,
    ) -> Result<Earlier, Error> {
        let version = observation.identity.version;
        let pending = self.store.pending_sources(text(path), version)?;
        if pending.is_empty() {
            return Ok(Earlier::New);
        }
        let fingerprint = match self.files().source_fingerprint(path, observation.identity) {
            Ok(Some(fingerprint)) => fingerprint,
            Ok(None) => return Ok(Earlier::Gone),
            Err(error) => {
                self.unreadable(scan, observation, error.kind());
                return Ok(Earlier::Wait(observation.waiting_reason()));
            }
        };
        let Some(document) = pending
            .into_iter()
            .find(|document| document.fingerprint == fingerprint)
        else {
            return Ok(Earlier::New);
        };
        let stored = self.store.documents_folder().join(&document.id);
        if self.files().read_back(&stored).ok() != Some(fingerprint) {
            // The source may be the only good copy left.
            self.keep_source(scan, &document.id, SourceKept::Unverified, observation)?;
            return Ok(Earlier::Kept);
        }
        self.delete_source(scan, &document.id, path, observation)?;
        Ok(match observation.document {
            Some(_) => Earlier::Kept,
            None => Earlier::Gone,
        })
    }

    /// Takes the files in order, as long as there is space for each of them.
    fn take_ready(
        &self,
        scan: &Scan,
        ready: Vec<(PathBuf, Identity)>,
        watched: &mut Watched,
        status: &mut InputStatus,
    ) -> Result<(), Error> {
        // This input is not among them while it is scanned.
        let elsewhere = self.inputs.values().map(|other| other.blocked).max();
        let mut ready = ready.into_iter();
        loop {
            let next = ready.as_slice().first();
            let next = next.map_or(0, |(_, identity)| identity.version.size);
            let needed = next.max(elsewhere.unwrap_or(0));
            let free = match self.files().free_space(&self.monitor.data_folder) {
                Ok(free) => free,
                Err(error) => {
                    tracing::error!(kind = %error.kind(), "the free space cannot be read");
                    status.failed = true;
                    status.count(Reason::Waiting, ready.count() as u64);
                    return Ok(());
                }
            };
            let paused = free < scan.floor.saturating_add(needed);
            self.monitor.lock().low_space = paused;
            let pause = Pause::LowSpace {
                free_mb: free / MIB,
            };
            if paused {
                watched.blocked = next;
                status.count(Reason::LowSpace, ready.count() as u64);
                return self.record_pause(&self.low_space, pause, true);
            }
            self.record_pause(&self.low_space, pause, false)?;

            let next = if self.stopping.load(Ordering::Relaxed) {
                None
            } else {
                ready.next()
            };
            let Some((path, _)) = next else {
                status.count(Reason::Waiting, ready.count() as u64);
                return Ok(());
            };
            let Some(observation) = watched.files.get_mut(&path) else {
                continue;
            };
            match self.take(scan, &path, observation)? {
                Attempt::Taken if observation.document.is_none() => {
                    watched.files.remove(&path);
                }
                Attempt::Taken => {}
                Attempt::Refused => status.count(observation.waiting_reason(), 1),
                Attempt::RevisionChanged => {
                    // Every other copy of this scan would be refused as well.
                    status.count(Reason::Waiting, 1 + ready.count() as u64);
                    return Ok(());
                }
            }
        }
    }

    /// Takes one file.
    fn take(
        &self,
        scan: &Scan,
        path: &Path,
        observation: &mut Observation,
    ) -> Result<Attempt, Error> {
        let Some(copied) = self.copy_in(scan, path, observation)? else {
            return Ok(Attempt::Refused);
        };
        let document = NewDocument {
            id: &copied.id,
            revision: scan.revision,
            input_id: &scan.input.id,
            queue_id: &scan.input.queue,
            original_name: path.file_name().map_or("", |name| text(Path::new(name))),
            source_path: text(path),
            source: observation.identity.version,
            fingerprint: &copied.fingerprint,
        };
        // Kept until the commit is certain: another attempt uses the same copy,
        // instead of leaving one more file behind each time.
        observation.placed = Some(copied.clone());
        if self.store.take_document(&document)? == Taking::RevisionChanged {
            return Ok(Attempt::RevisionChanged);
        }
        observation.placed = None;
        tracing::info!(
            document_id = copied.id,
            input_id = scan.input.id,
            "document taken"
        );
        self.delete_source(scan, &copied.id, path, observation)?;
        Ok(Attempt::Taken)
    }

    /// Puts a verified copy of a source in place. On `None`, the source has to wait
    /// for a new quiet period.
    fn copy_in(
        &self,
        scan: &Scan,
        path: &Path,
        observation: &mut Observation,
    ) -> Result<Option<Copied>, Error> {
        if let Some(placed) = observation.placed.take() {
            let stored = self.store.documents_folder().join(&placed.id);
            if self.files().read_back(&stored).ok().as_ref() == Some(&placed.fingerprint) {
                return Ok(match self.check_source(path, observation.identity) {
                    Ok(()) => Some(placed),
                    Err(refusal) => {
                        self.refuse(scan, refusal, observation);
                        None
                    }
                });
            }
        }
        let id = self.store.new_document_id()?;
        let copy = self.monitor.data_folder.join(COPIES_FOLDER).join(&id);
        let copied = self.verified_copy(path, observation.identity, &copy);
        let placed = copied.and_then(|fingerprint| {
            let target = self.store.documents_folder().join(&id);
            self.files()
                .place(&copy, &target)
                .map_err(|error| Refusal::Store(error.kind()))?;
            Ok(fingerprint)
        });
        let refusal = match placed {
            Ok(fingerprint) => return Ok(Some(Copied { id, fingerprint })),
            Err(refusal) => refusal,
        };
        // In the folder of the unfinished copies only; the next start empties it.
        let _ = fs::remove_file(&copy);
        self.refuse(scan, refusal, observation);
        Ok(None)
    }

    /// Starts a new quiet period for a source that was not taken.
    fn refuse(&self, scan: &Scan, refusal: Refusal, observation: &mut Observation) {
        let input_id = &scan.input.id;
        let now = (self.clock)();
        match refusal {
            Refusal::Changed => {
                tracing::info!(
                    input_id,
                    "a file changed while it was taken, and has to wait"
                );
                observation.restart(now, None);
            }
            Refusal::Source(kind) => self.unreadable(scan, observation, kind),
            Refusal::Store(kind) => {
                tracing::error!(input_id, %kind, "a file could not be copied to the data folder");
                observation.restart(now, Some(Problem::Internal));
            }
            Refusal::Mismatch => {
                tracing::error!(input_id, "a copy read back from the data folder differs");
                observation.restart(now, Some(Problem::Internal));
            }
        }
    }

    /// Puts a file that cannot be read back to the start of its quiet period.
    fn unreadable(&self, scan: &Scan, observation: &mut Observation, kind: io::ErrorKind) {
        let now = (self.clock)();
        // It was removed or renamed since it was listed.
        if kind == io::ErrorKind::NotFound {
            return observation.restart(now, None);
        }
        if observation.problem != Some(Problem::Unreadable) {
            tracing::warn!(input_id = scan.input.id, %kind, "a file cannot be read");
        }
        observation.restart(now, Some(Problem::Unreadable));
    }

    /// Copies a source, reads the copy back, then looks at the source again.
    fn verified_copy(
        &self,
        source: &Path,
        identity: Identity,
        copy: &Path,
    ) -> Result<String, Refusal> {
        let fingerprint = self
            .files()
            .copy(source, identity, copy)
            .map_err(|error| match error {
                CopyError::Source(error) => Refusal::from_source(error.kind()),
                CopyError::Store(error) => Refusal::Store(error.kind()),
            })?
            .ok_or(Refusal::Changed)?;
        let read_back = self
            .files()
            .read_back(copy)
            .map_err(|error| Refusal::Store(error.kind()))?;
        if read_back != fingerprint {
            return Err(Refusal::Mismatch);
        }
        self.check_source(source, identity)?;
        Ok(fingerprint)
    }

    /// Whether a source still is the file that was copied.
    fn check_source(&self, source: &Path, identity: Identity) -> Result<(), Refusal> {
        match self.files().is_unchanged(source, identity) {
            Ok(true) => Ok(()),
            Ok(false) => Err(Refusal::Changed),
            Err(error) => Err(Refusal::from_source(error.kind())),
        }
    }

    /// Deletes the source of a committed document, if it is still the file that was
    /// copied. Returns whether it is gone; a changed one is a new file for the next scan.
    fn delete_source(
        &self,
        scan: &Scan,
        document_id: &str,
        path: &Path,
        observation: &mut Observation,
    ) -> Result<bool, Error> {
        let deleted = match self.files().is_unchanged(path, observation.identity) {
            Ok(false) => return Ok(false),
            Ok(true) => self.files().delete_source(path),
            Err(error) => Err(error),
        };
        match deleted {
            Err(error) if error.kind() != io::ErrorKind::NotFound => {
                self.keep_source(scan, document_id, error.kind().into(), observation)?;
                Ok(false)
            }
            // Deleted, now or by somebody else.
            _ => {
                self.store.record_source_deleted(document_id)?;
                observation.document = None;
                Ok(true)
            }
        }
    }

    /// Remembers the document, so that the next scans neither hash the source nor
    /// take it again.
    fn keep_source(
        &self,
        scan: &Scan,
        document_id: &str,
        reason: SourceKept,
        observation: &mut Observation,
    ) -> Result<(), Error> {
        if observation.document.is_none() {
            let (input_id, reason) = (&scan.input.id, reason.as_str());
            // First: if it fails, the next scan finds the document and comes back here.
            self.store
                .record_source_kept(document_id, input_id, reason)?;
            tracing::warn!(document_id, input_id, reason, "source not deleted");
        }
        observation.document = Some((document_id.to_owned(), reason));
        Ok(())
    }

    /// Writes the start or the end of a pause to the journal, if it is news.
    fn record_pause(
        &self,
        written: &Cell<Option<bool>>,
        pause: Pause,
        paused: bool,
    ) -> Result<(), Error> {
        if written.get() != Some(paused) {
            if paused {
                self.store.record_pause(pause)?;
            } else {
                self.store.record_resumption(pause)?;
            }
            written.set(Some(paused));
        }
        Ok(())
    }

    fn files(&self) -> &dyn Files {
        &*self.monitor.files
    }

    fn status_of(&self, input_id: &str) -> Option<InputStatus> {
        self.monitor.lock().inputs.get(input_id).cloned()
    }
}

/// What a file is to the documents already taken.
enum Earlier {
    New,
    /// Its document exists, and so does the file: the observation holds why.
    Kept,
    /// Deleted, or replaced by another file that the next scan will find.
    Gone,
    Wait(Reason),
}

/// What became of a file that was ready.
enum Attempt {
    /// It is a document; the observation tells whether the source is still there.
    Taken,
    /// It stays where it is, without document.
    Refused,
    /// The same, because the configuration is no longer the one of the scan.
    RevisionChanged,
}

/// Why a copy was not put in place.
enum Refusal {
    Changed,
    Source(io::ErrorKind),
    Store(io::ErrorKind),
    Mismatch,
}

impl Refusal {
    fn from_source(kind: io::ErrorKind) -> Self {
        match kind {
            io::ErrorKind::NotFound => Self::Changed,
            kind => Self::Source(kind),
        }
    }
}

/// The running intake task.
pub struct Task {
    stopping: Arc<AtomicBool>,
    stop: Sender<()>,
    ended: Receiver<()>,
}

impl Task {
    /// Asks the task to stop, and gives it this long to finish the file at hand. The
    /// end of the process may cut it short at any point without loss.
    pub fn stop(self, grace: Duration) {
        self.stopping.store(true, Ordering::Relaxed);
        drop(self.stop);
        let _ = self.ended.recv_timeout(grace);
    }
}

fn ignored_names(patterns: &[String]) -> GlobSet {
    let mut set = GlobSetBuilder::new();
    // The validation refused every pattern that would fail here.
    for glob in patterns
        .iter()
        .filter_map(|pattern| Glob::new(pattern).ok())
    {
        set.add(glob);
    }
    set.build().unwrap_or_default()
}

/// A path as the database holds it: the input is valid UTF-8, and so is the name,
/// or the file would have been left out.
fn text(path: &Path) -> &str {
    path.to_str().unwrap_or_default()
}

#[cfg(test)]
pub mod tests;
