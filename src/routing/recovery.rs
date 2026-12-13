//! What the start does with what a stop cut short: the documents of the routings go back
//! to their queues, those of the undos stay routed, and nothing is resumed.

use std::collections::HashMap;
use std::time::Instant;

use super::fs::Place;
use super::place;
use super::tools::Tools;
use crate::auth::Actor;
use crate::config::Config;
use crate::store::{Error, Recovered, Settled, Step, StepState, UndoStop};

/// The deadline of each destination, whatever the number of steps there: a share that
/// hangs delays the start, and never prevents it.
struct Deadlines<'t> {
    tools: &'t Tools,
    by_folder: HashMap<String, Instant>,
}

impl Deadlines<'_> {
    fn of(&mut self, folder: &str) -> Instant {
        let short = self.tools.timing.short;
        *self
            .by_folder
            .entry(folder.to_owned())
            .or_insert_with(|| Instant::now() + short)
    }
}

/// Ends the routings that are recorded as running. Must not run while one does.
pub fn routings(tools: &Tools) -> Result<(), Error> {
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
                    let until = deadlines.of(&step.folder);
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
                let until = deadlines.of(&step.folder);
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
            let until = deadlines.of(&step.folder);
            tools.discard(&step, place, until, &|| {})?;
        }
        left += u64::from(step.staging.is_some());
    }
    if left > 0 {
        tracing::info!(steps = left, "cleaned up after routings that did not end");
    }
    Ok(())
}

/// Closes the undos that are recorded as running, once the removal that each was at is
/// settled. Only for the start: later, one may run for a page.
pub fn undos(tools: &Tools) -> Result<(), Error> {
    let actor = Actor::startup();
    let mut deadlines = Deadlines {
        tools,
        by_folder: HashMap::new(),
    };
    for undo in tools.store.running_undos()? {
        let mut until = |folder: &str| deadlines.of(folder);
        tools.settle_removals(&undo.document_id, &mut until, &actor)?;
        let why = UndoStop::Restarted;
        tools.store.stop_undo(&undo, why, None, &actor)?;
        tracing::warn!(
            undo_id = undo.id,
            document_id = undo.document_id,
            "an undo was cut short by a stop"
        );
    }
    Ok(())
}

/// Without a usable configuration nothing tells whether a share is mounted.
fn at(config: Option<&Config>, step: &Step) -> Option<Place> {
    place(config?, &step.destination_id, &step.folder)
}
