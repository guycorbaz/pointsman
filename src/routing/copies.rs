//! What happens to the copies of a document that an undo or a discard takes back: they are
//! looked at first, then each one is removed or stays.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::time::Instant;

use super::fs::{self, Look, Place};
use super::tools::{Removal, Share, Tools};
use super::{Right, find};
use crate::auth::PersonActor;
use crate::config::Config;
use crate::store::{
    CopyChoice, CopyOutcome, CopyState, Delivered, Error, Refusal, Revision, Spot, StepState,
};

/// What an undo or a discard finds of a copy before it changes anything.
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
    /// The same file is another copy that counts.
    Shared,
    /// Whether it is could not be checked.
    Unchecked,
    /// The configuration no longer tells how to find it.
    Unconfigured,
    /// An earlier removal of it did not end. It is ended first.
    CutShort,
}

/// Why a destination stops an undo or a discard before it begins.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Obstacle {
    NotReady(Refusal),
    /// It does not tell, or not in time, what became of its copy.
    NoAnswer,
}

/// Why a routing cannot be undone, or a document not discarded or returned, now. Nothing
/// changed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TakeBackRefusal {
    ConfigInvalid,
    /// Neither the queue that the document left nor the one of its input exists.
    NoQueue,
    Destinations(Vec<(Spot, Obstacle)>),
}

/// The copies of a document that were not removed, and what was found of each.
pub type Survey = Vec<(Delivered, Found)>;

/// What a person said of the copies on the page that asked.
pub struct Said<'a> {
    /// For each copy that needs a choice, by id.
    pub choices: &'a BTreeMap<String, CopyChoice>,
    /// The ids of the copies that the person was told would be removed.
    pub announced: &'a BTreeSet<String>,
}

/// The copies of a document that were not removed, as found, and the place of each.
pub struct Surveyed(Vec<(Delivered, Found, Option<Place>)>);

impl Surveyed {
    pub fn none() -> Self {
        Self(Vec::new())
    }

    pub fn into_survey(self) -> Survey {
        let copies = self.0.into_iter();
        copies.map(|(copy, found, _)| (copy, found)).collect()
    }

    /// The refusal when an earlier removal still did not end.
    pub fn cut_short(&self) -> Option<TakeBackRefusal> {
        let cut_short = self.0.iter();
        let cut_short = cut_short.filter(|(_, found, _)| *found == Found::CutShort);
        let cut_short: Vec<_> = cut_short
            .map(|(copy, ..)| (copy.spot(), Obstacle::NoAnswer))
            .collect();
        (!cut_short.is_empty()).then_some(TakeBackRefusal::Destinations(cut_short))
    }

    /// Whether a copy needs a choice that the person did not make, or would be removed
    /// although the person was not told.
    pub fn is_undecided(&self, said: &Said) -> bool {
        self.0.iter().any(|(copy, found, _)| {
            let is_told = match found {
                Found::Asks => false,
                Found::Removable => said.announced.contains(&copy.id),
                _ => true,
            };
            !is_told && !said.choices.contains_key(&copy.id)
        })
    }

    /// The destinations that the configuration has.
    pub fn destinations(&self) -> Vec<&str> {
        let configured = self.0.iter();
        let configured = configured.filter(|(_, found, _)| *found != Found::Unconfigured);
        configured
            .map(|(copy, ..)| copy.destination_id.as_str())
            .collect()
    }
}

/// The active revision with its configuration, when this version can use it.
pub fn usable(active: Option<&Revision>) -> Option<(&Revision, &Config)> {
    let revision = active?;
    Some((revision, revision.config.as_ref().ok()?))
}

impl Tools {
    /// Checks every destination that holds a copy of the document, and looks at each
    /// copy. Writes nothing, neither in a folder nor in the store.
    pub fn survey(
        &self,
        config: &Config,
        document_id: &str,
        fingerprint: &str,
        until: Instant,
    ) -> Result<Result<Surveyed, TakeBackRefusal>, Error> {
        let mut copies = Vec::new();
        let mut obstacles = Vec::new();
        for copy in self.store.copies(document_id)? {
            if copy.state == CopyState::Removed {
                continue;
            }
            match self.find_copy(config, &copy, fingerprint, until)? {
                Ok((found, place)) => copies.push((copy, found, place)),
                Err(obstacle) => {
                    obstacles.push((copy.spot(), obstacle));
                    // The time is for all of them: the next ones would not be to blame.
                    if Instant::now() >= until {
                        break;
                    }
                }
            }
        }
        Ok(if obstacles.is_empty() {
            Ok(Surveyed(copies))
        } else {
            Err(TakeBackRefusal::Destinations(obstacles))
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
        let place = Place::of_copy(copy, destination);
        let checked = place.clone();
        let check = self.run(until, &|| {}, move |files, _| {
            fs::check(files, &checked, checked.own_staging())
        });
        match check {
            Some(Ok(())) => {}
            // The destination moved, and its old folder went away.
            Some(Err(Refusal::Missing)) if !place.is_of(destination) => return nowhere,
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
            Some(Look::Same) => match self.share(&copy.into(), &place, until, &|| {})? {
                Share::Shared { .. } => Found::Shared,
                Share::Unchecked { .. } => Found::Unchecked,
                Share::Alone { .. } if destination.allow_delete => Found::Removable,
                Share::Alone { .. } => Found::Asks,
            },
            Some(Look::Absent) => Found::Gone,
            Some(Look::Other) => Found::Changed,
            Some(Look::Unknown) | None => return Ok(Err(Obstacle::NoAnswer)),
        };
        Ok(Ok((found, Some(place))))
    }

    /// Treats each copy, and returns what became of each one by its id, or the place of the
    /// first one that could not be removed, where it stops.
    pub fn take_back(
        &self,
        surveyed: &Surveyed,
        fingerprint: &str,
        said: &Said,
        until: Instant,
        person: &PersonActor,
    ) -> Result<Result<HashMap<String, CopyOutcome>, Spot>, Error> {
        let mut outcomes = HashMap::new();
        for (copy, found, place) in &surveyed.0 {
            let right = match (found, said.choices.get(&copy.id)) {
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
                    self.leave(copy, *found, place.as_ref(), fingerprint, until, person)?
                }
                _ => {
                    let removal = self.remove_copy(
                        copy,
                        fingerprint,
                        place.clone(),
                        until,
                        &|| {},
                        (person.actor(), right),
                    )?;
                    match removal {
                        Removal::Removed => CopyOutcome::Removed,
                        Removal::Gone => CopyOutcome::Gone,
                        Removal::Changed => CopyOutcome::Changed,
                        Removal::NotOurs => CopyOutcome::AlreadyPresent,
                        Removal::Shared | Removal::Unchecked => CopyOutcome::Left,
                        Removal::Failed | Removal::NotAllowed => {
                            return Ok(Err(copy.spot()));
                        }
                    }
                }
            };
            outcomes.insert(copy.id.clone(), outcome);
        }
        Ok(Ok(outcomes))
    }

    /// Records that a copy that stays is gone or changed, when it is.
    fn leave(
        &self,
        copy: &Delivered,
        found: Found,
        place: Option<&Place>,
        fingerprint: &str,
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
            fingerprint,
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

/// The queue that a document returns to: the one it left, or the one of its input when that
/// one is gone.
pub fn queue_of(config: &Config, left: &str, input_id: &str) -> Option<String> {
    let exists = |id: &str| config.queues.iter().any(|queue| queue.id == id);
    if exists(left) {
        return Some(left.to_owned());
    }
    let mut inputs = config.inputs.iter();
    let input = inputs.find(|input| input.id == input_id)?;
    exists(&input.queue).then(|| input.queue.clone())
}
