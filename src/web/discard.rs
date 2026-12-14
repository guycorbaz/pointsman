//! The discard of a waiting document: its confirmation, its page, and the return of the
//! document to its queue.

use std::sync::Arc;

use askama::Template;
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::{Extension, Form};
use serde::Deserialize;

use super::banner::Banner;
use super::original::Keeping;
use super::page::{Context, Failure, Page, blocking, message, render};
use super::queue::go_on;
use super::routing::go_to;
use super::take_back::{self, Answer, Demand, Refusal, Subject, Words};
use super::{Server, words};
use crate::auth::{self, Action, PersonActor, Scope};
use crate::config::{Config, quote};
use crate::i18n::Language;
use crate::routing::{DiscardAnswer, ReturnAnswer, Survey};
use crate::store::{Discard, Document, Error, GoOn, Place, Step};

/// The page of a document that does not wait, for a person who wanted to do something with it.
pub fn elsewhere(page: Page, place: Option<Place>) -> Response {
    match place {
        Some(Place::Discarded { discard_id, .. }) => outdated(&discard_id),
        Some(Place::Left(queue_id)) => go_to(&format!("/queues/{queue_id}?notice=already-routed")),
        Some(Place::InQueue(document)) => go_to(&format!("/documents/{}", document.id)),
        None => message(StatusCode::NOT_FOUND, page, "document-not-found"),
    }
}

/// The page of a discard, for a person who worked on an older state of the document.
pub fn outdated(discard_id: &str) -> Response {
    go_to(&format!("/discards/{discard_id}?notice=outdated"))
}

fn busy(document_id: &str) -> Response {
    go_to(&format!("/documents/{document_id}?notice=discard-busy"))
}

fn may_discard(person: &PersonActor, queue_id: &str) -> bool {
    auth::may(person.actor(), Action::Discard, Scope::Queue(queue_id))
}

/// Shows what a discard would do, and changes nothing.
pub async fn ask(
    language: Language,
    person: PersonActor,
    State(server): State<Server>,
    Extension(context): Extension<Arc<Context>>,
    Path(id): Path<String>,
) -> Result<Response, Failure> {
    let page = Page::new(language, context);
    blocking(language, move || {
        let document = match server.store.find_document(&id)? {
            Some(Place::InQueue(document)) => document,
            place => return Ok(elsewhere(page, place)),
        };
        if !may_discard(&person, &document.queue_id) {
            return Ok(StatusCode::FORBIDDEN.into_response());
        }
        let is_chosen = document.routing || server.desk.ticket(&id).is_some();
        if is_chosen || server.desk.is_reserved(&id) {
            return Ok(busy(&id));
        }
        let (asked, uncertain) = match server.desk.survey_discard(&id)? {
            Ok((survey, uncertain)) => (Ok(survey), uncertain),
            Err(why) => {
                let refusal = take_back::refused(&page, Demand::Discard, &why);
                (Err(refusal), Vec::new())
            }
        };
        let question = show_question(page, &document, asked, &uncertain, false);
        Ok::<_, Error>(question)
    })
    .await
}

/// Discards a document for a person who confirmed it, and leads to the next one.
pub async fn confirm(
    language: Language,
    person: PersonActor,
    State(server): State<Server>,
    Extension(context): Extension<Arc<Context>>,
    Path(id): Path<String>,
    Form(fields): Form<Vec<(String, String)>>,
) -> Result<Response, Failure> {
    let page = Page::new(language, context);
    let Answer {
        is_confirmed,
        choices,
        announced,
        unconfirmed,
    } = Answer::read(fields);
    blocking(language, move || {
        let document = match server.store.find_document(&id)? {
            Some(Place::InQueue(document)) => document,
            place => return Ok(elsewhere(page, place)),
        };
        if !may_discard(&person, &document.queue_id) {
            return Ok(StatusCode::FORBIDDEN.into_response());
        }
        if !is_confirmed {
            return Ok(go_to(&format!("/documents/{id}/discard")));
        }
        let answer =
            server
                .desk
                .discard_document(&id, &choices, &announced, &unconfirmed, &person)?;
        let (asked, is_asked_again) = match answer {
            DiscardAnswer::Discarded(discard_id) => {
                let told = format!("discarded={discard_id}");
                return Ok(go_to(&match go_on(&server, &id, person.actor(), &told)? {
                    // Without a usable configuration, an empty queue has no page.
                    (GoOn::Queue(_), _) if page.context.is_invalid() => {
                        format!("/discards/{discard_id}")
                    }
                    (_, address) => address,
                }));
            }
            DiscardAnswer::Busy => return Ok(busy(&id)),
            DiscardAnswer::OutOfDate => {
                return Ok(elsewhere(page, server.store.find_document(&id)?));
            }
            DiscardAnswer::Undecided(survey) => (Ok(survey), true),
            DiscardAnswer::Refused(why) => {
                (Err(take_back::refused(&page, Demand::Discard, &why)), false)
            }
            DiscardAnswer::RemovalFailed(spot) => {
                let destination = [("destination", page.spot(&spot))];
                let refusal = Refusal {
                    text: language.text_with("discard-removal-failed", destination),
                    reasons: Vec::new(),
                };
                (Err(refusal), false)
            }
        };
        Ok::<_, Error>(show_question(page, &document, asked, &[], is_asked_again))
    })
    .await
}

/// `uncertain` has the steps whose copy may have arrived.
fn show_question(
    page: Page,
    document: &Document,
    asked: Result<Survey, Refusal>,
    uncertain: &[Step],
    is_asked_again: bool,
) -> Response {
    let language = page.language;
    let has_copies = asked.as_ref().is_ok_and(|copies| !copies.is_empty());
    let retention = page.context.config().and_then(Config::retention);
    let mut prompts = vec![
        language.text("discard-prompt"),
        match retention {
            Some(retention) => {
                language.text_with("discard-kept-days", [("days", retention.originals)])
            }
            None => language.text("discard-kept"),
        },
    ];
    let mut unconfirmed = Vec::new();
    for step in uncertain {
        let destination = [("destination", page.spot(&step.spot()))];
        // A chosen folder may be gone for good: the person says whether to go on.
        let key = if step.chosen.is_some() {
            unconfirmed.push(step.id.clone());
            "discard-copy-unconfirmed"
        } else {
            "discard-copy-uncertain"
        };
        prompts.push(language.text_with(key, destination));
    }
    if has_copies {
        prompts.push(language.text("discard-copies"));
    }
    let words = Words {
        title: language.text("discard-title"),
        prompts,
        unconfirmed,
        tells_of_copies: has_copies,
        confirm: language.text("discard-confirm"),
    };
    let back = format!("/documents/{}", document.id);
    let subject = Subject {
        address: format!("{back}/discard"),
        back,
        file: &document.original_name,
    };
    let demand = Demand::Discard;
    take_back::show(page, demand, subject, words, asked, is_asked_again)
}

#[derive(Template)]
#[template(path = "discard.html")]
struct DiscardPage {
    page: Page,
    id: String,
    document_id: String,
    file: String,
    /// Why a demand changed nothing, when the document is in another state by now.
    notice: Option<String>,
    /// Why the document was not returned.
    refusal: Option<Refusal>,
    /// Who discarded it and when, and what became of its copies.
    banner: Option<Banner>,
    /// Who returned it, and when.
    returned: Option<String>,
    original: Option<Keeping>,
    can_return: bool,
}

#[derive(Deserialize)]
pub struct ShowQuery {
    notice: Option<String>,
}

/// The discard of this id, when the person may know of it.
pub fn find(server: &Server, page: &Page, id: &str) -> Result<Option<Discard>, Error> {
    let discard = server.store.discard(id)?;
    Ok(discard.filter(|discard| page.may_see(&discard.queue_id)))
}

pub async fn show(
    language: Language,
    State(server): State<Server>,
    Extension(context): Extension<Arc<Context>>,
    Path(id): Path<String>,
    Query(ShowQuery { notice }): Query<ShowQuery>,
) -> Result<Response, Failure> {
    let page = Page::new(language, context);
    let notice = match notice.as_deref() {
        Some("outdated") => Some(language.text("discard-outdated")),
        Some("busy") => Some(language.text("discard-return-busy")),
        Some("expired") => Some(language.text("discard-return-expired")),
        _ => None,
    };
    blocking(language, move || {
        Ok::<_, Error>(match find(&server, &page, &id)? {
            Some(discard) => show_discard(&server, page, discard, notice, None)?,
            None => message(StatusCode::NOT_FOUND, page, "discard-not-found"),
        })
    })
    .await
}

fn show_discard(
    server: &Server,
    page: Page,
    discard: Discard,
    notice: Option<String>,
    refusal: Option<Refusal>,
) -> Result<Response, Error> {
    let language = page.language;
    let copies = server.store.discard_outcomes(&discard.id)?;
    let args = [
        ("file", words::short_name(&discard.document_name)),
        ("time", words::time(language, &discard.discarded_at)),
        ("actor", discard.actor_id.clone()),
    ];
    let text = language.text_with("discard-told", args);
    let banner = Banner::neutral(text).with_outcomes(&page, &copies, Demand::Discard);
    let returned = discard.returned.as_ref().map(|returned| {
        let time = ("time", words::time(language, &returned.at));
        let actor = ("actor", returned.actor_id.clone());
        language.text_with("discard-returned", [time, actor])
    });
    let original = Keeping::of(server, &page, &discard.document_id, &discard.queue_id)?;
    let has_expired = original
        .as_ref()
        .is_some_and(|original| original.has_expired);
    let view = DiscardPage {
        file: quote(&discard.document_name),
        notice,
        refusal,
        banner: Some(banner),
        returned,
        can_return: !has_expired && page.may(Action::Discard, &discard.queue_id),
        original,
        id: discard.id,
        document_id: discard.document_id,
        page,
    };
    Ok(render(StatusCode::OK, &view))
}

/// Returns a discarded document to its queue. It can be discarded again, so nothing asks
/// for a confirmation.
pub async fn take_back(
    language: Language,
    person: PersonActor,
    State(server): State<Server>,
    Extension(context): Extension<Arc<Context>>,
    Path(id): Path<String>,
) -> Result<Response, Failure> {
    let page = Page::new(language, context);
    blocking(language, move || {
        let Some(discard) = find(&server, &page, &id)? else {
            return Ok(message(StatusCode::NOT_FOUND, page, "discard-not-found"));
        };
        if !may_discard(&person, &discard.queue_id) {
            return Ok(StatusCode::FORBIDDEN.into_response());
        }
        Ok::<_, Error>(match server.desk.return_document(&id, &person)? {
            ReturnAnswer::Returned => {
                let document_id = discard.document_id;
                go_to(&format!("/documents/{document_id}?notice=returned"))
            }
            ReturnAnswer::OutOfDate => outdated(&id),
            ReturnAnswer::Expired => go_to(&format!("/discards/{id}?notice=expired")),
            ReturnAnswer::Busy => go_to(&format!("/discards/{id}?notice=busy")),
            ReturnAnswer::Refused(why) => {
                let refusal = take_back::refused(&page, Demand::Return, &why);
                show_discard(&server, page, discard, None, Some(refusal))?
            }
        })
    })
    .await
}
