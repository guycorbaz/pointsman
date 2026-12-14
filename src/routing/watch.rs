//! Looks for what lasts too long: a routing past its alarm time, and the copies that
//! nobody took within the delay of their destination. It only looks: nothing at a
//! destination is ever deleted, moved or written because of a delay.

use std::cell::RefCell;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Instant;

use super::fs::{self, Look, Place};
use super::{Shared, Tools, find};
use crate::config::{Config, Destination};
use crate::store::{CopyState, Error, LateCopy};
use crate::task::Work;

pub struct Watch {
    shared: Arc<Shared>,
    stopping: Arc<AtomicBool>,
    /// When the last look at the copies ended.
    looked: Option<Instant>,
    /// The running routing whose incident is open.
    overdue: RefCell<Option<String>>,
    /// The last look could not read or write the database.
    failing: bool,
}

impl Work for Watch {
    const NAME: &'static str = "watch";

    fn tick(&mut self) {
        let mut result = self.report_overdue();
        let longest = self.shared.tools.timing.look;
        if self.looked.is_none_or(|looked| looked.elapsed() >= longest) {
            result = result.and(self.look_at_copies());
            self.looked = Some(Instant::now());
        }
        // Once, not at every look while it lasts.
        if let Err(error) = &result
            && !self.failing
        {
            tracing::error!(%error, "the look for late copies and routings failed");
        }
        self.failing = result.is_err();
    }

    fn reset(&mut self) {}

    fn stopping(&self) -> &Arc<AtomicBool> {
        &self.stopping
    }
}

impl Watch {
    pub(super) fn new(shared: Arc<Shared>) -> Self {
        Self {
            shared,
            stopping: Arc::default(),
            looked: None,
            overdue: RefCell::default(),
            failing: false,
        }
    }

    #[cfg(test)]
    pub(super) fn is_failing(&self) -> bool {
        self.failing
    }

    /// Opens the incident of a routing that runs past its alarm time.
    fn report_overdue(&self) -> Result<(), Error> {
        let state = self.shared.state();
        let running = state.running.zip(state.current.clone());
        drop(state);
        let Some((running, routing_id)) = running else {
            return Ok(());
        };
        let is_reported = self.overdue.borrow().as_ref() == Some(&routing_id);
        if is_reported || running.since.elapsed() <= running.alarm {
            return Ok(());
        }
        if self.shared.tools.store.report_overdue(&routing_id)? {
            tracing::warn!(routing_id, "a routing takes longer than it may");
            self.overdue.replace(Some(routing_id));
        }
        Ok(())
    }

    /// Looks at the late copies of every destination that has a delay, the oldest first.
    /// With an invalid configuration nothing is known of them.
    fn look_at_copies(&self) -> Result<(), Error> {
        let store = &self.shared.tools.store;
        let Some(revision) = store.active()? else {
            return Ok(());
        };
        let Ok(config) = &revision.config else {
            return Ok(());
        };
        for late in store.late_copies(config)? {
            if self.stopping.load(Ordering::Relaxed) {
                return Ok(());
            }
            let Some(found) = self.look_at(&late, config) else {
                continue;
            };
            if found == CopyState::Present && late.is_open {
                continue;
            }
            self.record(&late, found, revision.number)?;
        }
        Ok(())
    }

    /// What the destination tells of a late copy. `None` when it does not tell, or when an
    /// earlier look there still hangs.
    fn look_at(&self, late: &LateCopy, config: &Config) -> Option<CopyState> {
        let copy = &late.copy;
        let destination = find(config, &copy.destination_id)?;
        let tools = self.tools_of(destination);
        if tools.abandoned() > 0 {
            return None;
        }
        let place = Place::new(&copy.folder, destination);
        let beat = || {
            // The next tick tries again, and tells of a failure.
            let _ = self.report_overdue();
        };
        let until = Instant::now() + tools.timing.short;
        let (at, path, size) = (place.clone(), copy.path(), late.size);
        let mut look = tools.run(until, &beat, move |files, _| {
            fs::glance(files, &at, &path, size)
        })?;
        // Read once, before the incident opens: too much for every look.
        if look == Look::Same && !late.is_open {
            let until = Instant::now() + tools.timing.copy(destination);
            let (path, fingerprint) = (copy.path(), late.fingerprint.clone());
            look = tools.run(until, &beat, move |files, _| {
                fs::look(files, &place, &path, &fingerprint)
            })?;
        }
        match look {
            Look::Same => Some(CopyState::Present),
            Look::Other => Some(CopyState::Changed),
            Look::Absent => Some(CopyState::Gone),
            Look::Unknown => None,
        }
    }

    fn tools_of(&self, destination: &Destination) -> Arc<Tools> {
        let mut watched = self.shared.watched();
        let tools = watched.entry(destination.id.clone());
        tools
            .or_insert_with(|| Arc::new(self.shared.tools.apart()))
            .clone()
    }

    /// Records what was found, unless a person works on the document. The lock keeps every
    /// demand about it out until the end of the change.
    fn record(&self, late: &LateCopy, found: CopyState, revision: i64) -> Result<(), Error> {
        let state = self.shared.state();
        let document_id = &late.document_id;
        if state.tickets.contains_key(document_id) || state.reserved.contains(document_id) {
            return Ok(());
        }
        let store = &self.shared.tools.store;
        let is_recorded = store.record_late_copy(late, found, revision)?;
        drop(state);
        if is_recorded {
            let (copy_id, state) = (&late.copy.id, found.as_str());
            tracing::info!(document_id, copy_id, state, "looked at a late copy");
        }
        Ok(())
    }
}
