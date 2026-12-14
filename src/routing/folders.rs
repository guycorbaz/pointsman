//! Reads the folders that a person may choose at a destination, for the pages.
//!
//! One reading at a time runs for each destination, apart from all other operations. While
//! one hangs, no page starts another: it says at once that the destination does not answer.

use std::collections::BTreeMap;
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::time::Instant;

use super::copies::Obstacle;
use super::fs;
use super::tools::Tools;
use super::{Desk, Shared};
use crate::config::Destination;

/// The readings of each destination, by its id.
#[derive(Default)]
pub struct Readings(Mutex<BTreeMap<String, Arc<Reading>>>);

/// The turns of the pages that ask for the folders of one destination.
struct Reading {
    tools: Tools,
    is_busy: Mutex<bool>,
    is_free: Condvar,
}

impl Readings {
    /// How many readings passed their deadline and still hang.
    pub fn abandoned(&self) -> usize {
        let readings = self.all();
        readings
            .values()
            .map(|reading| reading.tools.abandoned())
            .sum()
    }

    fn of(&self, destination_id: &str, shared: &Shared) -> Arc<Reading> {
        let mut readings = self.all();
        let reading = readings.entry(destination_id.to_owned());
        let new = || {
            Arc::new(Reading {
                tools: shared.tools.apart(),
                is_busy: Mutex::new(false),
                is_free: Condvar::new(),
            })
        };
        reading.or_insert_with(new).clone()
    }

    fn all(&self) -> MutexGuard<'_, BTreeMap<String, Arc<Reading>>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl Reading {
    /// Waits for the turn of this page. `None` when it does not come in time.
    fn turn(&self, until: Instant) -> Option<Turn<'_>> {
        let longest = until.saturating_duration_since(Instant::now());
        let busy = self.is_busy.lock().unwrap_or_else(PoisonError::into_inner);
        let waited = self.is_free.wait_timeout_while(busy, longest, |busy| *busy);
        let (mut busy, _) = waited.unwrap_or_else(PoisonError::into_inner);
        if *busy {
            return None;
        }
        *busy = true;
        Some(Turn(self))
    }
}

/// Lets the next page read, however this reading ended.
struct Turn<'r>(&'r Reading);

impl Drop for Turn<'_> {
    fn drop(&mut self) {
        let busy = self.0.is_busy.lock();
        *busy.unwrap_or_else(PoisonError::into_inner) = false;
        self.0.is_free.notify_one();
    }
}

impl Desk {
    /// The folders that a person may choose at a destination, as they are now, in no order.
    /// Blocks, but not longer than a page may wait for them.
    pub fn folders(&self, destination: &Destination) -> Result<Vec<String>, Obstacle> {
        let reading = self.shared.readings.of(&destination.id, &self.shared);
        let until = Instant::now() + self.shared.tools.timing.list;
        let turn = reading.turn(until).ok_or(Obstacle::NoAnswer)?;
        if reading.tools.abandoned() > 0 {
            return Err(Obstacle::NoAnswer);
        }
        let of = destination.clone();
        let found = reading
            .tools
            .run(until, &|| {}, move |files, _| fs::folders(files, &of));
        drop(turn);
        found.ok_or(Obstacle::NoAnswer)?.map_err(Obstacle::NotReady)
    }
}
