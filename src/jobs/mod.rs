//! The work that Pointsman does by itself at a time of its own: the nightly snapshot.

mod snapshot;

use std::io;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;

use jiff::civil::Time;
use jiff::tz::TimeZone;
use jiff::{SignedDuration, Timestamp};

use crate::intake::{Monitor, floor};
use crate::store::{Error, SnapshotFailure, SnapshotOutcome, Store};
use crate::task::Work;
use snapshot::{Folders, Problem, Step};

/// A last good snapshot older than this is missed at a start, and by `/health`.
pub const LONGEST_AGE: SignedDuration = SignedDuration::from_hours(36);

/// Tells the time; a test gives its own.
type Clock = Box<dyn Fn() -> Timestamp + Send>;

/// Runs before each step of a snapshot; a test makes it fail.
type Hook = Box<dyn Fn(Step) -> io::Result<()> + Send>;

pub struct Jobs {
    store: Arc<Store>,
    monitor: Monitor,
    clock: Clock,
    zone: TimeZone,
    hook: Hook,
    stopping: Arc<AtomicBool>,
    /// The last look at the clock while snapshots were on.
    seen: Option<Timestamp>,
    /// The scheduled time of the last nightly snapshot: the clock may go back over it.
    done: Option<Timestamp>,
    /// The end of a snapshot that the journal lacks.
    unrecorded: Option<(SnapshotOutcome, Timestamp)>,
    /// The last tick could not read or write the database.
    failing: bool,
}

impl Jobs {
    /// Puts the snapshot folders in order after a stop in the middle of a snapshot.
    pub fn new(store: Arc<Store>, monitor: Monitor) -> Self {
        Self::with(
            store,
            monitor,
            Box::new(Timestamp::now),
            TimeZone::system(),
            Box::new(|_| Ok(())),
        )
    }

    fn with(store: Arc<Store>, monitor: Monitor, clock: Clock, zone: TimeZone, hook: Hook) -> Self {
        tidy(&store);
        Self {
            store,
            monitor,
            clock,
            zone,
            hook,
            stopping: Arc::default(),
            seen: None,
            done: None,
            unrecorded: None,
            failing: false,
        }
    }

    fn try_tick(&mut self) -> Result<(), Error> {
        self.record()?;
        let now = (self.clock)();
        let Some(revision) = self.store.active()? else {
            self.seen = None;
            return Ok(());
        };
        let (store, snapshot) = revision.settings();
        if !snapshot.enabled {
            self.seen = None;
            return Ok(());
        }
        let due = match self.seen {
            // At a start, and when snapshots are turned on.
            None => self.is_missing(now)?,
            Some(seen) => {
                let night = latest(&snapshot.at, now, &self.zone);
                let due = night > Some(seen) && night != self.done;
                if due {
                    self.done = night;
                }
                due
            }
        };
        self.seen = Some(now);
        if due {
            self.take_snapshot(floor(&store), now);
            self.record()?;
        }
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
        let end = (self.clock)();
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

    /// Writes the end of the last snapshot to the journal, unless it is there.
    fn record(&mut self) -> Result<(), Error> {
        if let Some((outcome, at)) = self.unrecorded {
            self.store.record_snapshot(outcome, at)?;
            self.unrecorded = None;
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

/// The last moment, up to now, when the clocks showed the time `at`. A time that they
/// skip counts as much later as they skip; of a time that they repeat, the first counts.
fn latest(at: &str, now: Timestamp, zone: &TimeZone) -> Option<Timestamp> {
    // The validation refused every text that would fail here.
    let at = Time::strptime("%H:%M", at).ok()?;
    let today = zone.to_datetime(now).date();
    [Some(today), today.yesterday().ok()]
        .into_iter()
        .flatten()
        .filter_map(|day| zone.to_timestamp(day.to_datetime(at)).ok())
        .find(|time| *time <= now)
}

#[cfg(test)]
mod tests;
