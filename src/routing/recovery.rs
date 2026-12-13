//! What the start does with the routings that a stop cut short: their documents go back
//! to their queues, and nothing is resumed.

use std::collections::HashMap;
use std::time::Instant;

use super::fs::Place;
use super::place;
use super::tools::Tools;
use crate::config::Config;
use crate::store::{Error, Recovered, Settled, Step, StepState};

/// The deadline of each destination, whatever the number of steps there: a share that
/// hangs delays the start, and never prevents it.
struct Deadlines<'t> {
    tools: &'t Tools,
    by_folder: HashMap<String, Instant>,
}

impl Deadlines<'_> {
    fn of(&mut self, step: &Step) -> Instant {
        let short = self.tools.timing.short;
        *self
            .by_folder
            .entry(step.folder.clone())
            .or_insert_with(|| Instant::now() + short)
    }
}

pub fn run(tools: &Tools) -> Result<(), Error> {
    let store = &tools.store;
    let active = store.active()?;
    let config = active
        .as_ref()
        .and_then(|active| active.config.as_ref().ok());
    let mut deadlines = Deadlines {
        tools,
        by_folder: HashMap::new(),
    };
    for (routing_id, document_id, steps) in store.running_routings()? {
        let mut recovered = Recovered {
            routing_id,
            settled: Vec::new(),
            parts_removed: 0,
            document_id,
        };
        let fingerprint = store.fingerprint(&recovered.document_id)?;
        for step in steps {
            let is_open = matches!(
                step.state,
                StepState::Publishing | StepState::Uncertain | StepState::Removing
            );
            if !is_open {
                continue;
            }
            let settled = match at(config, &step) {
                Some(place) => {
                    let until = deadlines.of(&step);
                    tools.settle(&step, place, &fingerprint, until, &|| {})
                }
                None => Settled::Unknown,
            };
            recovered.settled.push((step, settled));
        }
        // Counted before it is written, so that the event tells it: what is left after
        // a stop in between goes with the others below.
        for step in store.steps_of(&recovered.routing_id)? {
            if matches!(
                step.state,
                StepState::Planned | StepState::Staged | StepState::Failed
            ) && let Some(place) = at(config, &step)
            {
                let until = deadlines.of(&step);
                recovered.parts_removed += tools.discard(&step, place, until, &|| {})?;
            }
        }
        let unpublished = |(_, settled): &&(Step, Settled)| *settled == Settled::NotPublished;
        recovered.parts_removed += recovered.settled.iter().filter(unpublished).count() as u64;
        store.recover_at_start(&recovered)?;
        tracing::warn!(
            routing_id = recovered.routing_id,
            document_id = recovered.document_id,
            "a routing was cut short by a stop"
        );
    }

    let mut left = 0;
    for step in store.leftover_parts()? {
        if let Some(place) = at(config, &step) {
            let until = deadlines.of(&step);
            tools.discard(&step, place, until, &|| {})?;
        }
        left += u64::from(step.staging.is_some());
    }
    if left > 0 {
        tracing::info!(steps = left, "cleaned up after routings that did not end");
    }
    Ok(())
}

/// Without a usable configuration nothing tells whether a share is mounted.
fn at(config: Option<&Config>, step: &Step) -> Option<Place> {
    place(config?, &step.destination_id, &step.folder)
}
