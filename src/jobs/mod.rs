//! The work that Pointsman does by itself at a time of its own: the nightly snapshot, then
//! the purges.

mod clock;
mod purge;
mod snapshot;

use std::io;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Instant;

use jiff::tz::TimeZone;
use jiff::{SignedDuration, Timestamp};

use crate::intake::{Monitor, floor};
use crate::routing::Desk;
use crate::store::{Error, PurgeEnd, Purged, Rule, SnapshotFailure, SnapshotOutcome, Store};
use crate::task::Work;
use clock::{Look, Right, Trust};
use snapshot::{Folders, Problem};

/// A last good snapshot older than this is missed at a start, and by `/health`.
pub const LONGEST_AGE: SignedDuration = SignedDuration::from_hours(36);

/// For how long the database keeps the time that was last found right.
const CLOCK_INTERVAL: SignedDuration = SignedDuration::from_hours(1);

/// Tells the time, and for how long the process runs; a test gives its own.
type Clock = Box<dyn Fn() -> Look + Send>;

/// The steps of a snapshot, then those of the purges, in their order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    CreateFolder,
    CopyDatabase,
    /// Before each document.
    LinkDocument,
    Check,
    Sync,
    RemovePrevious,
    MoveFormer,
    MoveNew,
    SyncNames,
    /// Before each original that is due.
    ExpireOriginal,
    ListOriginals,
    /// Before each file of an expired document.
    DeleteOriginal,
    SyncOriginals,
    PurgeFingerprints,
    /// Before each document that leaves the history.
    ForgetDocument,
    PurgeEvents,
}

/// Runs before each step; a test makes it fail.
type Hook = Box<dyn Fn(Step) -> io::Result<()> + Send>;

/// Tells the nights of one job.
#[derive(Default)]
struct Nights {
    /// The last look at the clock while the job was on.
    seen: Option<Timestamp>,
    /// The time of the last night: the clock may go back over it.
    done: Option<Timestamp>,
}

impl Nights {
    /// Whether the time `night` was reached since the last look; `None` at the first one.
    fn is_new(&mut self, night: Option<Timestamp>, now: Timestamp) -> Option<bool> {
        let seen = self.seen.replace(now)?;
        let is_new = night > Some(seen) && night != self.done;
        if is_new {
            self.done = night;
        }
        Some(is_new)
    }
}

pub struct Jobs {
    store: Arc<Store>,
    desk: Desk,
    monitor: Monitor,
    clock: Clock,
    zone: TimeZone,
    hook: Hook,
    stopping: Arc<AtomicBool>,
    trust: Trust,
    /// The time found right that the database has.
    confirmed: Option<Timestamp>,
    snapshots: Nights,
    purges: Nights,
    /// The purges of this night wait for the end of the snapshot.
    must_purge: bool,
    /// The end of a snapshot that the journal lacks.
    unrecorded: Option<(SnapshotOutcome, Timestamp)>,
    /// The same for the purges.
    unrecorded_purges: Option<(Purged, Timestamp)>,
    /// The last tick could not read or write the database.
    failing: bool,
}

impl Jobs {
    /// Puts the snapshot folders in order after a stop in the middle of a snapshot.
    pub fn new(store: Arc<Store>, monitor: Monitor, desk: Desk) -> Result<Self, Error> {
        let start = Instant::now();
        Self::with(
            (store, desk),
            monitor,
            Box::new(move || Look {
                clock: Timestamp::now(),
                running: start.elapsed(),
            }),
            TimeZone::system(),
            Box::new(|_| Ok(())),
        )
    }

    fn with(
        (store, desk): (Arc<Store>, Desk),
        monitor: Monitor,
        clock: Clock,
        zone: TimeZone,
        hook: Hook,
    ) -> Result<Self, Error> {
        tidy(&store);
        let confirmed = store.confirmed_clock()?;
        Ok(Self {
            trust: Trust::new(confirmed, clock().running),
            confirmed,
            snapshots: Nights::default(),
            purges: Nights::default(),
            must_purge: false,
            unrecorded_purges: None,
            store,
            desk,
            monitor,
            clock,
            zone,
            hook,
            stopping: Arc::default(),
            unrecorded: None,
            failing: false,
        })
    }

    fn try_tick(&mut self) -> Result<(), Error> {
        self.record()?;
        let look = (self.clock)();
        let right = self.trust.see(look);
        let done = self.run(look.clock, right);
        // Also while the purges are off: the end of a routing is told by it.
        self.confirm_clock(right)?;
        done
    }

    fn run(&mut self, now: Timestamp, right: Option<Right>) -> Result<(), Error> {
        let Some(revision) = self.store.active()? else {
            self.snapshots.seen = None;
            self.purges.seen = None;
            return Ok(());
        };
        let (store, snapshot) = revision.settings();
        let night = snapshot.last_night(now, &self.zone);
        if revision.retention().is_some() {
            if self.purges.is_new(night, now) == Some(true) {
                self.must_purge = true;
            }
        } else {
            self.purges.seen = None;
            self.must_purge = false;
        }
        let is_due = if snapshot.enabled {
            match self.snapshots.is_new(night, now) {
                // At a start, and when snapshots are turned on.
                None => self.is_missing(now)?,
                Some(is_new) => is_new,
            }
        } else {
            self.snapshots.seen = None;
            false
        };
        if is_due {
            self.take_snapshot(floor(&store), now);
            self.record()?;
        }
        if self.must_purge && !self.stopping.load(Ordering::Relaxed) {
            self.must_purge = false;
            self.purge(right, now)?;
            self.record()?;
        }
        Ok(())
    }

    /// Has the database keep a time that is not later than the real one. It goes back only by
    /// a clock that is right now: it was ahead before.
    fn confirm_clock(&mut self, right: Option<Right>) -> Result<(), Error> {
        let Some(Right { at, is_checked }) = right else {
            return Ok(());
        };
        let is_kept = |kept: Timestamp| {
            at.duration_since(kept) < CLOCK_INTERVAL && !(is_checked && at < kept)
        };
        if !self.confirmed.is_some_and(is_kept) {
            self.store.confirm_clock(at)?;
            self.confirmed = Some(at);
        }
        Ok(())
    }

    fn purge(&mut self, right: Option<Right>, now: Timestamp) -> Result<(), Error> {
        // The snapshot may have taken long.
        let Some(revision) = self.store.active()? else {
            return Ok(());
        };
        let Some(retention) = revision.retention() else {
            return Ok(());
        };
        let Some(right) = right else {
            tracing::info!("nothing purged: the clock is not confirmed for a whole day yet");
            return Ok(());
        };
        // What to report if the next call panics.
        let broken = Purged {
            removed: Vec::new(),
            end: PurgeEnd::Failed,
        };
        self.unrecorded_purges = Some((broken, now));
        let rule = Rule {
            revision: revision.number,
            retention,
            now: right.at,
            is_checked: right.is_checked,
        };
        let purged = purge::run(&self.store, &self.desk, &rule, &self.hook, &self.stopping);
        self.unrecorded_purges = Some((purged, (self.clock)().clock));
        Ok(())
    }

    /// Whether there is no good snapshot, or only an old one.
    fn is_missing(&self, now: Timestamp) -> Result<bool, Error> {
        // After a restore the journal knows earlier snapshots, but their folder is not there.
        let last = match Folders::new(self.store.data_folder()).has_snapshot() {
            Ok(true) => self.store.snapshot_history()?.last_ok,
            _ => None,
        };
        Ok(last.is_none_or(|last| now.duration_since(last) > LONGEST_AGE))
    }

    fn take_snapshot(&mut self, floor: u64, now: Timestamp) {
        // What to report if the next call panics.
        self.unrecorded = Some((SnapshotOutcome::Failed(SnapshotFailure::Other), now));
        let written = snapshot::write(
            &self.store,
            &self.monitor,
            floor,
            now,
            &self.hook,
            &self.stopping,
        );
        let end = (self.clock)().clock;
        let outcome = match written {
            Ok(documents) => {
                let seconds = end.duration_since(now).as_secs().max(0).unsigned_abs();
                tracing::info!(documents, seconds, "snapshot written");
                SnapshotOutcome::Written { documents, seconds }
            }
            Err(Problem::Stopped) => {
                self.unrecorded = None;
                return;
            }
            Err(problem) => {
                let failure = problem.failure();
                tracing::error!(reason = failure.as_str(), %problem, "the snapshot failed");
                SnapshotOutcome::Failed(failure)
            }
        };
        self.unrecorded = Some((outcome, end));
    }

    /// Writes the end of the last snapshot and of the last purges to the journal, unless it
    /// is there.
    fn record(&mut self) -> Result<(), Error> {
        if let Some((outcome, at)) = self.unrecorded {
            self.store.record_snapshot(outcome, at)?;
            self.unrecorded = None;
        }
        if let Some((purged, at)) = &self.unrecorded_purges {
            self.store.record_purges(purged, *at)?;
            self.unrecorded_purges = None;
        }
        Ok(())
    }
}

impl Work for Jobs {
    const NAME: &'static str = "jobs";

    fn tick(&mut self) {
        let result = self.try_tick();
        match &result {
            // Once, not at each tick.
            Err(error) if !self.failing => tracing::error!(%error, "the jobs failed"),
            Ok(()) if self.failing => tracing::info!("the jobs work again"),
            _ => {}
        }
        self.failing = result.is_err();
    }

    /// The next tick reports the snapshot as failed.
    fn reset(&mut self) {
        tidy(&self.store);
    }

    fn stopping(&self) -> &Arc<AtomicBool> {
        &self.stopping
    }
}

/// Puts the snapshot folders in order; a failure is left to the next snapshot, which
/// tries again and reports it.
fn tidy(store: &Store) {
    if let Err(error) = Folders::new(store.data_folder()).tidy() {
        tracing::error!(kind = %error.kind(), "an unfinished snapshot cannot be removed");
    }
}

#[cfg(test)]
mod tests;
