//! The queue view: one document with its preview, beside the entries of its queue.

use std::sync::Arc;

use askama::Template;
use axum::Extension;
use axum::extract::{Path, Query, State};
use axum::http::header::VARY;
use axum::http::{HeaderMap, HeaderValue, StatusCode};
use axum::response::{IntoResponse, Redirect, Response};
use jiff::Timestamp;
use serde::Deserialize;

use super::file::{self, Preview};
use super::page::{Context, Failure, Page, blocking, message, render};
use super::{Server, words};
use crate::auth::{self, Action, PersonActor, Scope};
use crate::config::quote;
use crate::i18n::{FluentValue, Language};
use crate::store::{Document, Duplicate, Error, Hold, Place};

#[derive(Template)]
#[template(path = "queue.html")]
struct QueuePage {
    page: Page,
    queue_id: String,
    label: String,
    empty: String,
    shown: Option<Shown>,
    entries: Vec<EntryButton>,
}

fn empty(page: &Page, queue: &str) -> String {
    page.language.text_with("queue-empty", [("queue", queue)])
}

/// The document on the page.
struct Shown {
    id: String,
    /// "3 documents · oldest waiting 2 days".
    waiting: String,
    all_documents: String,
    name: String,
    short_name: String,
    taken: String,
    preview: Option<Preview>,
    is_readable: bool,
    condition: Option<Condition>,
}

/// Why a document waits for a person, beyond its turn.
struct Condition {
    title: String,
    text: String,
    /// The earlier document, when its page still exists.
    earlier_id: Option<String>,
}

struct EntryButton {
    label: String,
    description: String,
}

#[derive(Template)]
#[template(path = "documents.html")]
struct DocumentsPage {
    page: Page,
    title: String,
    empty: String,
    documents: Vec<DocumentRow>,
}

/// The same list, for the panel of the queue view.
#[derive(Template)]
#[template(path = "document_list.html")]
struct DocumentList {
    documents: Vec<DocumentRow>,
}

struct DocumentRow {
    id: String,
    name: String,
    short_name: String,
    taken: String,
    condition: Option<String>,
    is_current: bool,
}

/// The queue view on the oldest document that nobody else holds.
pub async fn show(
    language: Language,
    person: PersonActor,
    State(server): State<Server>,
    Extension(context): Extension<Arc<Context>>,
    Path(queue_id): Path<String>,
) -> Result<Response, Failure> {
    let page = Page::new(language, context);
    if page.context.queue(&queue_id).is_none() {
        return Ok(message(StatusCode::NOT_FOUND, page, "queue-not-found"));
    }
    // Opening a document claims it.
    if !auth::may(person.actor(), Action::Triage, Scope::Queue(&queue_id)) {
        return Ok(StatusCode::FORBIDDEN.into_response());
    }
    blocking(language, move || {
        let document = server.store.open_oldest(&queue_id, person.actor())?;
        Ok::<_, Error>(queue_page(&server, page, queue_id, document))
    })
    .await
}

/// The queue view on one document.
pub async fn show_document(
    language: Language,
    person: PersonActor,
    State(server): State<Server>,
    Extension(context): Extension<Arc<Context>>,
    Path(id): Path<String>,
) -> Result<Response, Failure> {
    let page = Page::new(language, context);
    blocking(language, move || {
        Ok::<_, Error>(match server.store.find_document(&id)? {
            Some(Place::InQueue(document)) => {
                // Opening a document claims it.
                if !auth::may(
                    person.actor(),
                    Action::Triage,
                    Scope::Queue(&document.queue_id),
                ) {
                    return Ok(StatusCode::FORBIDDEN.into_response());
                }
                server.store.claim(&document.id, person.actor())?;
                queue_page(&server, page, document.queue_id.clone(), Some(document))
            }
            Some(Place::Left(queue_id)) if page.context.queue(&queue_id).is_some() => {
                Redirect::to(&format!("/queues/{queue_id}")).into_response()
            }
            _ => message(StatusCode::NOT_FOUND, page, "document-not-found"),
        })
    })
    .await
}

fn queue_page(
    server: &Server,
    mut page: Page,
    queue_id: String,
    document: Option<Document>,
) -> Response {
    page.queue_id = Some(queue_id.clone());
    let context = &page.context;
    let label = context
        .queue(&queue_id)
        .map_or(&queue_id, |queue| &queue.label)
        .clone();
    let entries = context.config().map_or_else(Vec::new, |config| {
        let offered = config
            .entries
            .iter()
            .filter(|entry| entry.queue == queue_id);
        offered
            .map(|entry| EntryButton {
                label: entry.label.clone(),
                description: entry.description.clone(),
            })
            .collect()
    });
    let shown = document.map(|document| shown(server, &page, &document));
    let view = QueuePage {
        empty: empty(&page, &label),
        page,
        queue_id,
        label,
        shown,
        entries,
    };
    render(StatusCode::OK, &view)
}

fn shown(server: &Server, page: &Page, document: &Document) -> Shown {
    let Page {
        language, context, ..
    } = page;
    let waiting = context
        .queue(&document.queue_id)
        .map(|queue| &queue.waiting);
    // At least this one: it may have come after the count.
    let count = waiting.map_or(1, |waiting| waiting.count.max(1));
    let oldest = waiting
        .and_then(|waiting| waiting.oldest)
        .or_else(|| document.taken_at.parse().ok())
        .unwrap_or_else(Timestamp::now);
    let age = words::age(*language, oldest, Timestamp::now());
    let input = context
        .config()
        .and_then(|config| {
            let input = config
                .inputs
                .iter()
                .find(|input| input.id == document.input_id)?;
            input.label.clone()
        })
        .unwrap_or_else(|| document.input_id.clone());
    Shown {
        id: document.id.clone(),
        waiting: language.text_with(
            "queue-count-oldest",
            [("count", FluentValue::from(count)), ("age", age.into())],
        ),
        all_documents: language.text_with("queue-all-documents", [("count", count)]),
        name: quote(&document.original_name),
        short_name: words::short_name(&document.original_name),
        taken: language.text_with(
            "queue-document-taken",
            [
                ("time", words::time(*language, &document.taken_at)),
                ("size", words::size(*language, document.size)),
                ("input", input),
            ],
        ),
        preview: file::preview(&document.original_name),
        is_readable: file::is_readable(&server.store, document),
        condition: document.hold.as_ref().map(|hold| condition(page, hold)),
    }
}

/// What the panel and the badges say.
fn condition(page: &Page, hold: &Hold) -> Condition {
    let language = page.language;
    match hold {
        Hold::Duplicate(duplicate) => duplicate_condition(page, duplicate),
        Hold::Restored { snapshot_at } => Condition {
            title: language.text("document-held-restore-title"),
            text: language.text_with(
                "document-held-restore",
                [("time", words::time(language, snapshot_at))],
            ),
            earlier_id: None,
        },
    }
}

/// The earlier document is named only while it waits in a queue that the person may see.
fn duplicate_condition(page: &Page, duplicate: &Duplicate) -> Condition {
    let language = page.language;
    let queue = duplicate
        .earlier_queue_id
        .as_ref()
        .and_then(|id| page.context.queue(id));
    match queue {
        Some(queue) => Condition {
            title: language.text("document-held-duplicate-queued-title"),
            text: language.text_with(
                "document-held-duplicate-queued",
                [
                    ("queue", queue.label.clone()),
                    ("file", words::short_name(&duplicate.earlier_name)),
                ],
            ),
            earlier_id: Some(duplicate.earlier_id.clone()),
        },
        None => Condition {
            title: language.text("document-held-duplicate-taken-title"),
            text: language.text("document-held-duplicate-taken"),
            earlier_id: None,
        },
    }
}

#[derive(Deserialize)]
pub struct ListQuery {
    /// The document on the page that shows the list.
    current: Option<String>,
}

/// The list of the documents of a queue: a fragment for htmx, or a page.
pub async fn list(
    language: Language,
    State(server): State<Server>,
    Extension(context): Extension<Arc<Context>>,
    Path(queue_id): Path<String>,
    Query(ListQuery { current }): Query<ListQuery>,
    headers: HeaderMap,
) -> Result<Response, Failure> {
    let mut page = Page::new(language, context);
    let Some(queue) = page.context.queue(&queue_id) else {
        return Ok(message(StatusCode::NOT_FOUND, page, "queue-not-found"));
    };
    let title = queue.label.clone();
    let documents = {
        let (store, queue_id) = (server.store, queue_id.clone());
        blocking(language, move || store.documents(&queue_id)).await?
    };
    let documents = documents
        .into_iter()
        .map(|document| DocumentRow {
            name: quote(&document.original_name),
            short_name: words::short_name(&document.original_name),
            taken: words::time(language, &document.taken_at),
            condition: document
                .hold
                .as_ref()
                .map(|hold| condition(&page, hold).title),
            is_current: current.as_ref() == Some(&document.id),
            id: document.id,
        })
        .collect();
    let mut response = if headers.contains_key("hx-request") {
        render(StatusCode::OK, &DocumentList { documents })
    } else {
        page.queue_id = Some(queue_id);
        render(
            StatusCode::OK,
            &DocumentsPage {
                empty: empty(&page, &title),
                page,
                title,
                documents,
            },
        )
    };
    let headers = response.headers_mut();
    headers.append(VARY, HeaderValue::from_static("HX-Request"));
    Ok(response)
}

/// Keeps the claim of a page that stays open.
pub async fn claim(
    language: Language,
    person: PersonActor,
    State(server): State<Server>,
    Path(id): Path<String>,
) -> Result<StatusCode, Failure> {
    blocking(language, move || {
        let actor = person.actor();
        Ok::<_, Error>(match server.store.find_document(&id)? {
            Some(Place::InQueue(document)) => {
                if !auth::may(actor, Action::Triage, Scope::Queue(&document.queue_id)) {
                    StatusCode::FORBIDDEN
                } else if server.store.claim(&document.id, actor)? {
                    StatusCode::NO_CONTENT
                } else {
                    StatusCode::CONFLICT
                }
            }
            _ => StatusCode::NOT_FOUND,
        })
    })
    .await
}

/// Releases the claim, and leads to the next document.
pub async fn skip(
    language: Language,
    person: PersonActor,
    State(server): State<Server>,
    Extension(context): Extension<Arc<Context>>,
    Path(id): Path<String>,
) -> Result<Response, Failure> {
    let page = Page::new(language, context);
    blocking(language, move || {
        let actor = person.actor();
        let next = match server.store.find_document(&id)? {
            Some(Place::InQueue(document)) => {
                if !auth::may(actor, Action::Triage, Scope::Queue(&document.queue_id)) {
                    return Ok(StatusCode::FORBIDDEN.into_response());
                }
                match server.store.skip(&document, actor)? {
                    Some(next) => format!("/documents/{next}"),
                    None => format!("/queues/{}", document.queue_id),
                }
            }
            Some(Place::Left(queue_id)) => format!("/queues/{queue_id}"),
            None => return Ok(message(StatusCode::NOT_FOUND, page, "document-not-found")),
        };
        Ok::<_, Error>(Redirect::to(&next).into_response())
    })
    .await
}
