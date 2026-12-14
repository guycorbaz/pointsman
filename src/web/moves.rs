//! The move of a document to the queue that an entry opens, and the way back. The document
//! is shown next in its new queue; nothing asks for a confirmation, since nothing is copied.

use std::sync::Arc;

use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::{Extension, Form};
use serde::Deserialize;

use super::Server;
use super::discard::elsewhere;
use super::page::{Context, Failure, Page, blocking};
use super::routing::{entry, go_to};
use crate::auth::{Action, PersonActor};
use crate::i18n::Language;
use crate::routing::MoveAnswer;
use crate::store::{Document, Error, Place};

/// What the page offers to send a document back to the queue it came from.
pub struct Back {
    /// The id of the move that it takes back.
    pub id: String,
    pub came_from: String,
    pub button: String,
}

/// The way back of a document, while the queue it came from exists and the person may use it.
pub fn back(server: &Server, page: &Page, document: &Document) -> Result<Option<Back>, Error> {
    // Without a usable configuration nothing moves.
    if page.context.is_invalid() || !page.may(Action::Move, &document.queue_id) {
        return Ok(None);
    }
    let way = server.store.way_back(&document.id)?;
    Ok(way
        .filter(|way| page.may(Action::Move, &way.queue_id))
        .and_then(|way| {
            let queue = page.context.queue(&way.queue_id)?;
            let text = |key| {
                let queue = [("queue", queue.label.as_str())];
                page.language.text_with(key, queue)
            };
            Some(Back {
                came_from: text("move-came-from"),
                button: text("move-send-back"),
                id: way.id,
            })
        }))
}

#[derive(Deserialize)]
pub struct Choice {
    entry: String,
}

/// Moves a document to the queue that the chosen entry opens.
pub async fn choose(
    language: Language,
    person: PersonActor,
    State(server): State<Server>,
    Extension(context): Extension<Arc<Context>>,
    Path(id): Path<String>,
    Form(Choice { entry }): Form<Choice>,
) -> Result<Response, Failure> {
    let page = Page::new(language, context);
    blocking(language, move || {
        let mut answer = server.desk.move_document(&id, &entry, &person)?;
        if is_unclear(answer) && is_moved_by(&server, &page, &id, &entry)? {
            answer = MoveAnswer::Moved;
        }
        after(&server, page, &id, answer, "moved")
    })
    .await
}

#[derive(Deserialize)]
pub struct Return {
    #[serde(rename = "move")]
    move_id: String,
}

/// Sends a document back to the queue it came from.
pub async fn send_back(
    language: Language,
    person: PersonActor,
    State(server): State<Server>,
    Extension(context): Extension<Arc<Context>>,
    Path(id): Path<String>,
    Form(Return { move_id }): Form<Return>,
) -> Result<Response, Failure> {
    let page = Page::new(language, context);
    blocking(language, move || {
        let mut answer = server.desk.send_back(&id, &move_id, &person)?;
        if is_unclear(answer) && server.store.is_sent_back(&id, &move_id)? {
            answer = MoveAnswer::Moved;
        }
        after(&server, page, &id, answer, "sent-back")
    })
    .await
}

/// Whether the answer may be the one to the second of two taps, of which the first did, or
/// was doing, what both asked for. Then the place of the document decides.
fn is_unclear(answer: MoveAnswer) -> bool {
    matches!(answer, MoveAnswer::OutOfDate | MoveAnswer::Busy)
}

/// Whether this entry put the document in the queue where it waits. That queue may offer the
/// same entry by now: then the person asked for another move.
fn is_moved_by(server: &Server, page: &Page, id: &str, entry_id: &str) -> Result<bool, Error> {
    let Some(Place::InQueue(document)) = server.store.find_document(id)? else {
        return Ok(false);
    };
    let config = page.context.config();
    let entry = config.and_then(|config| entry(config, entry_id));
    let is_offered = entry.is_some_and(|entry| entry.queue == document.queue_id);
    let way = server.store.way_back(id)?;
    Ok(!is_offered && way.is_some_and(|way| way.entry_id == entry_id))
}

/// Leads to the page that shows where the document is now.
fn after(
    server: &Server,
    page: Page,
    id: &str,
    answer: MoveAnswer,
    done: &str,
) -> Result<Response, Error> {
    let notice = match answer {
        MoveAnswer::Moved => done,
        MoveAnswer::Busy => "move-busy",
        MoveAnswer::OutOfDate => "move-outdated",
        MoveAnswer::Claimed => "move-claimed",
        MoveAnswer::ConfigInvalid => "move-config-invalid",
        MoveAnswer::Forbidden => return Ok(StatusCode::FORBIDDEN.into_response()),
    };
    Ok(match server.store.find_document(id)? {
        Some(Place::InQueue(_)) => go_to(&format!("/documents/{id}?notice={notice}")),
        place => elsewhere(page, place),
    })
}
