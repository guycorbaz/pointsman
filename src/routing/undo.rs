//! Takes a completed routing back: the copies that Pointsman may remove, then the
//! document, which returns to a queue. Also what a person says of a copy that stayed.
//!
//! An undo runs on the thread of the page that asks for it, under the reservation of its
//! document, so that the routings of other documents go on.

use std::collections::{BTreeMap, BTreeSet};
use std::time::Instant;

use super::copies::{Said, Survey, Surveyed, TakeBackRefusal, queue_of, usable};
use super::tools::Tools;
use super::{Desk, place_of_step, unless_moved};
use crate::auth::{Actor, PersonActor};
use crate::store::{
    CopyChoice, Error, Revision, Settled, SettledAs, Settling, Spot, Step, Undo, UndoBeginning,
    UndoStop, Undoable,
};

/// What became of the demand for an undo.
#[derive(Debug)]
pub enum UndoAnswer {
    /// It ran, and the store tells how it ended.
    Ended,
    Refused(TakeBackRefusal),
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
    ) -> Result<Option<Result<Survey, TakeBackRefusal>>, Error> {
        let tools = &self.shared.tools;
        let Some(routing) = tools.store.undoable(routing_id)? else {
            return Ok(None);
        };
        let until = Instant::now() + tools.timing.page;
        let active = tools.store.active()?;
        let found = tools.survey_routing(&routing, active.as_deref(), until)?;
        Ok(Some(found.map(|(.., surveyed)| surveyed.into_survey())))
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

        let said = Said { choices, announced };
        let (undo, surveyed) = loop {
            let active = store.active()?;
            let (revision, queue_id, surveyed) =
                match tools.survey_routing(&routing, active.as_deref(), until)? {
                    Ok(ready) => ready,
                    Err(refusal) => return Ok(UndoAnswer::Refused(refusal)),
                };
            if let Some(refusal) = surveyed.cut_short() {
                return Ok(UndoAnswer::Refused(refusal));
            }
            if surveyed.is_undecided(&said) {
                return Ok(UndoAnswer::Undecided(surveyed.into_survey()));
            }
            let destinations = surveyed.destinations();
            let beginning =
                store.begin_undo(&routing, &queue_id, &destinations, revision, person)?;
            match beginning {
                UndoBeginning::Begun(undo) => break (undo, surveyed),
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
        match tools.undo(&undo, &routing, &surveyed, &said, until, person) {
            Ok(None) => tracing::info!(undo_id = undo.id, "undo done"),
            Ok(Some(Spot { destination_id, .. })) => {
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
    /// stop cut short, or of a copy that nothing told of. One whose destination does not tell
    /// stays open. Returns the steps of which the destination has no trace: only a person can
    /// go on without them.
    pub fn settle_removals(
        &self,
        document_id: &str,
        until: &mut dyn FnMut(&str) -> Instant,
        actor: &Actor,
    ) -> Result<Vec<Step>, Error> {
        let mut lost = Vec::new();
        let active = self.store.active()?;
        let config = active
            .as_ref()
            .and_then(|active| active.config.as_ref().ok());
        let Some(config) = config else {
            return Ok(lost);
        };
        let fingerprint = self.store.fingerprint(document_id)?;
        for step in self.store.unsettled_steps(document_id)? {
            let settled = match place_of_step(config, &step) {
                Some(place) => {
                    let until = until(&step.destination_id);
                    self.settle_open(&step, place, &fingerprint, until, &|| {}, actor)?
                }
                None => Settled::Unknown,
            };
            if unless_moved(config, &step, settled) == Settled::Lost {
                lost.push(step);
            }
        }
        Ok(lost)
    }

    /// What an undo starts from: the number of the revision, the queue that the document
    /// returns to, and its copies. Writes nothing.
    fn survey_routing(
        &self,
        routing: &Undoable,
        active: Option<&Revision>,
        until: Instant,
    ) -> Result<Result<(i64, String, Surveyed), TakeBackRefusal>, Error> {
        let Some((revision, config)) = usable(active) else {
            return Ok(Err(TakeBackRefusal::ConfigInvalid));
        };
        let Some(queue_id) = queue_of(config, &routing.queue_id, &routing.input_id) else {
            return Ok(Err(TakeBackRefusal::NoQueue));
        };
        let surveyed = self.survey(config, &routing.document_id, &routing.fingerprint, until)?;
        Ok(surveyed.map(|surveyed| (revision.number, queue_id, surveyed)))
    }

    /// Treats each copy, then ends the undo. Returns the place of the copy that
    /// could not be removed, when the undo stops there.
    fn undo(
        &self,
        undo: &Undo,
        routing: &Undoable,
        surveyed: &Surveyed,
        said: &Said,
        until: Instant,
        person: &PersonActor,
    ) -> Result<Option<Spot>, Error> {
        match self.take_back(surveyed, &routing.fingerprint, said, until, person)? {
            Ok(outcomes) => {
                self.store.end_undo(undo, &outcomes, person)?;
                Ok(None)
            }
            Err(spot) => {
                let why = UndoStop::RemovalFailed;
                self.store
                    .stop_undo(undo, why, Some(&spot), person.actor())?;
                Ok(Some(spot))
            }
        }
    }
}
