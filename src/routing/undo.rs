//! Takes a completed routing back: the copies that Pointsman may remove, then the
//! document, which returns to a queue. Also what a person says of a copy that stayed.
//!
//! An undo runs on the thread of the page that asks for it, under the reservation of its
//! document, so that the routings of other documents go on.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::time::Instant;

use super::fs::{self, Look, Place};
use super::tools::{Removal, Tools};
use super::{Desk, Right, find, place};
use crate::auth::{Actor, PersonActor};
use crate::config::Config;
use crate::store::{
    CopyChoice, CopyOutcome, CopyState, Delivered, Error, Refusal, SettledAs, Settling, StepState,
    Undo, UndoBeginning, UndoStop, Undoable,
};

/// What an undo finds of a copy before it changes anything.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Found {
    /// Unchanged, where Pointsman may remove it without asking.
    Removable,
    /// Unchanged, where a person says whether it goes.
    Asks,
    Gone,
    Changed,
    /// It was there before Pointsman.
    AlreadyThere,
    /// Another document that was sent counts on the same file.
    Shared,
    /// The configuration no longer tells how to find it.
    Unconfigured,
    /// An earlier removal of it did not end. An undo ends it first.
    CutShort,
}

/// Why a destination stops an undo before it begins.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Obstacle {
    NotReady(Refusal),
    /// It does not tell, or not in time, what became of its copy.
    NoAnswer,
}

/// Why a routing cannot be undone now. Nothing changed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum UndoRefusal {
    ConfigInvalid,
    /// Neither the queue of the routing nor the one of the input exists.
    NoQueue,
    Destinations(Vec<(String, Obstacle)>),
}

/// The copies of a document that were not removed, and what was found of each.
pub type Survey = Vec<(Delivered, Found)>;

/// What became of the demand for an undo.
#[derive(Debug)]
pub enum UndoAnswer {
    /// It ran, and the store tells how it ended.
    Ended,
    Refused(UndoRefusal),
    /// A copy needs a choice that the person did not make, or would be removed although
    /// the person was not told: it changed, or its destination did.
    Undecided(Survey),
    /// The document is being routed, or another demand about it runs.
    Busy,
    /// The routing may not be undone any more.
    OutOfDate,
}

/// What became of an answer to an incident.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SettlingAnswer {
    Ended(Settling),
    /// The document is being routed, or another demand about it runs.
    Busy,
}

/// What was found, and what goes on with it.
struct Ready {
    config_number: i64,
    queue_id: String,
    copies: Vec<(Delivered, Found, Option<Place>)>,
}

impl Ready {
    fn into_survey(self) -> Survey {
        let copies = self.copies.into_iter();
        copies.map(|(copy, found, _)| (copy, found)).collect()
    }
}

impl Desk {
    /// Whether a demand of a person about this document runs.
    pub fn is_reserved(&self, document_id: &str) -> bool {
        self.shared.state().reserved.contains(document_id)
    }

    /// Looks at what an undo would do, and changes nothing. Blocks, but not longer than
    /// a page may take. `None`: the routing may not be undone.
    pub fn survey_undo(
        &self,
        routing_id: &str,
    ) -> Result<Option<Result<Survey, UndoRefusal>>, Error> {
        let tools = &self.shared.tools;
        let Some(routing) = tools.store.undoable(routing_id)? else {
            return Ok(None);
        };
        let until = Instant::now() + tools.timing.page;
        Ok(Some(tools.survey(&routing, until)?.map(Ready::into_survey)))
    }

    /// Undoes a routing for a person who confirmed it, with a choice for each copy that
    /// needs one. `announced` has the ids of the copies that the person was told would be
    /// removed. Blocks, but not longer than a page may take.
    pub fn undo(
        &self,
        routing_id: &str,
        choices: &BTreeMap<String, CopyChoice>,
        announced: &BTreeSet<String>,
        person: &PersonActor,
    ) -> Result<UndoAnswer, Error> {
        let tools = &self.shared.tools;
        let store = &tools.store;
        let until = Instant::now() + tools.timing.page;
        let Some(routing) = store.undoable(routing_id)? else {
            return Ok(UndoAnswer::OutOfDate);
        };
        let Some(_reserved) = self.reserve(&routing.document_id) else {
            return Ok(UndoAnswer::Busy);
        };
        // Another page may have undone it just before the reservation.
        if store.undoable(routing_id)?.is_none() {
            return Ok(UndoAnswer::OutOfDate);
        }
        // Nobody runs it any more, since the document was free.
        if let Some(stale) = store.running_undo(&routing.document_id)? {
            store.stop_undo(&stale, UndoStop::InternalError, None, person.actor())?;
        }
        tools.settle_removals(&routing.document_id, &mut |_| until, person.actor())?;

        let (undo, ready) = loop {
            let ready = match tools.survey(&routing, until)? {
                Ok(ready) => ready,
                Err(refusal) => return Ok(UndoAnswer::Refused(refusal)),
            };
            let cut_short = ready.copies.iter();
            let cut_short = cut_short.filter(|(_, found, _)| *found == Found::CutShort);
            let cut_short: Vec<_> = cut_short
                .map(|(copy, ..)| (copy.destination_id.clone(), Obstacle::NoAnswer))
                .collect();
            if !cut_short.is_empty() {
                let refusal = UndoRefusal::Destinations(cut_short);
                return Ok(UndoAnswer::Refused(refusal));
            }
            let is_undecided = |(copy, found, _): &(Delivered, Found, _)| {
                let is_told = match found {
                    Found::Asks => false,
                    Found::Removable => announced.contains(&copy.id),
                    _ => true,
                };
                !is_told && !choices.contains_key(&copy.id)
            };
            if ready.copies.iter().any(is_undecided) {
                return Ok(UndoAnswer::Undecided(ready.into_survey()));
            }
            let mut destinations = Vec::new();
            for (copy, found, _) in &ready.copies {
                if *found != Found::Unconfigured {
                    destinations.push(copy.destination_id.as_str());
                }
            }
            let beginning = store.begin_undo(
                &routing,
                &ready.queue_id,
                &destinations,
                ready.config_number,
                person,
            )?;
            match beginning {
                UndoBeginning::Begun(undo) => break (undo, ready),
                UndoBeginning::OutOfDate => return Ok(UndoAnswer::OutOfDate),
                UndoBeginning::RevisionChanged => {}
            }
        };
        tracing::info!(
            undo_id = undo.id,
            routing_id = undo.routing_id,
            document_id = undo.document_id,
            "undoing a routing"
        );
        match tools.take_back(&undo, &routing, &ready, choices, until, person) {
            Ok(None) => tracing::info!(undo_id = undo.id, "undo done"),
            Ok(Some(destination_id)) => {
                tracing::warn!(undo_id = undo.id, destination_id, "undo incomplete");
            }
            Err(error) => {
                tracing::error!(%error, undo_id = undo.id, "an undo stopped");
                // When this fails too, the next demand or the next start does it.
                store.stop_undo(&undo, UndoStop::InternalError, None, person.actor())?;
            }
        }
        Ok(UndoAnswer::Ended)
    }

    /// Closes an incident about a copy with what a person says of it.
    pub fn settle_incident(
        &self,
        incident_id: &str,
        answer: SettledAs,
        person: &PersonActor,
    ) -> Result<SettlingAnswer, Error> {
        let store = &self.shared.tools.store;
        let Some((document_id, _)) = store.incident_document(incident_id)? else {
            return Ok(SettlingAnswer::Ended(Settling::NotFound));
        };
        let Some(_reserved) = self.reserve(&document_id) else {
            return Ok(SettlingAnswer::Busy);
        };
        let settling = store.settle_incident(incident_id, answer, person)?;
        Ok(SettlingAnswer::Ended(settling))
    }
}

impl Tools {
    /// Finds out what became of the removals of a document that did not answer or that a
    /// stop cut short. One whose destination does not tell stays open.
    pub fn settle_removals(
        &self,
        document_id: &str,
        until: &mut dyn FnMut(&str) -> Instant,
        actor: &Actor,
    ) -> Result<(), Error> {
        let active = self.store.active()?;
        let config = active
            .as_ref()
            .and_then(|active| active.config.as_ref().ok());
        let Some(config) = config else {
            return Ok(());
        };
        let fingerprint = self.store.fingerprint(document_id)?;
        for step in self.store.unsettled_steps(document_id)? {
            if let Some(place) = place(config, &step.destination_id, &step.folder) {
                let until = until(&step.folder);
                self.settle_open(&step, place, &fingerprint, until, &|| {}, actor)?;
            }
        }
        Ok(())
    }

    /// Checks every destination that holds a copy of the document, and looks at each
    /// copy. Writes nothing, neither in a folder nor in the store.
    fn survey(
        &self,
        routing: &Undoable,
        until: Instant,
    ) -> Result<Result<Ready, UndoRefusal>, Error> {
        let active = self.store.active()?;
        let Some((revision, config)) = active
            .as_ref()
            .and_then(|revision| Some((revision, revision.config.as_ref().ok()?)))
        else {
            return Ok(Err(UndoRefusal::ConfigInvalid));
        };
        let Some(queue_id) = queue_of(config, routing) else {
            return Ok(Err(UndoRefusal::NoQueue));
        };
        let mut copies = Vec::new();
        let mut obstacles = Vec::new();
        for copy in self.store.copies(&routing.document_id)? {
            if copy.state == CopyState::Removed {
                continue;
            }
            match self.find_copy(config, &copy, &routing.fingerprint, until)? {
                Ok((found, place)) => copies.push((copy, found, place)),
                Err(obstacle) => {
                    obstacles.push((copy.destination_id, obstacle));
                    // The time is for all of them: the next ones would not be to blame.
                    if Instant::now() >= until {
                        break;
                    }
                }
            }
        }
        Ok(if obstacles.is_empty() {
            Ok(Ready {
                config_number: revision.number,
                queue_id,
                copies,
            })
        } else {
            Err(UndoRefusal::Destinations(obstacles))
        })
    }

    fn find_copy(
        &self,
        config: &Config,
        copy: &Delivered,
        fingerprint: &str,
        until: Instant,
    ) -> Result<Result<(Found, Option<Place>), Obstacle>, Error> {
        let known = match copy.state {
            _ if copy.already_present => Some(Found::AlreadyThere),
            CopyState::Gone => Some(Found::Gone),
            CopyState::Changed => Some(Found::Changed),
            _ => None,
        };
        // Its removal may still happen, or have happened: nothing else can be told of it.
        let step = self.store.step(&copy.step_id)?;
        let is_removing = step.is_some_and(|step| step.state == StepState::Removing);
        let known = if is_removing {
            Some(Found::CutShort)
        } else {
            known
        };
        let nowhere = Ok(Ok((known.unwrap_or(Found::Unconfigured), None)));
        let Some(destination) = find(config, &copy.destination_id) else {
            return nowhere;
        };
        let place = Place::new(&copy.folder, destination);
        let checked = place.clone();
        let check = self.run(until, &|| {}, move |files, _| {
            fs::check(files, &checked, checked.own_staging())
        });
        match check {
            Some(Ok(())) => {}
            // The destination moved, and its old folder went away.
            Some(Err(Refusal::Missing)) if copy.folder != destination.path => return nowhere,
            Some(Err(refusal)) => return Ok(Err(Obstacle::NotReady(refusal))),
            None => return Ok(Err(Obstacle::NoAnswer)),
        }
        if let Some(found) = known {
            return Ok(Ok((found, Some(place))));
        }
        let (at, path, expected) = (place.clone(), copy.path(), fingerprint.to_owned());
        let look = self.run(until, &|| {}, move |files, _| {
            fs::look(files, &at, &path, &expected)
        });
        let found = match look {
            Some(Look::Same) if self.store.is_shared(copy)? => Found::Shared,
            Some(Look::Same) if destination.allow_delete => Found::Removable,
            Some(Look::Same) => Found::Asks,
            Some(Look::Absent) => Found::Gone,
            Some(Look::Other) => Found::Changed,
            Some(Look::Unknown) | None => return Ok(Err(Obstacle::NoAnswer)),
        };
        Ok(Ok((found, Some(place))))
    }

    /// Treats each copy, then ends the undo. Returns the destination of the copy that
    /// could not be removed, when the undo stops there.
    fn take_back(
        &self,
        undo: &Undo,
        routing: &Undoable,
        ready: &Ready,
        choices: &BTreeMap<String, CopyChoice>,
        until: Instant,
        person: &PersonActor,
    ) -> Result<Option<String>, Error> {
        let mut outcomes = HashMap::new();
        for (copy, found, place) in &ready.copies {
            let right = match (found, choices.get(&copy.id)) {
                (Found::AlreadyThere, _) => {
                    outcomes.insert(copy.id.clone(), CopyOutcome::AlreadyPresent);
                    continue;
                }
                (Found::Removable | Found::Asks, Some(CopyChoice::Remove)) => Right::Confirmed,
                (Found::Removable, None) => Right::Allowed,
                // Also where the destination allows the deletion by now: the person said no.
                _ => Right::None,
            };
            let outcome = match (right, place) {
                (Right::None, _) => {
                    self.leave(copy, *found, place.as_ref(), routing, until, person)?
                }
                _ => {
                    let removal = self.remove_copy(
                        copy,
                        &routing.fingerprint,
                        place.clone(),
                        until,
                        &|| {},
                        (person.actor(), right),
                    )?;
                    match removal {
                        // The store knows it.
                        Removal::Removed => continue,
                        Removal::Gone => CopyOutcome::Gone,
                        Removal::Changed => CopyOutcome::Changed,
                        Removal::NotOurs => CopyOutcome::AlreadyPresent,
                        Removal::Shared => CopyOutcome::Left,
                        Removal::Failed | Removal::NotAllowed => {
                            let id = &copy.destination_id;
                            let why = UndoStop::RemovalFailed;
                            self.store.stop_undo(undo, why, Some(id), person.actor())?;
                            return Ok(Some(id.clone()));
                        }
                    }
                }
            };
            outcomes.insert(copy.id.clone(), outcome);
        }
        self.store.end_undo(undo, &outcomes, person)?;
        Ok(None)
    }

    /// Records that a copy that stays is gone or changed, when it is.
    fn leave(
        &self,
        copy: &Delivered,
        found: Found,
        place: Option<&Place>,
        routing: &Undoable,
        until: Instant,
        person: &PersonActor,
    ) -> Result<CopyOutcome, Error> {
        match copy.state {
            CopyState::Gone => return Ok(CopyOutcome::Gone),
            CopyState::Changed => return Ok(CopyOutcome::Changed),
            _ => {}
        }
        let (Some(place), true) = (place, found != Found::Unconfigured) else {
            return Ok(CopyOutcome::Left);
        };
        let look = self.look_at(
            copy,
            &routing.fingerprint,
            place.clone(),
            until,
            &|| {},
            person.actor(),
        )?;
        Ok(match look {
            Look::Absent => CopyOutcome::Gone,
            Look::Other => CopyOutcome::Changed,
            Look::Same | Look::Unknown => CopyOutcome::Left,
        })
    }
}

/// The queue that the document returns to: the one of the routing, or the one of the
/// input when that one is gone.
fn queue_of(config: &Config, routing: &Undoable) -> Option<String> {
    let exists = |id: &str| config.queues.iter().any(|queue| queue.id == id);
    if exists(&routing.queue_id) {
        return Some(routing.queue_id.clone());
    }
    let mut inputs = config.inputs.iter();
    let input = inputs.find(|input| input.id == routing.input_id)?;
    exists(&input.queue).then(|| input.queue.clone())
}
