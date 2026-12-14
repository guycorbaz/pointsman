//! Whether the clock can be believed: a purge by a clock that is ahead would delete what
//! nobody can bring back.
//!
//! The clock of the system may be set at any moment, and wrong since the start. The time that
//! the process runs cannot. A clock that went on evenly with it for a whole day is right; until
//! then, the last time found right counts, and what the process ran since.

use std::time::Duration;

use jiff::{SignedDuration, Timestamp};

/// For how long the clock must go on evenly to be right.
const STEADY: Duration = Duration::from_hours(24);

/// How much it may be corrected meanwhile.
const TOLERANCE: SignedDuration = SignedDuration::from_mins(1);

/// A look at the clock, with the time that the process ran.
#[derive(Clone, Copy, Debug)]
pub struct Look {
    pub clock: Timestamp,
    pub running: Duration,
}

impl Look {
    /// What the clock must tell when the process ran for so long.
    fn after(self, running: Duration) -> Timestamp {
        let more = SignedDuration::try_from(running.saturating_sub(self.running));
        let more = more.unwrap_or(SignedDuration::ZERO);
        self.clock.checked_add(more).unwrap_or(self.clock)
    }
}

/// A time that is not later than the real one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Right {
    pub at: Timestamp,
    /// Whether the clock itself is right now. Otherwise this time may be behind it, by what
    /// the process did not run.
    pub is_checked: bool,
}

#[derive(Debug, Default)]
pub struct Trust {
    /// Since this look, the clock goes on evenly.
    steady: Option<Look>,
    /// Not later than the real time.
    right: Option<Look>,
}

impl Trust {
    /// `known` is the time that an earlier process found right.
    pub fn new(known: Option<Timestamp>, running: Duration) -> Self {
        Self {
            steady: None,
            right: known.map(|clock| Look { clock, running }),
        }
    }

    /// Takes a look into account.
    pub fn see(&mut self, look: Look) -> Option<Right> {
        let is_even = |since: &Look| {
            let off = look.clock.duration_since(since.after(look.running));
            off.abs() <= TOLERANCE
        };
        let steady = self.steady.filter(is_even).unwrap_or(look);
        self.steady = Some(steady);
        let is_checked = look.running.saturating_sub(steady.running) >= STEADY;
        if is_checked {
            self.right = Some(look);
        }
        let right = self.right?.after(look.running);
        if right.duration_since(look.clock) > TOLERANCE {
            // Either the clock is behind, or it was ahead when it was found right.
            self.right = None;
            return None;
        }
        Some(Right {
            at: right.min(look.clock),
            is_checked,
        })
    }
}
