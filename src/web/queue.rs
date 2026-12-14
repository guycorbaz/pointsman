//! The queue view: one document with its preview, beside the entries of its queue.

use std::sync::Arc;

use askama::Template;
use axum::extract::{Path, Query, State};
use axum::http::header::{LOCATION, VARY};
use axum::http::{HeaderMap, HeaderName, HeaderValue, StatusCode};
use axum::response::{IntoResponse, Redirect, Response};
use axum::{Extension, Form};
use jiff::Timestamp;
use serde::Deserialize;

use super::banner::Banner;
use super::condition::{self, Condition, Confirmation, Link};
use super::discard;
use super::file::{self, Preview};
use super::folders::{Offer, OpenEntry};
use super::moves::{self, Back};
use super::page::{Context, Failure, Page, blocking, message, render};
use super::{Server, routing, words};
use crate::auth::{self, Action, Actor, PersonActor, Scope};
use crate::config::{Config, Entry, quote};
use crate::i18n::{FluentValue, Language};
use crate::store::{
    CopyState, Delivered, Document, Error, FolderChoice, GoOn, Place, Routing, RoutingState, spots,
};

#[derive(Template)]
#[template(path = "queue.html")]
struct QueuePage {
    page: Page,
    queue_id: String,
    label: String,
    empty: String,
    empty_hint: String,
    shown: Option<Shown>,
    entries: Vec<EntryButton>,
    /// Whether one of them opens a queue.
    opens_queues: bool,
    banner: Option<Banner>,
    /// How the routing that the address names ended, while the banner tells of another.
    ended: Option<Banner>,
    /// The query that keeps the banner when an empty queue asks again.
    query: String,
}

fn empty(page: &Page, queue: &str) -> String {
    page.language.text_with("queue-empty", [("queue", queue)])
}

/// How documents come to an empty queue.
fn empty_hint(page: &Page, queue_id: &str) -> String {
    let config = page.context.config();
    let has_input = |config: &Config| config.inputs.iter().any(|input| input.queue == queue_id);
    let is_opened = |config: &Config| {
        let mut entries = config.entries.iter();
        entries.any(|entry| entry.opens.as_deref() == Some(queue_id))
    };
    page.language.text(if config.is_none_or(has_input) {
        "queue-empty-hint"
    } else if config.is_some_and(is_opened) {
        "queue-empty-hint-opened"
    } else {
        "queue-empty-hint-closed"
    })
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
    /// How its last routing ended, unless the banner tells.
    last_outcome: Option<String>,
    conditions: Vec<Condition>,
    confirmation: Option<Confirmation>,
    /// Its entry is chosen: no other one can be.
    is_chosen: bool,
    can_discard: bool,
    back: Option<Back>,
    /// The id of its last routing, or nothing.
    last_routing: String,
}

struct EntryButton {
    id: String,
    label: String,
    description: String,
    /// How many copies are missing, when some count as delivered.
    remaining: Option<String>,
    /// What the page says while the routing runs.
    running: String,
    /// That it opens another queue, and which.
    opens: Option<String>,
    /// Whether it asks for a folder: then no button of its own sends it.
    asks_folder: bool,
    /// The address that shows its folders, or hides them, when there are other entries.
    toggle: Option<String>,
    /// Its folders, when they are shown.
    folders: Option<OpenEntry>,
}

/// What the address of the page asks for besides the document.
#[derive(Default, Deserialize)]
pub struct View {
    /// The routing whose outcome to tell.
    routing: Option<String>,
    /// The entry whose choice needs a confirmation.
    entry: Option<String>,
    /// The folder of that choice, and what the page said of its place.
    folder: Option<String>,
    into: Option<String>,
    /// The entry whose folders to show.
    choose: Option<String>,
    /// The search among them.
    q: Option<String>,
    /// The copy whose removal to tell.
    copy: Option<String>,
    /// The discard to tell.
    discarded: Option<String>,
    notice: Option<String>,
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
    badges: Vec<String>,
    is_current: bool,
}

/// The queue view on the oldest document that nobody else holds.
pub async fn show(
    language: Language,
    person: PersonActor,
    State(server): State<Server>,
    Extension(context): Extension<Arc<Context>>,
    Path(queue_id): Path<String>,
    Query(view): Query<View>,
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
        let document = match server.store.open_oldest(&queue_id, person.actor())? {
            Some(document) => Some(document),
            // One that is being routed still is in the queue.
            None => {
                let documents = server.store.documents(&queue_id)?;
                let mut documents = documents.into_iter();
                documents.find(|document| is_chosen(&server, document))
            }
        };
        queue_page(&server, page, queue_id, document, &view)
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
    Query(view): Query<View>,
    headers: HeaderMap,
) -> Result<Response, Failure> {
    let page = Page::new(language, context);
    let is_part = asks_for_a_part(&headers);
    // It had the document on the screen, so it learns why another one takes its place.
    let is_stale = is_part || view.choose.is_some();
    blocking(language, move || {
        let shown = match server.store.find_document(&id)? {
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
                let queue_id = document.queue_id.clone();
                queue_page(&server, page, queue_id, Some(document), &view)?
            }
            place @ Some(Place::Discarded { .. }) if is_stale => discard::elsewhere(page, place),
            Some(Place::Discarded { discard_id, .. }) => {
                Redirect::to(&format!("/discards/{discard_id}")).into_response()
            }
            // A page without scripts asks for the same address until its routing ends.
            Some(Place::Left(_)) if let Some(routing) = own_routing(&server, &id, &view)? => {
                Redirect::to(&routing::after(&server, &routing, &id, person.actor())?)
                    .into_response()
            }
            place @ Some(Place::Left(_)) if is_stale => discard::elsewhere(page, place),
            Some(Place::Left(queue_id)) if page.context.queue(&queue_id).is_some() => {
                let queue = page.context.queue(&queue_id);
                let address = if queue.is_some_and(|queue| queue.waiting.count > 0) {
                    format!("/queues/{queue_id}")
                } else {
                    // As after its routing, which htmx shows under this address.
                    go_on(&server, &id, person.actor(), "")?.1
                };
                Redirect::to(&address).into_response()
            }
            _ => message(StatusCode::NOT_FOUND, page, "document-not-found"),
        };
        Ok::<_, Error>(if is_part { as_whole_page(shown) } else { shown })
    })
    .await
}

/// Whether htmx asks, which may put the answer in a part of the page.
pub fn asks_for_a_part(headers: &HeaderMap) -> bool {
    headers.contains_key("hx-request")
}

/// Makes htmx leave the page for the address of a redirect. It would follow the redirect by
/// itself, and put a part of that page, with another document, in the page of this one.
pub fn as_whole_page(answer: Response) -> Response {
    match answer.headers().get(LOCATION) {
        Some(address) if answer.status().is_redirection() => {
            let name = HeaderName::from_static("hx-redirect");
            (StatusCode::OK, [(name, address.clone())]).into_response()
        }
        _ => answer,
    }
}

/// The entries of a queue that a person may choose, in the order of the configuration.
pub fn offered<'p>(page: &'p Page, queue_id: &str) -> Vec<&'p Entry> {
    let config = page.context.config().into_iter();
    let entries = config.flat_map(|config| &config.entries);
    let entries = entries.filter(|entry| {
        let opens = entry.opens.as_ref();
        entry.queue == queue_id && opens.is_none_or(|queue| page.may(Action::Move, queue))
    });
    entries.collect()
}

/// The routing that the address names, when it is one of this document.
fn own_routing(server: &Server, document_id: &str, view: &View) -> Result<Option<String>, Error> {
    let Some(id) = &view.routing else {
        return Ok(None);
    };
    let routed = match server.desk.ticket_of(id) {
        Some(ticket) => Some(ticket.document_id),
        None => {
            let detail = server.store.routing(id)?;
            detail.map(|detail| detail.routing.document_id)
        }
    };
    Ok(routed
        .is_some_and(|routed| routed == document_id)
        .then(|| id.clone()))
}

/// The address to go on with after a document that was routed or discarded, with what it
/// tells there.
pub fn go_on(
    server: &Server,
    document_id: &str,
    actor: &Actor,
    told: &str,
) -> Result<(GoOn, String), Error> {
    // The configuration may have changed while a routing ran.
    let active = server.store.active()?;
    let config = active
        .as_ref()
        .and_then(|active| active.config.as_ref().ok());
    let is_usable = |id: &str| {
        config.is_some_and(|config| config.queues.iter().any(|queue| queue.id == id))
            && auth::may(actor, Action::Triage, Scope::Queue(id))
    };
    let next = server.store.go_on_after(document_id, actor, is_usable)?;
    let mut address = match &next {
        GoOn::Document(id) => format!("/documents/{id}"),
        GoOn::Queue(id) => format!("/queues/{id}"),
    };
    if !told.is_empty() {
        address += &format!("?{told}");
    }
    Ok((next, address))
}

/// Whether an entry is chosen for a document and its routing is not over.
fn is_chosen(server: &Server, document: &Document) -> bool {
    document.routing || server.desk.ticket(&document.id).is_some()
}

fn queue_page(
    server: &Server,
    mut page: Page,
    queue_id: String,
    document: Option<Document>,
    view: &View,
) -> Result<Response, Error> {
    page.queue_id = Some(queue_id.clone());
    let label = page
        .context
        .queue(&queue_id)
        .map_or(&queue_id, |queue| &queue.label)
        .clone();
    let (mut shown_document, mut entries, mut banner) = (None, Vec::new(), None);
    if let Some(document) = &document {
        let copies = server.store.copies(&document.id)?;
        banner = told(server, &page, view, Some((document, &copies)))?;
        // Where the document went does not tell how its last routing ended.
        let is_moved = matches!(view.notice.as_deref(), Some("moved" | "sent-back"));
        let is_told = banner.is_some() && !is_moved;
        let offered = offered(&page, &queue_id);
        let confirmed = offered
            .iter()
            .copied()
            .find(|entry| view.entry.as_ref() == Some(&entry.id) && entry.opens.is_none());
        let mut shown = shown(server, &page, document, &copies, is_told)?;
        let choice = view.folder.clone().zip(view.into.clone());
        let choice = choice.map(|(name, into)| FolderChoice { name, into });
        if let Some(entry) = confirmed
            && !shown.is_chosen
            && let asks = page
                .context
                .config()
                .and_then(|config| Offer::of(config, entry))
            && asks.is_some() == choice.is_some()
        {
            let asked = (entry, choice);
            shown.confirmation = condition::confirmation(server, &page, document, &copies, asked)?;
        }
        let is_only = offered.len() == 1;
        for entry in offered {
            let mut button = entry_button(&page, document, &copies, entry);
            let config = page.context.config();
            if let Some(offer) = config.and_then(|config| Offer::of(config, entry)) {
                let is_asked = view.choose.as_ref() == Some(&entry.id);
                let address = format!("/documents/{}", document.id);
                let choose = format!("{address}?choose={}", entry.id);
                button.asks_folder = true;
                button.toggle = (!is_only).then_some(if is_asked { address } else { choose });
                // Only then is the disk read.
                if !shown.is_chosen && (is_asked || is_only) {
                    let search = view.q.as_deref().filter(|_| is_asked).unwrap_or_default();
                    let document = (document, copies.as_slice());
                    let folders = OpenEntry::read(server, &page, document, offer, search)?;
                    button.folders = Some(folders);
                }
            }
            entries.push(button);
        }
        shown_document = Some(shown);
    } else if view.routing.is_some() || view.discarded.is_some() || view.notice.is_some() {
        banner = told(server, &page, view, None)?;
    }
    let ended = match (&view.routing, &banner) {
        (Some(asked), Some(banner)) if banner.routing_id.as_ref() != Some(asked) => {
            Banner::of(server, &page, asked, None)?.filter(|ended| !ended.is_pending())
        }
        _ => None,
    };
    let query = match (&view.routing, &view.discarded, &banner) {
        (Some(routing), _, Some(_)) => format!("?routing={routing}"),
        (None, Some(discard), Some(_)) => format!("?discarded={discard}"),
        _ => String::new(),
    };
    let view = QueuePage {
        empty: empty(&page, &label),
        empty_hint: empty_hint(&page, &queue_id),
        page,
        queue_id,
        label,
        shown: shown_document,
        opens_queues: entries.iter().any(|entry| entry.opens.is_some()),
        entries,
        banner,
        ended,
        query,
    };
    Ok(render(StatusCode::OK, &view))
}

/// What the page says above the document: the routing of this document while it is not
/// over, or what the address asks for.
fn told(
    server: &Server,
    page: &Page,
    view: &View,
    shown: Option<(&Document, &[Delivered])>,
) -> Result<Option<Banner>, Error> {
    let language = page.language;
    if let Some((document, _)) = shown {
        let chosen = match server.desk.ticket(&document.id) {
            Some(ticket) => Some(ticket.routing_id),
            None if document.routing => {
                let last = server.store.last_routing(&document.id)?;
                last.map(|last| last.id)
            }
            None => None,
        };
        if let Some(id) = chosen {
            return Banner::of(server, page, &id, Some(&document.id));
        }
    }
    if let Some(id) = &view.routing {
        let waiting = shown.map(|(document, _)| document.id.as_str());
        return Banner::of(server, page, id, waiting);
    }
    if let Some((_, copies)) = shown
        && let Some(copy) = copies
            .iter()
            .find(|copy| view.copy.as_ref() == Some(&copy.id))
    {
        return Ok(Some(removal_banner(page, copy)));
    }
    if let Some(id) = &view.discarded {
        let discard = discard::find(server, page, id)?;
        // Once it is returned, there is nothing to take back.
        let discard = discard.filter(|discard| discard.returned.is_none());
        return Ok(discard.map(|discard| {
            let file = [("file", words::short_name(&discard.document_name))];
            Banner {
                link: Some(Link {
                    address: format!("/discards/{id}"),
                    text: language.text("discard-done-link"),
                }),
                ..Banner::neutral(language.text_with("discard-done", file))
            }
        }));
    }
    let danger = |key| Some(Banner::danger(language.text(key)));
    Ok(match view.notice.as_deref() {
        Some("already-routed") => Some(Banner::neutral(language.text("routing-already-routed"))),
        Some("config-invalid") => danger("routing-refused-config-invalid"),
        Some("entry-gone") => danger("routing-refused-entry-gone"),
        Some("hold-unconfirmed") => danger("routing-refused-hold-unconfirmed"),
        Some("copy-undecided") => danger("routing-refused-copy-undecided"),
        Some("folder-undecided") => danger("routing-refused-folder-undecided"),
        Some("returned") if shown.is_some() => Some(Banner::neutral(language.text("discard-back"))),
        Some("discard-busy") => danger("discard-busy"),
        Some("moved") => shown.map(|shown| now_in(page, shown.0, "move-done")),
        Some("sent-back") => shown.map(|shown| now_in(page, shown.0, "move-sent-back")),
        Some("move-outdated") => Some(Banner::neutral(language.text("move-outdated"))),
        Some("move-busy") => danger("move-busy"),
        Some("move-claimed") => danger("move-claimed"),
        Some("move-config-invalid") => danger("move-config-invalid"),
        Some("copy-busy") => danger("routing-copy-busy"),
        Some("copy-shared") => danger("routing-copy-shared"),
        Some("copy-unchecked") => danger("routing-copy-unchecked"),
        _ => None,
    })
}

/// Says in which queue a document is after a person moved it.
fn now_in(page: &Page, document: &Document, key: &str) -> Banner {
    let queue = page.context.queue(&document.queue_id);
    let label = queue.map_or(&document.queue_id, |queue| &queue.label);
    Banner::neutral(page.language.text_with(key, [("queue", label.as_str())]))
}

/// What became of a copy that a person wanted removed.
fn removal_banner(page: &Page, copy: &Delivered) -> Banner {
    let args = [
        ("destination", page.spot(&copy.spot())),
        ("file", words::short_name(&copy.final_name)),
        ("consumer", copy.consumer.clone()),
        // Until users exist, the one who looks is the one who acted.
        ("actor", PersonActor::local().actor().id().to_owned()),
    ];
    let key = match copy.state {
        CopyState::Removed => "routing-copy-removed-by-person",
        CopyState::Gone => "routing-failed-copy-left-missing",
        CopyState::Changed => "routing-failed-copy-left-changed",
        _ if copy.already_present => "routing-copy-not-ours",
        _ => {
            let text = page.language.text_with("routing-copy-not-removed", args);
            return Banner::danger(text);
        }
    };
    Banner::neutral(page.language.text_with(key, args))
}

fn entry_button(
    page: &Page,
    document: &Document,
    copies: &[Delivered],
    entry: &Entry,
) -> EntryButton {
    let language = page.language;
    let remaining = if document.partly_delivered || document.undone {
        let config = page.context.config();
        config.and_then(|config| condition::missing_copies(copies, &spots(config, entry, None)))
    } else {
        None
    };
    let opens = entry.opens.as_ref().map(|id| {
        let queue = page.context.queue(id);
        let label = queue.map_or(id, |queue| &queue.label);
        language.text_with("move-entry-opens", [("queue", label.as_str())])
    });
    EntryButton {
        opens,
        id: entry.id.clone(),
        label: entry.label.clone(),
        description: entry.description.clone(),
        remaining: remaining
            .map(|count| language.text_with("document-partial-same-entry", [("count", count)])),
        running: condition::running(page, document, entry, None),
        asks_folder: false,
        toggle: None,
        folders: None,
    }
}

/// "Last routing refused at …", for the header of a document and the list of incidents.
pub fn last_outcome(page: &Page, last: &Routing) -> Option<String> {
    let language = page.language;
    let time = ("time", words::time(language, &last.started_at));
    let code = Banner::key(last.reason.as_deref().unwrap_or("io_error"));
    let reason = |kind| language.text(&format!("routing-{kind}-{code}.short"));
    let destination = last.reason_spot.as_ref();
    let destination = destination.map(|spot| ("destination", page.spot(spot)));
    Some(match (last.state, destination) {
        (RoutingState::Refused, Some(destination)) => language.text_with(
            "document-last-refused",
            [time, destination, ("reason", reason("refused"))],
        ),
        (RoutingState::Failed, Some(destination)) => language.text_with(
            "document-last-failed",
            [time, destination, ("reason", reason("failed"))],
        ),
        (RoutingState::Failed, None) => language.text_with(
            "document-last-failed-no-destination",
            [time, ("reason", reason("failed"))],
        ),
        (RoutingState::Incomplete, _) => language.text_with("document-last-incomplete", [time]),
        (RoutingState::Undone, _) => language.text_with("document-last-undone", [time]),
        _ => return None,
    })
}

fn shown(
    server: &Server,
    page: &Page,
    document: &Document,
    copies: &[Delivered],
    is_told: bool,
) -> Result<Shown, Error> {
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
    let last = server.store.last_routing(&document.id)?;
    Ok(Shown {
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
        is_readable: file::is_readable(&server.store, &document.id, document.size),
        last_outcome: last
            .as_ref()
            // With copies left, its condition tells of the undo.
            .filter(|last| !(is_told || document.undone && last.state == RoutingState::Undone))
            .and_then(|last| last_outcome(page, last)),
        conditions: condition::conditions(server, page, document, copies)?,
        confirmation: None,
        is_chosen: is_chosen(server, document),
        back: moves::back(server, page, document)?,
        can_discard: !is_chosen(server, document) && page.may(Action::Discard, &document.queue_id),
        last_routing: last.map_or_else(String::new, |last| last.id),
    })
}

/// What the list says of a document beside its name.
fn badges(server: &Server, page: &Page, document: &Document) -> Result<Vec<String>, Error> {
    let outcome = match document.last_outcome {
        _ if is_chosen(server, document) => Some("routing"),
        Some(RoutingState::Refused) => Some("refused"),
        Some(RoutingState::Failed) => Some("failed"),
        Some(RoutingState::Incomplete) => Some("incomplete"),
        Some(RoutingState::Undone) => Some("undone"),
        _ => None,
    };
    let outcome = outcome.map(|name| page.language.text(&format!("document-badge-{name}")));
    let condition = condition::badge(server, page, document)?;
    Ok(condition.into_iter().chain(outcome).collect())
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
    let page = Page::new(language, context);
    let Some(queue) = page.context.queue(&queue_id) else {
        return Ok(message(StatusCode::NOT_FOUND, page, "queue-not-found"));
    };
    let title = queue.label.clone();
    let (mut page, documents) = {
        let queue_id = queue_id.clone();
        blocking(language, move || {
            let documents = server.store.documents(&queue_id)?;
            let rows = documents.into_iter().map(|document| {
                Ok(DocumentRow {
                    name: quote(&document.original_name),
                    short_name: words::short_name(&document.original_name),
                    taken: words::time(language, &document.taken_at),
                    badges: badges(&server, &page, &document)?,
                    is_current: current.as_ref() == Some(&document.id),
                    id: document.id,
                })
            });
            let rows = rows.collect::<Result<Vec<_>, Error>>()?;
            Ok::<_, Error>((page, rows))
        })
        .await?
    };
    let mut response = if asks_for_a_part(&headers) {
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

#[derive(Deserialize)]
pub struct Skipped {
    /// The queue of the page. The document may have moved since.
    queue: Option<String>,
}

/// Releases the claim, and leads to the next document of the queue of the page.
pub async fn skip(
    language: Language,
    person: PersonActor,
    State(server): State<Server>,
    Extension(context): Extension<Arc<Context>>,
    Path(id): Path<String>,
    Form(Skipped { queue }): Form<Skipped>,
) -> Result<Response, Failure> {
    let page = Page::new(language, context);
    blocking(language, move || {
        let actor = person.actor();
        let place = server.store.find_document(&id)?;
        let present = match &place {
            Some(Place::InQueue(document)) => &document.queue_id,
            Some(Place::Left(queue_id) | Place::Discarded { queue_id, .. }) => queue_id,
            None => return Ok(message(StatusCode::NOT_FOUND, page, "document-not-found")),
        };
        let queue_id = queue.unwrap_or_else(|| present.clone());
        // The queue of a document is known even without a usable configuration.
        if queue_id != *present && page.context.queue(&queue_id).is_none() {
            return Ok(message(StatusCode::NOT_FOUND, page, "queue-not-found"));
        }
        if !auth::may(actor, Action::Triage, Scope::Queue(&queue_id)) {
            return Ok(StatusCode::FORBIDDEN.into_response());
        }
        let next = match &place {
            Some(Place::InQueue(document)) => server.store.skip(document, &queue_id, actor)?,
            _ => None,
        };
        let address = match next {
            Some(next) => format!("/documents/{next}"),
            None => format!("/queues/{queue_id}"),
        };
        Ok::<_, Error>(Redirect::to(&address).into_response())
    })
    .await
}
