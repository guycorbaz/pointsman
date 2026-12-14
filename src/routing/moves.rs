//! Moves a waiting document to the queue that an entry opens, and sends it back. Nothing is
//! copied, and no destination is looked at.
//!
//! Both run under the reservation of the document, as an undo does, so that of a move and any
//! other demand about it at the same moment one happens.

use super::Desk;
use super::copies::usable;
use crate::auth::PersonActor;
use crate::config::Config;
use crate::store::{Error, Moving, Store};

/// What became of the demand to move a document or to send it back. But for the first answer,
/// it is where it was.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MoveAnswer {
    Moved,
    /// The document is being routed, or another demand about it runs.
    Busy,
    /// The document or the configuration changed since the page was made.
    OutOfDate,
    /// Somebody else has the document open.
    Claimed,
    Forbidden,
    ConfigInvalid,
}

impl Desk {
    /// Moves a document to the queue that this entry opens.
    pub fn move_document(
        &self,
        document_id: &str,
        entry_id: &str,
        person: &PersonActor,
    ) -> Result<MoveAnswer, Error> {
        self.change_queue(document_id, |store, active| {
            store.move_document(document_id, entry_id, active, person)
        })
    }

    /// Takes this move of a document back.
    pub fn send_back(
        &self,
        document_id: &str,
        move_id: &str,
        person: &PersonActor,
    ) -> Result<MoveAnswer, Error> {
        self.change_queue(document_id, |store, active| {
            store.send_back(document_id, move_id, active, person)
        })
    }

    fn change_queue(
        &self,
        document_id: &str,
        change: impl Fn(&Store, (i64, &Config)) -> Result<Moving, Error>,
    ) -> Result<MoveAnswer, Error> {
        let store = &self.shared.tools.store;
        let Some(_reserved) = self.reserve(document_id) else {
            return Ok(MoveAnswer::Busy);
        };
        loop {
            let active = store.active()?;
            let Some((revision, config)) = usable(active.as_deref()) else {
                return Ok(MoveAnswer::ConfigInvalid);
            };
            return Ok(match change(store, (revision.number, config))? {
                Moving::Done => {
                    tracing::info!(document_id, "document moved to another queue");
                    MoveAnswer::Moved
                }
                Moving::OutOfDate => MoveAnswer::OutOfDate,
                Moving::Claimed => MoveAnswer::Claimed,
                Moving::Forbidden => MoveAnswer::Forbidden,
                Moving::RevisionChanged => continue,
            });
        }
    }
}
