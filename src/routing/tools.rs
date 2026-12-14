//! The operations at a destination that the executor, the recovery and the pages share,
//! each under a deadline.

use std::collections::HashSet;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError, Weak};
use std::thread::{self, JoinHandle};
use std::time::Instant;

use super::fs::{self, DestFs, Look, Other, Place, Same};
use super::place_of_copy;
use super::{Right, Timing};
use crate::auth::Actor;
use crate::store::{
    CopyState, Delivered, Error, FileAt, Settled, Step, StepState, Store, Twin, withdrawn,
};

/// What became of a copy that was to be removed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Removal {
    Removed,
    /// It is there, unchanged, and nobody allowed its removal.
    NotAllowed,
    /// The same file was there before Pointsman.
    NotOurs,
    /// The same file is another copy that counts.
    Shared,
    /// Whether the same file is another copy that counts could not be checked.
    Unchecked,
    Gone,
    Changed,
    /// It may still be there.
    Failed,
}

pub struct Tools {
    pub store: Arc<Store>,
    files: Arc<dyn DestFs>,
    pub timing: Timing,
    /// The steps whose copy a thread is taking away. One that does not answer may still
    /// do it, so nothing can be told of these copies.
    withdrawing: Arc<Mutex<HashSet<String>>>,
    /// The threads that were abandoned and may not have ended.
    abandoned: Mutex<Vec<JoinHandle<()>>>,
    /// The folders of each comparison that hangs, while its thread has the other end.
    comparing: Mutex<Vec<(Weak<()>, Vec<PathBuf>)>>,
}

/// What the other copies with the same content mean for the removal of a file.
pub enum Share {
    /// None of those that count is this file.
    Alone {
        /// The copies that were looked at, for the check when the removal begins.
        known: Vec<Twin>,
        /// The ids of the copies that go with the file.
        went: Vec<String>,
    },
    /// The file is also a copy that counts.
    Shared { went: Vec<String> },
    /// A folder does not tell.
    Unchecked {
        went: Vec<String>,
        /// Whether each folder that does not tell is simply not there.
        is_absent: bool,
    },
}

impl Tools {
    pub fn new(store: Arc<Store>, files: Arc<dyn DestFs>, timing: Timing) -> Self {
        Self {
            store,
            files,
            timing,
            withdrawing: Arc::default(),
            abandoned: Mutex::default(),
            comparing: Mutex::default(),
        }
    }

    /// The same operations, which count those that hang on their own.
    pub fn apart(&self) -> Self {
        Self::new(self.store.clone(), self.files.clone(), self.timing)
    }

    /// How many operations passed their deadline and still hang.
    pub fn abandoned(&self) -> usize {
        self.still_hanging().len()
    }

    fn still_hanging(&self) -> MutexGuard<'_, Vec<JoinHandle<()>>> {
        let abandoned = self.abandoned.lock();
        let mut abandoned = abandoned.unwrap_or_else(PoisonError::into_inner);
        abandoned.retain(|thread| !thread.is_finished());
        abandoned
    }

    /// Runs an operation on a thread of its own and waits until this time. Past it the
    /// thread is abandoned, since nothing can interrupt it: the operation finds its flag
    /// set when it goes on. `beat` is called now and then.
    pub fn run<T: Send + 'static>(
        &self,
        until: Instant,
        beat: &dyn Fn(),
        work: impl FnOnce(&dyn DestFs, &AtomicBool) -> T + Send + 'static,
    ) -> Option<T> {
        let abandoned = Arc::new(AtomicBool::new(false));
        let (answer, answered) = mpsc::channel();
        let (files, flag) = (self.files.clone(), abandoned.clone());
        let started = thread::Builder::new()
            .name("destination".to_owned())
            .spawn(move || {
                let _ = answer.send(work(files.as_ref(), &flag));
            });
        let thread = match started {
            Ok(thread) => thread,
            Err(error) => {
                tracing::error!(kind = %error.kind(), "no thread for a file operation");
                return None;
            }
        };
        loop {
            beat();
            let left = until.saturating_duration_since(Instant::now());
            match answered.recv_timeout(left.min(self.timing.beat)) {
                Ok(result) => return Some(result),
                Err(RecvTimeoutError::Timeout) if Instant::now() < until => {}
                Err(_) => break,
            }
        }
        abandoned.store(true, Ordering::SeqCst);
        // It may have ended just now.
        let last = answered.try_recv().ok();
        if last.is_none() {
            self.still_hanging().push(thread);
            tracing::warn!("a file operation at a destination did not answer in time");
        }
        last
    }

    /// Finds out what became of a step of an ended routing, and records it. Nothing is
    /// recorded while the destination does not tell, or has no trace of the step.
    pub fn settle_open(
        &self,
        step: &Step,
        place: Place,
        fingerprint: &str,
        until: Instant,
        beat: &dyn Fn(),
        actor: &Actor,
    ) -> Result<Settled, Error> {
        let (settled, went) = self.settle(step, place.clone(), fingerprint, until, beat)?;
        if settled.is_settled() {
            self.store.settle_step(step, settled, &went, actor)?;
        }
        if matches!(settled, Settled::NotPublished | Settled::Removed) {
            let until = Instant::now() + self.timing.short;
            self.discard(step, place, until, beat)?;
        }
        Ok(settled)
    }

    /// Tells what became of a publish or a removal that did not answer or was cut short, with
    /// the ids of the copies that went with the one that was removed.
    pub fn settle(
        &self,
        step: &Step,
        place: Place,
        fingerprint: &str,
        until: Instant,
        beat: &dyn Fn(),
    ) -> Result<(Settled, Vec<String>), Error> {
        let nothing = |settled| Ok((settled, Vec::new()));
        if self.is_withdrawing(&step.id) {
            return nothing(Settled::Unknown);
        }
        let (at, looked, fingerprint) = (place.clone(), step.clone(), fingerprint.to_owned());
        let settled = self.run(until, beat, move |files, _| {
            let (place, step) = (at, looked);
            if step.state != StepState::Removing {
                return fs::settle_publish(files, &place, &step, &fingerprint);
            }
            match step.final_path() {
                Some(target) => {
                    let aside = withdrawn(step.staging_folder(), &step.id);
                    fs::settle_removal(files, &place, &target, &aside, &fingerprint)
                }
                None => Settled::Unknown,
            }
        });
        match settled.unwrap_or(Settled::Unknown) {
            // Nobody began to count on the file since the removal was on record.
            Settled::Removed => Ok(match self.share(&step.into(), &place, until, beat)? {
                Share::Unchecked {
                    is_absent: false, ..
                } => (Settled::Unknown, Vec::new()),
                // A folder that is gone for good must not keep the document waiting.
                Share::Unchecked { went, .. }
                | Share::Shared { went }
                | Share::Alone { went, .. } => (Settled::Removed, went),
            }),
            // A later copy of the document is at this place: the file tells of that one.
            Settled::Published(_)
                if step.chosen.is_some()
                    && step.state != StepState::Removing
                    && self.store.has_copy_at(step)? =>
            {
                nothing(Settled::Lost)
            }
            settled => nothing(settled),
        }
    }

    /// Looks at a delivered copy, and records when it is gone or changed.
    pub fn look_at(
        &self,
        copy: &Delivered,
        fingerprint: &str,
        place: Place,
        until: Instant,
        beat: &dyn Fn(),
        actor: &Actor,
    ) -> Result<Look, Error> {
        let (path, fingerprint) = (copy.path(), fingerprint.to_owned());
        let look = self
            .run(until, beat, move |files, _| {
                fs::look(files, &place, &path, &fingerprint)
            })
            .unwrap_or(Look::Unknown);
        match look {
            Look::Absent => self.store.set_copy_state(copy, CopyState::Gone, actor)?,
            Look::Other => self.store.set_copy_state(copy, CopyState::Changed, actor)?,
            Look::Same | Look::Unknown => {}
        }
        Ok(look)
    }

    /// Whether the file is also another copy that counts, of its document or of another one.
    pub fn share(
        &self,
        file: &FileAt,
        place: &Place,
        until: Instant,
        beat: &dyn Fn(),
    ) -> Result<Share, Error> {
        let known = self.store.removal_twins(file)?;
        let found = self.compare(file, place, &known, until, beat)?;
        let mut went = Vec::new();
        let (mut is_shared, mut is_absent, mut is_silent) = (false, false, false);
        for (twin, same) in known.iter().zip(found) {
            match same {
                Same::Yes if twin.is_counted_on => is_shared = true,
                Same::Yes => went.push(twin.copy.id.clone()),
                Same::No => {}
                Same::Absent => is_absent = true,
                Same::Unknown => is_silent = true,
            }
        }
        Ok(if is_shared {
            Share::Shared { went }
        } else if is_absent || is_silent {
            let is_absent = !is_silent;
            Share::Unchecked { went, is_absent }
        } else {
            Share::Alone { known, went }
        })
    }

    /// Tells for each of these copies whether it is this file. The disk is asked only where the
    /// paths differ, within one short deadline. While an earlier comparison still hangs, a
    /// folder of it is not asked again.
    pub fn compare(
        &self,
        file: &FileAt,
        place: &Place,
        twins: &[Twin],
        until: Instant,
        beat: &dyn Fn(),
    ) -> Result<Vec<Same>, Error> {
        let is_path = |copy: &Delivered| copy.folder == file.folder && copy.final_name == file.name;
        let others: Vec<_> = twins.iter().filter(|twin| !is_path(&twin.copy)).collect();
        let mut found = if others.is_empty() {
            Vec::new()
        } else {
            let active = self.store.active()?;
            let config = active
                .as_ref()
                .and_then(|active| active.config.as_ref().ok());
            let others = others.into_iter().map(|Twin { copy, .. }| Other {
                folder: PathBuf::from(&copy.folder),
                name: copy.final_name.clone(),
                place: config.and_then(|config| place_of_copy(config, copy)),
            });
            self.compare_folders(&file.name, place, others.collect(), until, beat)
        }
        .into_iter();
        let same = |twin: &Twin| {
            if is_path(&twin.copy) {
                Same::Yes
            } else {
                found.next().unwrap_or(Same::Unknown)
            }
        };
        Ok(twins.iter().map(same).collect())
    }

    fn compare_folders(
        &self,
        name: &str,
        place: &Place,
        others: Vec<Other>,
        until: Instant,
        beat: &dyn Fn(),
    ) -> Vec<Same> {
        let comparing = || {
            let comparing = self.comparing.lock();
            comparing.unwrap_or_else(PoisonError::into_inner)
        };
        let folders: Vec<_> = others.iter().map(|other| other.folder.clone()).collect();
        let mut hanging = comparing();
        hanging.retain(|(thread, _)| thread.strong_count() > 0);
        if hanging
            .iter()
            .any(|(_, hang)| hang.iter().any(|folder| folders.contains(folder)))
        {
            return Vec::new();
        }
        drop(hanging);
        let token = Arc::new(());
        let (place, name, held) = (place.clone(), name.to_owned(), token.clone());
        let until = until.min(Instant::now() + self.timing.short);
        let found = self.run(until, beat, move |files, _| {
            let _held = held;
            fs::compare(files, &place, &name, &others)
        });
        found.unwrap_or_else(|| {
            comparing().push((Arc::downgrade(&token), folders));
            Vec::new()
        })
    }

    /// Deletes the file of a copy, only when Pointsman made it, it is unchanged, and
    /// `right` allows it. What is found otherwise is recorded.
    pub fn remove_copy(
        &self,
        copy: &Delivered,
        fingerprint: &str,
        place: Option<Place>,
        until: Instant,
        beat: &dyn Fn(),
        (actor, right): (&Actor, Right),
    ) -> Result<Removal, Error> {
        match copy.state {
            CopyState::Present | CopyState::Left => {}
            CopyState::Removed => return Ok(Removal::Removed),
            CopyState::Gone => return Ok(Removal::Gone),
            CopyState::Changed => return Ok(Removal::Changed),
        }
        let Some(place) = place else {
            return Ok(Removal::Failed);
        };
        // An earlier removal that did not answer, or was cut short, goes first.
        if let Some(step) = self.store.step(&copy.step_id)?
            && step.state == StepState::Removing
        {
            let settled =
                self.settle_open(&step, place.clone(), fingerprint, until, beat, actor)?;
            match settled {
                Settled::Kept => {}
                Settled::Removed => return Ok(Removal::Removed),
                Settled::Published(CopyState::Gone) => return Ok(Removal::Gone),
                Settled::Published(_) => return Ok(Removal::Changed),
                _ => return Ok(Removal::Failed),
            }
        }
        match self.look_at(copy, fingerprint, place.clone(), until, beat, actor)? {
            Look::Absent => return Ok(Removal::Gone),
            Look::Other => return Ok(Removal::Changed),
            Look::Same if copy.already_present => return Ok(Removal::NotOurs),
            _ if right == Right::None => return Ok(Removal::NotAllowed),
            Look::Unknown => return Ok(Removal::Failed),
            Look::Same => {}
        }

        let staging = place.staging_folder();
        let went = loop {
            match self.share(&copy.into(), &place, until, beat)? {
                Share::Shared { .. } => return Ok(Removal::Shared),
                Share::Unchecked { .. } => return Ok(Removal::Unchecked),
                Share::Alone { known, went } => {
                    let staging = staging.to_string_lossy();
                    if self.store.begin_removal(copy, &staging, &known)? {
                        break went;
                    }
                }
            }
        };
        let guard = Withdrawing::new(&self.withdrawing, &copy.step_id);
        let (target, aside) = (copy.path(), withdrawn(staging, &copy.step_id));
        let (at, expected) = (place.clone(), fingerprint.to_owned());
        let settled = self.run(until, beat, move |files, abandoned| {
            let _guard = guard;
            if abandoned.load(Ordering::SeqCst) {
                return Settled::Unknown;
            }
            fs::withdraw(files, &at, &target, &aside, &expected)
        });
        Ok(match settled {
            Some(Settled::Removed) => {
                let confirmed = right == Right::Confirmed;
                self.store.remove_copy(copy, actor, confirmed, &went)?;
                if let Some(step) = self.store.step(&copy.step_id)? {
                    let until = Instant::now() + self.timing.short;
                    self.discard(&step, place, until, beat)?;
                }
                Removal::Removed
            }
            Some(Settled::Published(CopyState::Gone)) => {
                self.store.set_copy_state(copy, CopyState::Gone, actor)?;
                Removal::Gone
            }
            Some(Settled::Published(_)) => {
                self.store.set_copy_state(copy, CopyState::Changed, actor)?;
                Removal::Changed
            }
            Some(Settled::Kept) => {
                self.store.cancel_removal(copy)?;
                Removal::Failed
            }
            // The next routing of the document, or the next demand, finds out.
            Some(_) | None => Removal::Failed,
        })
    }

    /// Deletes the temporary files of a step, and returns how many there were.
    pub fn discard(
        &self,
        step: &Step,
        place: Place,
        until: Instant,
        beat: &dyn Fn(),
    ) -> Result<u64, Error> {
        let cleaned = step.clone();
        let discarded = self.run(until, beat, move |files, _| {
            fs::discard(files, &place, &cleaned)
        });
        let Some(discarded) = discarded else {
            return Ok(0);
        };
        if discarded.all_gone {
            self.store.forget_part(&step.id)?;
        }
        Ok(discarded.removed)
    }

    fn is_withdrawing(&self, step_id: &str) -> bool {
        let withdrawing = self.withdrawing.lock();
        withdrawing
            .unwrap_or_else(PoisonError::into_inner)
            .contains(step_id)
    }
}

/// Marks a step until its thread ends, however it ends.
struct Withdrawing {
    steps: Arc<Mutex<HashSet<String>>>,
    id: String,
}

impl Withdrawing {
    fn new(steps: &Arc<Mutex<HashSet<String>>>, id: &str) -> Self {
        let mut marked = steps.lock().unwrap_or_else(PoisonError::into_inner);
        marked.insert(id.to_owned());
        Self {
            steps: steps.clone(),
            id: id.to_owned(),
        }
    }
}

impl Drop for Withdrawing {
    fn drop(&mut self) {
        let mut marked = self.steps.lock().unwrap_or_else(PoisonError::into_inner);
        marked.remove(&self.id);
    }
}
