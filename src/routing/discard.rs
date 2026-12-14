//! Takes a waiting document out of its queue for a person, once its copies are treated as by
//! an undo, and puts it back.
//!
//! Both run on the thread of the page that asks, under the reservation of the document. A
//! stop before the end of a discard leaves the document in its queue.

use std::collections::{BTreeMap, BTreeSet};
use std::time::Instant;

use super::Desk;
use super::copies::{Obstacle, Said, Survey, Surveyed, TakeBackRefusal, queue_of, usable};
use super::tools::Tools;
use crate::auth::PersonActor;
use crate::store::{CopyChoice, CopyState, Error, Place, Return, Spot, Step, StepState};

/// What became of the demand for a discard. But for the first answer, the document is where
/// it was.
#[derive(Debug)]
pub enum DiscardAnswer {
    /// The id of the discard.
    Discarded(String),
    Refused(TakeBackRefusal),
    /// The copy at this place could not be removed. Those before it may be.
    RemovalFailed(Spot),
    /// A copy needs a choice that the person did not make, or would be removed although
    /// the person was not told: it changed, or its destination did.
    Undecided(Survey),
    /// The document is being routed, or another demand about it runs.
    Busy,
    /// The document does not wait any more.
    OutOfDate,
}

/// What became of the demand to return a discarded document. But for the first answer, it
/// is where it was.
#[derive(Debug, PartialEq, Eq)]
pub enum ReturnAnswer {
    Returned,
    Refused(TakeBackRefusal),
    /// Another demand about the document runs.
    Busy,
    /// The discard was taken back already.
    OutOfDate,
    /// The original was deleted at the end of its period.
    Expired,
}

impl Desk {
    /// Looks at what a discard would do with the copies of a waiting document, and changes
    /// nothing. Returns them with the steps whose copy may have arrived. Blocks,
    /// but not longer than a page may take.
    pub fn survey_discard(
        &self,
        document_id: &str,
    ) -> Result<Result<(Survey, Vec<Step>), TakeBackRefusal>, Error> {
        let tools = &self.shared.tools;
        let until = Instant::now() + tools.timing.page;
        let surveyed = tools.survey_waiting(document_id, until)?;
        // A removal that is open has its copy in the survey.
        let steps = tools.store.unsettled_steps(document_id)?.into_iter();
        let uncertain = steps.filter(|step| step.state == StepState::Uncertain);
        Ok(surveyed.map(|surveyed| (surveyed.into_survey(), uncertain.collect())))
    }

    /// Discards a document for a person who confirmed it. The choices and `announced` are
    /// those of `undo`, and `unconfirmed` is that of a routing. Blocks, but not longer than a
    /// page may take.
    pub fn discard_document(
        &self,
        document_id: &str,
        choices: &BTreeMap<String, CopyChoice>,
        announced: &BTreeSet<String>,
        unconfirmed: &BTreeSet<String>,
        person: &PersonActor,
    ) -> Result<DiscardAnswer, Error> {
        let tools = &self.shared.tools;
        let store = &tools.store;
        let until = Instant::now() + tools.timing.page;
        let Some(_reserved) = self.reserve(document_id) else {
            return Ok(DiscardAnswer::Busy);
        };
        match store.find_document(document_id)? {
            Some(Place::InQueue(document)) if !document.routing => {}
            _ => return Ok(DiscardAnswer::OutOfDate),
        }
        let mut lost = tools.settle_removals(document_id, &mut |_| until, person.actor())?;
        lost.retain(|step| unconfirmed.contains(&step.id));

        let surveyed = match tools.survey_waiting(document_id, until)? {
            Ok(surveyed) => surveyed,
            Err(refusal) => return Ok(DiscardAnswer::Refused(refusal)),
        };
        // A removal that did not end, or a copy that may have arrived, unless the person goes on
        // without it.
        let mut unsettled = store.unsettled_steps(document_id)?;
        unsettled.retain(|step| lost.iter().all(|lost| lost.id != step.id));
        if !unsettled.is_empty() {
            let open = unsettled.into_iter();
            let open = open.map(|step| (step.spot(), Obstacle::NoAnswer));
            let refusal = TakeBackRefusal::Destinations(open.collect());
            return Ok(DiscardAnswer::Refused(refusal));
        }
        let said = Said { choices, announced };
        if surveyed.is_undecided(&said) {
            return Ok(DiscardAnswer::Undecided(surveyed.into_survey()));
        }
        let fingerprint = store.fingerprint(document_id)?;
        let outcomes = match tools.take_back(&surveyed, &fingerprint, &said, until, person)? {
            Ok(outcomes) => outcomes,
            Err(spot) => {
                let destination_id = &spot.destination_id;
                tracing::warn!(document_id, destination_id, "nothing discarded");
                return Ok(DiscardAnswer::RemovalFailed(spot));
            }
        };
        let Some(discard_id) = store.discard_document(document_id, &outcomes, &lost, person)?
        else {
            return Ok(DiscardAnswer::OutOfDate);
        };
        tracing::info!(discard_id, document_id, "document discarded");
        Ok(DiscardAnswer::Discarded(discard_id))
    }

    /// Returns a discarded document to its queue, or to the one of its input when that one
    /// is gone.
    pub fn return_document(
        &self,
        discard_id: &str,
        person: &PersonActor,
    ) -> Result<ReturnAnswer, Error> {
        let store = &self.shared.tools.store;
        let Some(discard) = store.discard(discard_id)? else {
            return Ok(ReturnAnswer::OutOfDate);
        };
        let Some(_reserved) = self.reserve(&discard.document_id) else {
            return Ok(ReturnAnswer::Busy);
        };
        if discard.returned.is_some() {
            return Ok(ReturnAnswer::OutOfDate);
        }
        loop {
            let active = store.active()?;
            let Some((revision, config)) = usable(active.as_deref()) else {
                return Ok(ReturnAnswer::Refused(TakeBackRefusal::ConfigInvalid));
            };
            let Some(queue_id) = queue_of(config, &discard.queue_id, &discard.input_id) else {
                return Ok(ReturnAnswer::Refused(TakeBackRefusal::NoQueue));
            };
            match store.return_document(discard_id, &queue_id, revision.number, person)? {
                Return::Done => {
                    let document_id = &discard.document_id;
                    tracing::info!(discard_id, document_id, "document returned to a queue");
                    return Ok(ReturnAnswer::Returned);
                }
                Return::OutOfDate => return Ok(ReturnAnswer::OutOfDate),
                Return::Expired => return Ok(ReturnAnswer::Expired),
                Return::RevisionChanged => {}
            }
        }
    }
}

impl Tools {
    /// The copies of a waiting document. One that has none, and surely none, asks nothing
    /// of the destinations nor of the configuration.
    fn survey_waiting(
        &self,
        document_id: &str,
        until: Instant,
    ) -> Result<Result<Surveyed, TakeBackRefusal>, Error> {
        let copies = self.store.copies(document_id)?;
        let has_copies = copies.iter().any(|copy| copy.state != CopyState::Removed);
        if !has_copies && self.store.unsettled_steps(document_id)?.is_empty() {
            return Ok(Ok(Surveyed::none()));
        }
        let active = self.store.active()?;
        let Some((_, config)) = usable(active.as_deref()) else {
            return Ok(Err(TakeBackRefusal::ConfigInvalid));
        };
        let fingerprint = self.store.fingerprint(document_id)?;
        self.survey(config, document_id, &fingerprint, until)
    }
}
