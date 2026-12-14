//! The undo of a routing: what it would do, its confirmation, and the way back to it.

use std::sync::Arc;

use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::{Extension, Form};

use super::Server;
use super::page::{Context, Failure, Page, blocking, message};
use super::routing::go_to;
use super::take_back::{self, Answer, Demand, Subject, Words};
use crate::auth::{self, Action, PersonActor, Scope};
use crate::i18n::Language;
use crate::routing::{Survey, TakeBackRefusal, UndoAnswer};
use crate::store::{Error, Original, Routing, UndoState};

/// Why an undo may or may not be offered for a routing.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Offer {
    Undo,
    /// The last undo did not end.
    Again,
    /// An undo runs now.
    Running,
}

/// What a page offers for a routing, if anything.
pub fn offer(server: &Server, page: &Page, routing: &Routing) -> Option<Offer> {
    if !routing.can_undo || !page.may(Action::Undo, &routing.queue_id) {
        return None;
    }
    Some(match routing.undo {
        None | Some(UndoState::Done) => Offer::Undo,
        // One that nobody runs any more did not end.
        Some(UndoState::Running) if server.desk.is_reserved(&routing.document_id) => Offer::Running,
        Some(UndoState::Running | UndoState::Incomplete) => Offer::Again,
    })
}

fn outdated(id: &str) -> Response {
    go_to(&format!("/routings/{id}?notice=undo-outdated"))
}

/// The page of a routing that cannot be undone, or not any more.
fn refused(server: &Server, routing: &Routing) -> Result<Response, Error> {
    let original = server.store.original(&routing.document_id)?;
    Ok(match original {
        Some((.., Original::Expired)) => {
            go_to(&format!("/routings/{}?notice=undo-expired", routing.id))
        }
        _ => outdated(&routing.id),
    })
}

fn busy(id: &str) -> Response {
    go_to(&format!("/routings/{id}?notice=undo-busy"))
}

/// The routing of this id, when the person may know of it.
fn find(server: &Server, page: &Page, id: &str) -> Result<Option<Routing>, Error> {
    let routing = server.store.routing(id)?.map(|detail| detail.routing);
    Ok(routing.filter(|routing| page.may_see(&routing.queue_id)))
}

fn may_undo(person: &PersonActor, routing: &Routing) -> bool {
    let scope = Scope::Queue(&routing.queue_id);
    auth::may(person.actor(), Action::Undo, scope)
}

/// Shows what an undo would do with each copy, and changes nothing.
pub async fn ask(
    language: Language,
    person: PersonActor,
    State(server): State<Server>,
    Extension(context): Extension<Arc<Context>>,
    Path(id): Path<String>,
) -> Result<Response, Failure> {
    let page = Page::new(language, context);
    blocking(language, move || {
        let Some(routing) = find(&server, &page, &id)? else {
            return Ok(message(StatusCode::NOT_FOUND, page, "routing-not-found"));
        };
        if !may_undo(&person, &routing) {
            return Ok(StatusCode::FORBIDDEN.into_response());
        }
        if server.desk.is_reserved(&routing.document_id) {
            return Ok(busy(&id));
        }
        Ok::<_, Error>(match server.desk.survey_undo(&id)? {
            None => refused(&server, &routing)?,
            Some(survey) => show(page, &routing, survey, false),
        })
    })
    .await
}

/// Undoes a routing that a person confirmed, and leads to the page that tells the
/// outcome of each copy.
pub async fn confirm(
    language: Language,
    person: PersonActor,
    State(server): State<Server>,
    Extension(context): Extension<Arc<Context>>,
    Path(id): Path<String>,
    Form(fields): Form<Vec<(String, String)>>,
) -> Result<Response, Failure> {
    let page = Page::new(language, context);
    let answer = Answer::read(fields);
    blocking(language, move || {
        let Some(routing) = find(&server, &page, &id)? else {
            return Ok(message(StatusCode::NOT_FOUND, page, "routing-not-found"));
        };
        if !may_undo(&person, &routing) {
            return Ok(StatusCode::FORBIDDEN.into_response());
        }
        if !answer.is_confirmed {
            return Ok(go_to(&format!("/routings/{id}/undo")));
        }
        Ok::<_, Error>(
            match server
                .desk
                .undo(&id, &answer.choices, &answer.announced, &person)?
            {
                UndoAnswer::Ended => go_to(&format!("/routings/{id}")),
                UndoAnswer::Busy => busy(&id),
                UndoAnswer::OutOfDate => refused(&server, &routing)?,
                UndoAnswer::Refused(refusal) => show(page, &routing, Err(refusal), false),
                UndoAnswer::Undecided(survey) => show(page, &routing, Ok(survey), true),
            },
        )
    })
    .await
}

fn show(
    page: Page,
    routing: &Routing,
    survey: Result<Survey, TakeBackRefusal>,
    is_asked_again: bool,
) -> Response {
    let back = format!("/routings/{}", routing.id);
    let subject = Subject {
        address: format!("{back}/undo"),
        back,
        file: &routing.document_name,
    };
    let words = Words {
        title: page.language.text("undo-title"),
        prompts: vec![page.language.text("undo-prompt")],
        unconfirmed: Vec::new(),
        tells_of_copies: true,
        confirm: page.language.text("undo-confirm"),
    };
    let asked = survey.map_err(|why| take_back::refused(&page, Demand::Undo, &why));
    take_back::show(page, Demand::Undo, subject, words, asked, is_asked_again)
}
