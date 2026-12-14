//! The operations at a destination that the executor, the recovery and the pages share,
//! each under a deadline.

use std::collections::HashSet;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread::{self, JoinHandle};
use std::time::Instant;

use super::fs::{self, DestFs, Look, Place};
use super::{Right, Timing};
use crate::auth::Actor;
use crate::store::{CopyState, Delivered, Error, Settled, Step, StepState, Store, withdrawn};

/// What became of a copy that was to be removed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Removal {
    Removed,
    /// It is there, unchanged, and nobody allowed its removal.
    NotAllowed,
    /// The same file was there before Pointsman.
    NotOurs,
    /// Another document that was sent counts on the same file.
    Shared,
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
}

impl Tools {
    pub fn new(store: Arc<Store>, files: Arc<dyn DestFs>, timing: Timing) -> Self {
        Self {
            store,
            files,
            timing,
            withdrawing: Arc::default(),
            abandoned: Mutex::default(),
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
    /// recorded while the destination does not tell.
    pub fn settle_open(
        &self,
        step: &Step,
        place: Place,
        fingerprint: &str,
        until: Instant,
        beat: &dyn Fn(),
        actor: &Actor,
    ) -> Result<Settled, Error> {
        let settled = self.settle(step, place.clone(), fingerprint, until, beat);
        if settled != Settled::Unknown {
            self.store.settle_step(step, settled, actor)?;
        }
        if matches!(settled, Settled::NotPublished | Settled::Removed) {
            let until = Instant::now() + self.timing.short;
            self.discard(step, place, until, beat)?;
        }
        Ok(settled)
    }

    /// Tells what became of a publish or a removal that did not answer or was cut short.
    pub fn settle(
        &self,
        step: &Step,
        place: Place,
        fingerprint: &str,
        until: Instant,
        beat: &dyn Fn(),
    ) -> Settled {
        if self.is_withdrawing(&step.id) {
            return Settled::Unknown;
        }
        let (step, fingerprint) = (step.clone(), fingerprint.to_owned());
        self.run(until, beat, move |files, _| {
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
        })
        .unwrap_or(Settled::Unknown)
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
            match self.settle_open(&step, place.clone(), fingerprint, until, beat, actor)? {
                Settled::Kept => {}
                Settled::Removed => return Ok(Removal::Removed),
                Settled::Published(CopyState::Gone) => return Ok(Removal::Gone),
                Settled::Published(_) => return Ok(Removal::Changed),
                Settled::NotPublished | Settled::Unknown => return Ok(Removal::Failed),
            }
        }
        match self.look_at(copy, fingerprint, place.clone(), until, beat, actor)? {
            Look::Absent => return Ok(Removal::Gone),
            Look::Other => return Ok(Removal::Changed),
            Look::Same if copy.already_present => return Ok(Removal::NotOurs),
            _ if right == Right::None => return Ok(Removal::NotAllowed),
            Look::Unknown => return Ok(Removal::Failed),
            Look::Same if self.store.is_shared(copy)? => return Ok(Removal::Shared),
            Look::Same => {}
        }

        let staging = place.staging_folder();
        self.store.begin_removal(copy, &staging.to_string_lossy())?;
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
                self.store.remove_copy(copy, actor, confirmed)?;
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
            Some(Settled::NotPublished | Settled::Unknown) | None => Removal::Failed,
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
