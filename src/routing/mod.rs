//! Sends a document to every destination of the entry that a person chose.
//!
//! One routing runs at a time, in two phases: every copy is written and verified under
//! a temporary name, then each one gets its final name, by a rename that never replaces
//! a file. What goes wrong in the first phase leaves nothing behind. Each result is
//! stored before the next operation starts, and no operation at a destination runs
//! without a deadline. No message logged here holds a name or a path.

mod copies;
mod discard;
mod folders;
mod fs;
mod moves;
mod recovery;
mod tools;
mod undo;
mod watch;

use std::collections::{BTreeMap, HashMap, HashSet, VecDeque};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

use jiff::Timestamp;
use tokio::sync::watch as signal;

use crate::auth::{Actor, PersonActor};
use crate::config::{Config, Destination, Entry, OnNameTaken};
use crate::store::{
    Beginning, Begun, Choice, CopyState, Decisions, Delivered, End, Error, Failed, Failure, FileAt,
    FolderChoice, Kept, NotStarted, Place as DocumentPlace, Refusal, Revision, Settled, Spot, Step,
    StepState, Store, Twin,
};
use crate::task::{Bell, Work};
pub use copies::{Found, Obstacle, Survey, TakeBackRefusal};
pub use discard::{DiscardAnswer, ReturnAnswer};
use fs::{DestFs, Look, Place, Published, Rights, Same, System};
pub use moves::MoveAnswer;
pub use tools::Removal;
use tools::Tools;
pub use undo::{SettlingAnswer, UndoAnswer};
pub use watch::Watch;

/// How many names are tried for a copy: the document's own, then ` (2)` to ` (99)`.
const NAMES: u32 = 99;

/// How many answers are kept for the pages that still ask for them.
const ENDED: usize = 64;

/// Between two looks at a removal that holds a name.
const AGAIN: Duration = Duration::from_millis(50);

/// How long things may take. The tests give shorter times.
#[derive(Clone, Copy, Debug)]
pub struct Timing {
    /// For a page that waits for the end of a routing.
    answer: Duration,
    /// One second of a `copy_timeout`.
    second: Duration,
    /// For what a person waits for in front of a page.
    page: Duration,
    /// For each destination at the start, and for each cleaning after a failure.
    short: Duration,
    /// Between two signs of life while an operation runs.
    beat: Duration,
    /// Without a sign of life for this long, the executor is stalled.
    silence: Duration,
    /// What a routing may take beyond the deadlines of its copies.
    margin: Duration,
    /// Between two looks at the copies that somebody should have taken.
    look: Duration,
    /// For a page that shows the folders of a destination.
    list: Duration,
}

impl Default for Timing {
    fn default() -> Self {
        Self {
            answer: Duration::from_secs(30),
            second: Duration::from_secs(1),
            page: Duration::from_secs(25),
            short: Duration::from_secs(10),
            beat: Duration::from_secs(10),
            silence: Duration::from_secs(60),
            margin: Duration::from_secs(60),
            look: Duration::from_secs(60),
            list: Duration::from_secs(5),
        }
    }
}

impl Timing {
    fn copy(&self, destination: &Destination) -> Duration {
        self.second * u32::try_from(destination.copy_timeout).unwrap_or(0)
    }
}

/// How a choice ended.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Outcome {
    /// The routing ran, and the store tells how it ended.
    Ended,
    NotStarted(NotStarted),
    /// Pointsman could not read or write its database.
    Broken,
}

/// A choice that waits its turn or runs.
#[derive(Clone, Debug)]
pub struct Ticket {
    pub routing_id: String,
    pub document_id: String,
    pub entry_id: String,
    pub entry_label: String,
    /// The folder that the person chose, when the entry asks for one.
    pub folder: Option<FolderChoice>,
    outcome: signal::Receiver<Option<Outcome>>,
}

impl Ticket {
    /// The outcome, once there is one.
    pub fn outcome(&self) -> Option<Outcome> {
        self.outcome.borrow().clone()
    }

    /// Waits for the outcome, at most this long.
    async fn wait(&mut self, longest: Duration) -> Option<Outcome> {
        let ended = self.outcome.wait_for(Option::is_some);
        match tokio::time::timeout(longest, ended).await {
            Ok(Ok(outcome)) => outcome.clone(),
            // The executor ended without an answer.
            Ok(Err(_)) => Some(Outcome::Broken),
            Err(_) => None,
        }
    }
}

struct Job {
    ticket: Ticket,
    decisions: Decisions,
    person: PersonActor,
    chosen_at: Timestamp,
    answer: signal::Sender<Option<Outcome>>,
}

#[derive(Default)]
struct State {
    waiting: VecDeque<Job>,
    /// The waiting and the running choice of each document.
    tickets: HashMap<String, Ticket>,
    /// The last choices that ended without a trace in the store.
    ended: VecDeque<Ticket>,
    /// The id of the routing that has its turn.
    current: Option<String>,
    running: Option<Running>,
    /// The documents that a demand of a person works on: the removal of a copy, an undo, a
    /// discard or its return, a move to another queue, or the answer to an incident.
    reserved: HashSet<String>,
    /// A routing that stopped halfway cannot be ended, and nothing is routed meanwhile.
    is_blocked: bool,
    is_over: bool,
}

#[derive(Clone, Copy)]
struct Running {
    since: Instant,
    /// Longer than every deadline of the routing allows.
    alarm: Duration,
}

struct Shared {
    tools: Tools,
    /// For the looks at late copies, by destination. They are apart, so that one that hangs
    /// is known by its destination.
    watched: Mutex<BTreeMap<String, Arc<Tools>>>,
    /// The readings of folders for the pages, by destination.
    readings: folders::Readings,
    state: Mutex<State>,
    heartbeat: Mutex<Instant>,
    bell: Sender<()>,
}

impl Shared {
    fn state(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn beat(&self) {
        *self
            .heartbeat
            .lock()
            .unwrap_or_else(PoisonError::into_inner) = Instant::now();
    }

    fn watched(&self) -> MutexGuard<'_, BTreeMap<String, Arc<Tools>>> {
        self.watched.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// What the executor does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Activity {
    Idle,
    Running,
    /// A routing takes longer than it may, gives no sign of life, or cannot be ended.
    Stalled,
    /// The executor is gone: nothing will be routed.
    Over,
}

#[derive(Clone, Debug)]
pub struct Health {
    pub activity: Activity,
    /// The running routing, and since when it runs.
    pub running: Option<(String, Duration)>,
    /// How many file operations passed their deadline and still hang.
    pub abandoned: usize,
}

/// What becomes of the choice of an entry.
#[derive(Debug)]
pub enum Submission {
    /// The choice, or the earlier one for the same document that it joins.
    Taken(Ticket),
    /// The page of the choice does not know this later routing of the document.
    Overtaken(String),
    /// Another demand of a person about the document runs.
    Reserved,
}

/// What a person's demand to remove a copy came to.
#[derive(Debug)]
pub enum RemovalAnswer {
    /// Removed, or left in place: the state of the copy tells.
    Done,
    /// Left in place: the same file is another copy that somebody counts on.
    Shared,
    /// Left in place: whether it is could not be checked.
    Unchecked,
    /// The document is being routed, or another demand about it runs.
    Busy,
    NotFound,
}

/// Takes the choices of the pages and tells what becomes of them.
#[derive(Clone)]
pub struct Desk {
    shared: Arc<Shared>,
}

impl Desk {
    /// Hands a choice to the executor. While a document waits or is routed, every
    /// other choice for it gets the ticket of the first. `known` is the last routing that
    /// the page of the choice knew, or nothing: a second tap that comes after the end of
    /// the first one must not start another routing.
    pub fn submit(
        &self,
        document_id: &str,
        entry: &Entry,
        decisions: Decisions,
        person: PersonActor,
        known: Option<&str>,
    ) -> Result<Submission, Error> {
        let mut state = self.shared.state();
        if let Some(ticket) = state.tickets.get(document_id) {
            return Ok(Submission::Taken(ticket.clone()));
        }
        if state.reserved.contains(document_id) {
            return Ok(Submission::Reserved);
        }
        let store = &self.shared.tools.store;
        if let Some(known) = known
            && let Some(last) = store.last_routing(document_id)?
            && last.id != known
        {
            return Ok(Submission::Overtaken(last.id));
        }
        let routing_id = store.reserve_routing(document_id, entry)?;
        let (answer, outcome) = signal::channel(None);
        let ticket = Ticket {
            routing_id,
            document_id: document_id.to_owned(),
            entry_id: entry.id.clone(),
            entry_label: entry.label.clone(),
            folder: decisions.folder.clone(),
            outcome,
        };
        state.tickets.insert(document_id.to_owned(), ticket.clone());
        state.waiting.push_back(Job {
            ticket: ticket.clone(),
            decisions,
            person,
            chosen_at: Timestamp::now(),
            answer,
        });
        drop(state);
        // Without a listener the task looks by itself, or is over.
        let _ = self.shared.bell.send(());
        Ok(Submission::Taken(ticket))
    }

    /// Waits for the outcome of a choice as long as a page may. `None`: it still runs.
    pub async fn wait(&self, ticket: &mut Ticket) -> Option<Outcome> {
        ticket.wait(self.shared.tools.timing.answer).await
    }

    /// The choice that waits or runs for a document.
    pub fn ticket(&self, document_id: &str) -> Option<Ticket> {
        self.shared.state().tickets.get(document_id).cloned()
    }

    /// The choice with this id, while it waits or runs, or when it ended without a
    /// trace in the store a short while ago.
    pub fn ticket_of(&self, routing_id: &str) -> Option<Ticket> {
        let state = self.shared.state();
        let mut tickets = state.tickets.values().chain(&state.ended);
        tickets
            .find(|ticket| ticket.routing_id == routing_id)
            .cloned()
    }

    /// Whether a choice waits until another routing ends.
    pub fn is_waiting(&self, ticket: &Ticket) -> bool {
        let state = self.shared.state();
        ticket.outcome().is_none() && state.current.as_ref() != Some(&ticket.routing_id)
    }

    pub fn health(&self) -> Health {
        let state = self.shared.state();
        let running = state.running.zip(state.current.clone());
        let (is_blocked, is_over) = (state.is_blocked, state.is_over);
        drop(state);
        let heartbeat = *self
            .shared
            .heartbeat
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        let activity = match &running {
            _ if is_over => Activity::Over,
            _ if is_blocked => Activity::Stalled,
            None => Activity::Idle,
            Some((running, _))
                if running.since.elapsed() > running.alarm
                    || heartbeat.elapsed() > self.shared.tools.timing.silence =>
            {
                Activity::Stalled
            }
            Some(_) => Activity::Running,
        };
        let watched = self.shared.watched();
        let watched: usize = watched.values().map(|tools| tools.abandoned()).sum();
        Health {
            activity,
            running: running.map(|(running, id)| (id, running.since.elapsed())),
            abandoned: self.shared.tools.abandoned() + watched + self.shared.readings.abandoned(),
        }
    }

    /// Removes a copy of a waiting document for a person who confirmed it. Blocks, but
    /// not longer than a page may take.
    pub fn remove_copy(
        &self,
        document_id: &str,
        copy_id: &str,
        person: &PersonActor,
    ) -> Result<RemovalAnswer, Error> {
        let Some(_reserved) = self.reserve(document_id) else {
            return Ok(RemovalAnswer::Busy);
        };

        let tools = &self.shared.tools;
        match tools.store.find_document(document_id)? {
            Some(DocumentPlace::InQueue(document)) if !document.routing => {}
            _ => return Ok(RemovalAnswer::NotFound),
        }
        let copies = tools.store.copies(document_id)?;
        let Some(copy) = copies.into_iter().find(|copy| copy.id == copy_id) else {
            return Ok(RemovalAnswer::NotFound);
        };
        let active = tools.store.active()?;
        let config = active
            .as_ref()
            .and_then(|active| active.config.as_ref().ok());
        let removal = tools.remove_copy(
            &copy,
            &tools.store.fingerprint(document_id)?,
            config.and_then(|config| place_of_copy(config, &copy)),
            Instant::now() + tools.timing.page,
            &|| {},
            (person.actor(), Right::Confirmed),
        )?;
        Ok(match removal {
            Removal::Shared => RemovalAnswer::Shared,
            Removal::Unchecked => RemovalAnswer::Unchecked,
            _ => RemovalAnswer::Done,
        })
    }

    /// Keeps a document for one demand, or for its purge. `None` while it waits to be routed,
    /// is routed, or is kept for another demand.
    pub fn reserve<'a>(&'a self, document_id: &'a str) -> Option<Reserved<'a>> {
        let mut state = self.shared.state();
        if state.tickets.contains_key(document_id) || state.reserved.contains(document_id) {
            return None;
        }
        state.reserved.insert(document_id.to_owned());
        Some(Reserved {
            shared: &self.shared,
            document_id,
        })
    }
}

/// Lets a document be routed again, whatever ended the demand about it.
pub struct Reserved<'a> {
    shared: &'a Shared,
    document_id: &'a str,
}

impl Drop for Reserved<'_> {
    fn drop(&mut self) {
        self.shared.state().reserved.remove(self.document_id);
    }
}

/// The task that runs the routings, one after the other.
pub struct Executor {
    shared: Arc<Shared>,
    stopping: Arc<AtomicBool>,
    /// The last routing left its document halfway: the store refused a change, or
    /// something panicked.
    unfinished: bool,
}

/// A failure on the way, before what it leaves is cleaned up.
struct Trouble {
    step: Option<Step>,
    spot: Spot,
    name: Option<String>,
    code: Failure,
    publishing: bool,
    /// Whether the step was published cannot be told.
    uncertain: bool,
}

impl Trouble {
    /// Before any step of the route.
    fn before(spot: Spot, code: Failure) -> Self {
        Self {
            step: None,
            spot,
            name: None,
            code,
            publishing: false,
            uncertain: false,
        }
    }

    fn staging(step: &Step, code: Failure) -> Self {
        Self {
            step: Some(step.clone()),
            ..Self::before(step.spot(), code)
        }
    }

    fn publishing(step: &Step, code: Failure) -> Self {
        Self {
            name: step.final_name.clone(),
            publishing: true,
            ..Self::staging(step, code)
        }
    }

    fn uncertain(step: &Step, code: Failure) -> Self {
        Self {
            uncertain: true,
            ..Self::publishing(step, code)
        }
    }
}

/// What stops a routing between two operations.
enum Halt {
    /// Some destinations are not ready, and nothing was copied.
    Refused(Vec<(Spot, Refusal)>),
    Trouble(Box<Trouble>),
    /// The process stops.
    Stop,
    Store(Error),
}

impl From<Error> for Halt {
    fn from(error: Error) -> Self {
        Self::Store(error)
    }
}

impl From<Trouble> for Halt {
    fn from(trouble: Trouble) -> Self {
        Self::Trouble(Box::new(trouble))
    }
}

impl Executor {
    /// The executor, and the bell that its task listens to.
    pub fn new(store: Arc<Store>) -> (Self, Bell) {
        Self::with(store, Arc::new(System), Timing::default())
    }

    /// For the tests of the pages: they wait this long for an answer.
    #[cfg(test)]
    pub fn answering_within(store: Arc<Store>, answer: Duration) -> (Self, Bell) {
        let timing = Timing {
            answer,
            ..Timing::default()
        };
        Self::with(store, Arc::new(System), timing)
    }

    fn with(store: Arc<Store>, files: Arc<dyn DestFs>, timing: Timing) -> (Self, Bell) {
        let (bell, rung): (Sender<()>, Receiver<()>) = mpsc::channel();
        let shared = Shared {
            tools: Tools::new(store, files, timing),
            watched: Mutex::default(),
            readings: folders::Readings::default(),
            state: Mutex::default(),
            heartbeat: Mutex::new(Instant::now()),
            bell: bell.clone(),
        };
        let executor = Self {
            shared: Arc::new(shared),
            stopping: Arc::default(),
            unfinished: false,
        };
        (executor, (bell, rung))
    }

    pub fn desk(&self) -> Desk {
        Desk {
            shared: self.shared.clone(),
        }
    }

    /// The task that looks for what lasts too long.
    pub fn watch(&self) -> Watch {
        Watch::new(self.shared.clone())
    }

    /// Ends the routings that the last stop cut short, and closes its undos. Must run
    /// before anything else uses the documents.
    pub fn recover(&self) -> Result<(), Error> {
        recovery::routings(&self.shared.tools)?;
        recovery::lost(&self.shared.tools)?;
        recovery::undos(&self.shared.tools)
    }

    fn tools(&self) -> &Tools {
        &self.shared.tools
    }

    fn store(&self) -> &Store {
        &self.shared.tools.store
    }

    /// Runs an operation at a destination, with signs of life while it lasts.
    fn run<T: Send + 'static>(
        &self,
        until: Instant,
        work: impl FnOnce(&dyn DestFs, &AtomicBool) -> T + Send + 'static,
    ) -> Option<T> {
        self.tools().run(until, &|| self.shared.beat(), work)
    }

    fn go_on(&self) -> Result<(), Halt> {
        if self.stopping.load(Ordering::Relaxed) {
            Err(Halt::Stop)
        } else {
            Ok(())
        }
    }

    fn next(&self) -> Option<Job> {
        let mut state = self.shared.state();
        let job = state.waiting.pop_front()?;
        state.current = Some(job.ticket.routing_id.clone());
        Some(job)
    }

    fn finish(&self, job: &Job, outcome: Outcome) {
        self.store().release_routing(&job.ticket.document_id);
        let mut state = self.shared.state();
        state.current = None;
        state.running = None;
        state.tickets.remove(&job.ticket.document_id);
        if outcome != Outcome::Ended {
            state.ended.push_back(job.ticket.clone());
            if state.ended.len() > ENDED {
                state.ended.pop_front();
            }
        }
        drop(state);
        // Last, so that the next choice for this document is a new one.
        job.answer.send_replace(Some(outcome));
    }

    /// Runs one choice to its end, or to the stop of the process.
    fn process(&mut self, job: &Job) {
        let outcome = match self.begin(job) {
            Ok(Ok((begun, revision))) => {
                tracing::info!(
                    routing_id = begun.id,
                    document_id = begun.document_id,
                    "routing"
                );
                match self.route(begun, &revision, &job.person) {
                    Ok(()) => Ok(Outcome::Ended),
                    Err(halt) => Err(halt),
                }
            }
            Ok(Err(reason)) => Ok(Outcome::NotStarted(reason)),
            Err(halt) => Err(halt),
        };
        match outcome {
            Ok(outcome) => self.finish(job, outcome),
            // Nobody waits any more, and the next start ends the routing.
            Err(Halt::Stop) => {}
            Err(Halt::Refused(_) | Halt::Trouble(_)) => unreachable!("`route` ends them"),
            Err(Halt::Store(error)) => {
                tracing::error!(%error, routing_id = job.ticket.routing_id, "a routing stopped");
                self.unfinished = true;
                self.finish(job, Outcome::Broken);
            }
        }
    }

    /// Settles what earlier routings left open, then records the new one.
    fn begin(&self, job: &Job) -> Result<Result<(Begun, Arc<Revision>), NotStarted>, Halt> {
        let Ticket {
            routing_id,
            document_id,
            entry_id,
            ..
        } = &job.ticket;
        let mut apart = HashSet::new();
        loop {
            self.go_on()?;
            let active = self.store().active()?;
            let Some((revision, config)) = active
                .as_ref()
                .and_then(|revision| Some((revision, revision.config.as_ref().ok()?)))
            else {
                return Ok(Err(NotStarted::ConfigInvalid));
            };
            let actor = job.person.actor();
            let refused =
                self.store()
                    .check_choice(document_id, entry_id, &job.decisions, actor, config)?;
            if let Some(reason) = refused {
                return Ok(Err(reason));
            }
            let (unknown, lost) = self.settle(document_id, config, &job.person)?;
            if !unknown.is_empty() {
                return Ok(Err(NotStarted::Uncertain(unknown)));
            }
            let confirmed = &job.decisions.unconfirmed;
            if lost.iter().any(|step| !confirmed.contains(&step.id)) {
                let mut spots: Vec<Spot> = lost.iter().map(Step::spot).collect();
                spots.dedup();
                return Ok(Err(NotStarted::CopyUnconfirmed(spots)));
            }
            let choice = Choice {
                routing_id,
                document_id,
                entry_id,
                decisions: &job.decisions,
                person: &job.person,
                chosen_at: job.chosen_at,
                unconfirmed: &lost,
                apart: &apart,
            };
            match self
                .store()
                .begin_routing(&choice, revision.number, config)?
            {
                Beginning::Begun(begun) => return Ok(Ok((begun, revision.clone()))),
                Beginning::NotStarted(reason) => return Ok(Err(reason)),
                Beginning::RevisionChanged => {}
                Beginning::Going(copy, going) => {
                    let place = Place::of_copy(&copy, known(config, &copy.destination_id));
                    let file = FileAt::from(&copy);
                    if !self.is_apart(&file, &place, &going, config, &mut apart, actor)? {
                        return Ok(Err(NotStarted::CopyGoing(copy.spot())));
                    }
                }
            }
        }
    }

    /// Whether these removals, which may be taking a file away, are over or take other files.
    /// `apart` gets the copies that are other files. One that nobody runs any more is ended.
    fn is_apart(
        &self,
        file: &FileAt,
        place: &Place,
        going: &[Twin],
        config: &Config,
        apart: &mut HashSet<String>,
        actor: &Actor,
    ) -> Result<bool, Error> {
        let (tools, beat) = (self.tools(), || self.shared.beat());
        let until = Instant::now() + tools.timing.short;
        let found = tools.compare(file, place, going, until, &beat)?;
        for (twin, same) in going.iter().zip(found) {
            let Twin {
                copy, document_id, ..
            } = twin;
            if same == Same::No {
                apart.insert(copy.id.clone());
                continue;
            }
            // While the demand that removes it runs, the document is not free.
            let desk = self.desk();
            let Some(_reserved) = desk.reserve(document_id) else {
                return Ok(false);
            };
            let step = tools.store.step(&copy.step_id)?;
            let Some(step) = step.filter(|step| step.state == StepState::Removing) else {
                continue;
            };
            let Some(place) = place_of_step(config, &step) else {
                return Ok(false);
            };
            let fingerprint = tools.store.fingerprint(document_id)?;
            let until = Instant::now() + tools.timing.short;
            let settled = tools.settle_open(&step, place, &fingerprint, until, &beat, actor)?;
            if !settled.is_settled() {
                return Ok(false);
            }
        }
        Ok(true)
    }

    /// Finds out what became of the steps of a document that did not answer. Returns
    /// the places that do not tell, then the steps of which their place has no trace.
    fn settle(
        &self,
        document_id: &str,
        config: &Config,
        person: &PersonActor,
    ) -> Result<(Vec<Spot>, Vec<Step>), Halt> {
        let (mut unknown, mut lost) = (Vec::new(), Vec::new());
        let steps = self.store().unsettled_steps(document_id)?;
        if !steps.is_empty() {
            let short = self.tools().timing.short;
            let longest = steps
                .iter()
                .map(|step| self.deadline(config, &step.destination_id) + short);
            self.runs(longest.sum());
        }
        for step in steps {
            self.go_on()?;
            let settled = match place_of_step(config, &step) {
                Some(place) => {
                    let until = Instant::now() + self.deadline(config, &step.destination_id);
                    let fingerprint = self.store().fingerprint(document_id)?;
                    let beat = || self.shared.beat();
                    let actor = person.actor();
                    self.tools()
                        .settle_open(&step, place, &fingerprint, until, &beat, actor)?
                }
                None => Settled::Unknown,
            };
            match unless_moved(config, &step, settled) {
                Settled::Unknown => unknown.push(step.spot()),
                Settled::Lost => lost.push(step),
                _ => {}
            }
        }
        unknown.dedup();
        Ok((unknown, lost))
    }

    /// Shows that something runs, whose operations have these deadlines together.
    fn runs(&self, longest: Duration) {
        self.shared.beat();
        self.shared.state().running = Some(Running {
            since: Instant::now(),
            alarm: longest * 2 + self.tools().timing.margin,
        });
    }

    fn route(
        &self,
        mut begun: Begun,
        revision: &Revision,
        person: &PersonActor,
    ) -> Result<(), Halt> {
        // Checked when the routing began, and this revision never changes.
        let Ok(config) = &revision.config else {
            return Ok(());
        };
        let copies = begun.steps.iter().map(|step| &step.destination_id);
        let copies = copies.chain(begun.to_remove.iter().map(|copy| &copy.destination_id));
        self.runs(copies.map(|id| self.deadline(config, id)).sum());

        let mut published = Vec::new();
        match self.copy(&mut begun, config, person, &mut published) {
            Ok(()) => {
                let end = End::Done {
                    left: &begun.to_leave,
                };
                self.store().end_routing(&begun, &end, person.actor())?;
                tracing::info!(routing_id = begun.id, "routing done");
                Ok(())
            }
            Err(Halt::Refused(reasons)) => {
                let end = End::Refused(&reasons);
                self.store().end_routing(&begun, &end, person.actor())?;
                for (spot, reason) in &reasons {
                    let (destination_id, code) = (&spot.destination_id, reason.as_str());
                    tracing::warn!(
                        routing_id = begun.id,
                        destination_id,
                        code,
                        "routing refused"
                    );
                }
                Ok(())
            }
            Err(Halt::Trouble(trouble)) => self.fail(&begun, config, person, *trouble, published),
            Err(halt) => Err(halt),
        }
    }

    /// Everything from the check of the destinations to the last final name.
    fn copy(
        &self,
        begun: &mut Begun,
        config: &Config,
        person: &PersonActor,
        published: &mut Vec<Delivered>,
    ) -> Result<(), Halt> {
        self.check(begun, config)?;
        self.look_at_skipped(begun, config, person)?;
        self.remove_left_out(begun, config, person)?;
        let source = self.store().documents_folder().join(&begun.document_id);
        for step in &mut begun.steps {
            if step.state == StepState::Planned {
                self.go_on()?;
                self.stage(step, config, &source, &begun.fingerprint)?;
            }
        }
        let mut order: Vec<&mut Step> = begun.steps.iter_mut().collect();
        order.retain(|step| step.rank.is_some());
        order.sort_by_key(|step| step.rank);
        for step in order {
            self.go_on()?;
            published.extend(self.publish(
                step,
                config,
                &begun.original_name,
                &begun.fingerprint,
                person.actor(),
            )?);
            if let Some(copy) = published.last()
                && copy.step_id == step.id
                && step.state == StepState::Failed
            {
                return Err(Trouble::publishing(step, Failure::IoError).into());
            }
        }
        Ok(())
    }

    /// Checks every destination of the route, also those that have their copy. A folder that
    /// a person chose is looked for in a new reading, and its step has its place from then
    /// on.
    fn check(&self, begun: &mut Begun, config: &Config) -> Result<(), Halt> {
        let mut reasons = Vec::new();
        let mut found = Vec::new();
        for (index, step) in begun.steps.iter().enumerate() {
            self.go_on()?;
            let destination = known(config, &step.destination_id);
            let until = Instant::now() + self.tools().timing.copy(destination);
            let checked = if let Some(chosen) = &step.chosen {
                let (name, destination) = (chosen.name.clone(), destination.clone());
                let folder = self.run(until, move |files, _| {
                    fs::find_chosen(files, &destination, &name)
                });
                folder.map(|folder| folder.map(|folder| found.push((index, folder))))
            } else {
                let place = Place::of_destination(destination);
                self.run(until, move |files, _| {
                    fs::check(files, &place, place.own_staging())
                })
            };
            match checked {
                Some(Ok(())) => {}
                Some(Err(reason)) => reasons.push((step.spot(), reason)),
                None => return Err(Trouble::before(step.spot(), Failure::Timeout).into()),
            }
        }
        if !reasons.is_empty() {
            return Err(Halt::Refused(reasons));
        }
        for (index, folder) in found {
            let step = &mut begun.steps[index];
            if step.state == StepState::Planned {
                let staging = known(config, &step.destination_id).staging.as_ref();
                step.staging = Some(staging.unwrap_or(&folder).clone());
            }
            step.folder = folder;
            self.store().place_step(step)?;
        }
        Ok(())
    }

    /// Records what became of the copies delivered earlier. Whatever it is, they are
    /// not delivered again.
    fn look_at_skipped(
        &self,
        begun: &Begun,
        config: &Config,
        person: &PersonActor,
    ) -> Result<(), Halt> {
        for copy in &begun.skipped {
            if !matches!(copy.state, CopyState::Present | CopyState::Left) {
                continue;
            }
            self.go_on()?;
            let destination = known(config, &copy.destination_id);
            let place = Place::of_copy(copy, destination);
            let until = Instant::now() + self.tools().timing.copy(destination);
            let beat = || self.shared.beat();
            self.tools().look_at(
                copy,
                &begun.fingerprint,
                place,
                until,
                &beat,
                person.actor(),
            )?;
        }
        Ok(())
    }

    /// Removes the copies of another entry that the person chose to remove. The routing
    /// fails when it cannot tell that each one is gone or must stay.
    fn remove_left_out(
        &self,
        begun: &mut Begun,
        config: &Config,
        person: &PersonActor,
    ) -> Result<(), Halt> {
        for copy in &begun.to_remove {
            self.go_on()?;
            let removal = self.tools().remove_copy(
                copy,
                &begun.fingerprint,
                place_of_copy(config, copy),
                Instant::now() + self.deadline(config, &copy.destination_id),
                &|| self.shared.beat(),
                (person.actor(), Right::Confirmed),
            )?;
            match removal {
                Removal::Removed => {}
                Removal::Failed => {
                    return Err(Trouble {
                        name: Some(copy.final_name.clone()),
                        ..Trouble::before(copy.spot(), Failure::IoError)
                    }
                    .into());
                }
                // Somebody has to know of it, whatever became of it.
                _ => begun.to_leave.push(copy.id.clone()),
            }
        }
        Ok(())
    }

    fn stage(
        &self,
        step: &mut Step,
        config: &Config,
        source: &Path,
        fingerprint: &str,
    ) -> Result<(), Halt> {
        let destination = known(config, &step.destination_id);
        let (rights, place) = (Rights::of(destination), Place::of_step(step, destination));
        let (source, part) = (source.to_owned(), step.part());
        let fingerprint = fingerprint.to_owned();
        let staged = self.run(
            Instant::now() + self.tools().timing.copy(destination),
            move |files, abandoned| {
                fs::stage(
                    files,
                    &place,
                    &source,
                    &part,
                    rights,
                    &fingerprint,
                    abandoned,
                )
            },
        );
        match staged {
            Some(Ok(())) => {
                self.store().stage_step(&step.id)?;
                step.state = StepState::Staged;
                Ok(())
            }
            Some(Err(code)) => Err(Trouble::staging(step, code).into()),
            None => Err(Trouble::staging(step, Failure::Timeout).into()),
        }
    }

    /// Gives a copy its final name, and records it. Returns the copy when Pointsman
    /// made it, and nothing when the same file was there.
    fn publish(
        &self,
        step: &mut Step,
        config: &Config,
        original_name: &str,
        fingerprint: &str,
        actor: &Actor,
    ) -> Result<Option<Delivered>, Halt> {
        let destination = known(config, &step.destination_id);
        let place = Place::of_step(step, destination);
        let until = Instant::now() + self.tools().timing.copy(destination);
        let mut number = 1;
        let (mut apart, mut patience) = (HashSet::new(), None);
        loop {
            let name = fs::candidate(original_name, number);
            self.store().begin_publish(&step.id, &name)?;
            step.final_name = Some(name);
            step.state = StepState::Publishing;
            let (part, target) = (step.part(), target(step));
            let (at, path) = (place.clone(), target.clone());
            let outcome = self.run(until, move |files, _| fs::publish(files, &at, &part, &path));
            match outcome {
                Some(Published::Yes { durable }) => return self.published(step, durable).map(Some),
                Some(Published::NameTaken) => {}
                Some(Published::Unsupported) => {
                    return Err(Trouble::publishing(step, Failure::PublishUnsupported).into());
                }
                Some(unclear @ (Published::NotThere | Published::Unclear)) => {
                    let beat = || self.shared.beat();
                    let settled = self
                        .tools()
                        .settle(step, place.clone(), fingerprint, until, &beat)?
                        .0;
                    return match settled {
                        Settled::Published(CopyState::Present) => {
                            self.published(step, true).map(Some)
                        }
                        Settled::NotPublished => {
                            Err(Trouble::publishing(step, Failure::IoError).into())
                        }
                        _ if unclear == Published::NotThere => {
                            Err(Trouble::publishing(step, Failure::IoError).into())
                        }
                        _ => Err(Trouble::uncertain(step, Failure::IoError).into()),
                    };
                }
                None => return Err(Trouble::uncertain(step, Failure::Timeout).into()),
            }

            let (looked, expected) = (place.clone(), fingerprint.to_owned());
            let look = self.run(until, move |files, _| {
                fs::look(files, &looked, &target, &expected)
            });
            match look {
                None => return Err(Trouble::publishing(step, Failure::Timeout).into()),
                Some(Look::Same) => {
                    let going = self.store().find_present(step, &apart)?;
                    if !going.is_empty() {
                        // The name is free once the removal of the file ended.
                        let file = FileAt::from(&*step);
                        if !self.is_apart(&file, &place, &going, config, &mut apart, actor)? {
                            let until = *patience.get_or_insert_with(|| {
                                until.min(Instant::now() + self.tools().timing.short)
                            });
                            if Instant::now() >= until {
                                return Err(Trouble::publishing(step, Failure::Timeout).into());
                            }
                            self.shared.beat();
                            thread::sleep(AGAIN);
                        }
                        self.go_on()?;
                        continue;
                    }
                    step.state = StepState::AlreadyPresent;
                    self.discard(step, place)?;
                    return Ok(None);
                }
                // It went away between the two: the name is free again.
                Some(Look::Absent) if Instant::now() < until => {}
                Some(Look::Absent | Look::Unknown) => {
                    return Err(Trouble::publishing(step, Failure::IoError).into());
                }
                Some(Look::Other) if destination.on_name_taken == OnNameTaken::Refuse => {
                    return Err(Trouble::publishing(step, Failure::NameTaken).into());
                }
                Some(Look::Other) if number == NAMES => {
                    return Err(Trouble::publishing(step, Failure::NameExhausted).into());
                }
                Some(Look::Other) => number += 1,
            }
            self.go_on()?;
        }
    }

    /// Records a copy that has its name. When its folder could not be made durable, the
    /// step counts as failed all the same, although the copy is there.
    fn published(&self, step: &mut Step, durable: bool) -> Result<Delivered, Halt> {
        let copy = self.store().finish_publish(step)?;
        step.state = if durable {
            StepState::Published
        } else {
            StepState::Failed
        };
        Ok(copy)
    }

    /// Deletes the temporary files of a routing that failed, takes back the copies that
    /// the configuration lets it take back, and returns the document to its queue.
    fn fail(
        &self,
        begun: &Begun,
        config: &Config,
        person: &PersonActor,
        trouble: Trouble,
        published: Vec<Delivered>,
    ) -> Result<(), Halt> {
        let failed_step = trouble.step.as_ref().map(|step| &step.id);
        // First: without its temporary file, a step that is still `publishing` looks like
        // one whose copy was taken.
        if let Some(id) = failed_step
            && trouble.publishing
            && !trouble.uncertain
        {
            self.store().fail_publish(id, trouble.code)?;
        }
        for step in &begun.steps {
            let is_open = matches!(
                step.state,
                StepState::Planned | StepState::Staged | StepState::Publishing
            );
            if is_open && !(trouble.uncertain && Some(&step.id) == failed_step) {
                let destination = known(config, &step.destination_id);
                self.discard(step, Place::of_step(step, destination))?;
            }
        }
        let (mut removed, mut kept) = (Vec::new(), Vec::new());
        for copy in published {
            let destination = known(config, &copy.destination_id);
            let right = if destination.allow_delete {
                Right::Allowed
            } else {
                Right::None
            };
            let removal = self.tools().remove_copy(
                &copy,
                &begun.fingerprint,
                Some(Place::of_copy(&copy, destination)),
                Instant::now() + self.tools().timing.copy(destination),
                &|| self.shared.beat(),
                (person.actor(), right),
            )?;
            match removal {
                Removal::Removed => removed.push(copy.destination_id),
                Removal::NotAllowed | Removal::Shared => kept.push((copy, Kept::NotAllowed)),
                Removal::Gone => kept.push((copy, Kept::Missing)),
                Removal::Changed => kept.push((copy, Kept::Changed)),
                Removal::Unchecked => kept.push((copy, Kept::Unchecked)),
                Removal::Failed | Removal::NotOurs => kept.push((copy, Kept::IoError)),
            }
        }
        let uncertain = trouble
            .uncertain
            .then(|| trouble.spot.destination_id.clone())
            .into_iter()
            .collect();
        let failed = Failed {
            step: trouble.step,
            spot: trouble.spot,
            name: trouble.name,
            code: trouble.code,
            publishing: trouble.publishing,
            removed,
            kept,
            uncertain,
        };
        self.store()
            .end_routing(begun, &End::Failed(&failed), person.actor())?;
        tracing::warn!(
            routing_id = begun.id,
            destination_id = failed.spot.destination_id,
            code = failed.code.as_str(),
            uncertain = trouble.uncertain,
            "routing failed"
        );
        Ok(())
    }

    /// Deletes the temporary files of a step. What stays is tried again at the next
    /// start.
    fn discard(&self, step: &Step, place: Place) -> Result<(), Error> {
        let until = Instant::now() + self.tools().timing.short;
        self.tools()
            .discard(step, place, until, &|| self.shared.beat())?;
        Ok(())
    }

    fn deadline(&self, config: &Config, destination_id: &str) -> Duration {
        let timing = self.tools().timing;
        find(config, destination_id).map_or(timing.short, |destination| timing.copy(destination))
    }
}

impl Work for Executor {
    const NAME: &'static str = "routing";

    fn tick(&mut self) {
        if self.unfinished {
            // Not the undos: one may be running for a page.
            let recovered = recovery::routings(&self.shared.tools);
            self.shared.state().is_blocked = recovered.is_err();
            if let Err(error) = recovered {
                tracing::error!(%error, "a routing could not be ended");
                return;
            }
            self.unfinished = false;
        }
        while !self.unfinished
            && !self.stopping.load(Ordering::Relaxed)
            && let Some(job) = self.next()
        {
            self.process(&job);
        }
    }

    /// A panic left the document of the routing halfway.
    fn reset(&mut self) {
        self.unfinished = true;
        let current = {
            let mut state = self.shared.state();
            state.running = None;
            let current = state.current.take();
            let ticket = state
                .tickets
                .values()
                .find(|ticket| Some(&ticket.routing_id) == current.as_ref());
            ticket.map(|ticket| ticket.document_id.clone())
        };
        if let Some(document_id) = current {
            self.shared.state().tickets.remove(&document_id);
            self.store().release_routing(&document_id);
        }
    }

    fn stopping(&self) -> &Arc<AtomicBool> {
        &self.stopping
    }
}

/// The end of its task is the end of every routing.
impl Drop for Executor {
    fn drop(&mut self) {
        self.shared.state().is_over = true;
    }
}

/// What allows Pointsman to delete a copy.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Right {
    None,
    /// The configuration of its destination.
    Allowed,
    /// The person who acts.
    Confirmed,
}

fn find<'c>(config: &'c Config, id: &str) -> Option<&'c Destination> {
    config
        .destinations
        .iter()
        .find(|destination| destination.id == id)
}

/// A destination of a route, in the revision that the route comes from.
fn known<'c>(config: &'c Config, id: &str) -> &'c Destination {
    find(config, id).expect("a checked configuration has every destination of its routes")
}

/// The folder of a copy; `None` when the configuration no longer tells how to recognize it.
fn place_of_copy(config: &Config, copy: &Delivered) -> Option<Place> {
    Some(Place::of_copy(copy, find(config, &copy.destination_id)?))
}

/// The folder of a step, as for a copy.
fn place_of_step(config: &Config, step: &Step) -> Option<Place> {
    Some(Place::of_step(step, find(config, &step.destination_id)?))
}

/// What is known of an open step. Where the configuration has no longer the destination of a
/// chosen folder, or has it elsewhere, what does not tell may never do: a person may go on
/// without the copy.
fn unless_moved(config: &Config, step: &Step, settled: Settled) -> Settled {
    let now = find(config, &step.destination_id).map(|destination| &destination.path);
    let is_moved = step
        .chosen
        .as_ref()
        .is_some_and(|chosen| now != Some(&chosen.base));
    match settled {
        Settled::Unknown if is_moved && step.state == StepState::Uncertain => Settled::Lost,
        settled => settled,
    }
}

fn target(step: &Step) -> PathBuf {
    step.final_path().unwrap_or_default()
}

#[cfg(test)]
mod tests;
