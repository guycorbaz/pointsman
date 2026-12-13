//! The undo of a routing: what it would do, its confirmation, and the way back to it.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use askama::Template;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::{Extension, Form};

use super::page::{Context, Failure, Page, blocking, message, render};
use super::routing::{copy_choice, go_to};
use super::{Server, words};
use crate::auth::{self, Action, PersonActor, Scope};
use crate::config::quote;
use crate::i18n::Language;
use crate::routing::{Found, Obstacle, Survey, UndoAnswer, UndoRefusal};
use crate::store::{CopyChoice, Delivered, Error, Routing, UndoState};

#[derive(Template)]
#[template(path = "undo.html")]
struct UndoPage {
    page: Page,
    routing_id: String,
    file: String,
    /// Why the person is asked again.
    notice: Option<String>,
    /// Why there is nothing to confirm.
    refusal: Option<Refusal>,
    copies: Vec<CopyLine>,
}

struct Refusal {
    text: String,
    /// One per destination.
    reasons: Vec<String>,
}

struct CopyLine {
    id: String,
    text: String,
    has_choice: bool,
    /// The page says that it will be removed: the form tells so.
    is_announced: bool,
}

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
            None => outdated(&id),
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
    let is_confirmed = fields.iter().any(|(name, value)| {
        let field = (name.as_str(), value.as_str());
        field == ("confirm", "yes")
    });
    let choices: BTreeMap<String, CopyChoice> = fields
        .iter()
        .filter_map(|(name, value)| copy_choice(name, value))
        .collect();
    let announced: BTreeSet<String> = fields
        .into_iter()
        .filter_map(|(name, value)| (name == "announced").then_some(value))
        .collect();
    blocking(language, move || {
        let Some(routing) = find(&server, &page, &id)? else {
            return Ok(message(StatusCode::NOT_FOUND, page, "routing-not-found"));
        };
        if !may_undo(&person, &routing) {
            return Ok(StatusCode::FORBIDDEN.into_response());
        }
        if !is_confirmed {
            return Ok(go_to(&format!("/routings/{id}/undo")));
        }
        Ok::<_, Error>(
            match server.desk.undo(&id, &choices, &announced, &person)? {
                UndoAnswer::Ended => go_to(&format!("/routings/{id}")),
                UndoAnswer::Busy => busy(&id),
                UndoAnswer::OutOfDate => outdated(&id),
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
    survey: Result<Survey, UndoRefusal>,
    is_asked_again: bool,
) -> Response {
    let (copies, refusal) = match survey {
        Ok(copies) => (copies, None),
        Err(why) => (Vec::new(), Some(refused(&page, &why))),
    };
    let view = UndoPage {
        routing_id: routing.id.clone(),
        file: quote(&routing.document_name),
        notice: is_asked_again.then(|| page.language.text("undo-asked-again")),
        refusal,
        copies: copies
            .iter()
            .map(|(copy, found)| CopyLine {
                id: copy.id.clone(),
                text: line(&page, copy, *found),
                has_choice: *found == Found::Asks,
                is_announced: *found == Found::Removable,
            })
            .collect(),
        page,
    };
    render(StatusCode::OK, &view)
}

fn refused(page: &Page, why: &UndoRefusal) -> Refusal {
    let language = page.language;
    let key = match why {
        UndoRefusal::ConfigInvalid => "undo-refused-config-invalid",
        UndoRefusal::NoQueue => "undo-refused-no-queue",
        UndoRefusal::Destinations(_) => "undo-refused-destinations",
    };
    let destinations = match why {
        UndoRefusal::Destinations(destinations) => destinations.as_slice(),
        _ => &[],
    };
    let reason = |(id, obstacle): &(String, Obstacle)| {
        let reason = match obstacle {
            Obstacle::NotReady(refusal) => {
                let code = refusal.as_str().replace('_', "-");
                language.text(&format!("routing-refused-{code}.short"))
            }
            Obstacle::NoAnswer => language.text("undo-refused-no-answer"),
        };
        language.text_with(
            "routing-copy-not-ready",
            [("destination", page.destination(id)), ("reason", reason)],
        )
    };
    Refusal {
        text: language.text(key),
        reasons: destinations.iter().map(reason).collect(),
    }
}

/// What will happen to a copy, in the words of what its destination does with files.
fn line(page: &Page, copy: &Delivered, found: Found) -> String {
    let key = match found {
        Found::Removable => "undo-copy-removable",
        Found::Asks => "undo-copy-asks",
        Found::Gone => "undo-copy-gone",
        Found::Changed => "undo-copy-changed",
        Found::AlreadyThere => "undo-copy-already-there",
        Found::Shared => "undo-copy-shared",
        Found::Unconfigured => "undo-copy-unconfigured",
        Found::CutShort => "undo-copy-cut-short",
    };
    let args = [
        ("destination", page.destination(&copy.destination_id)),
        ("consumer", copy.consumer.clone()),
        ("file", words::short_name(&copy.final_name)),
    ];
    page.language.text_with(key, args)
}
