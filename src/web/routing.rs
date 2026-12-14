//! The choice of an entry, what became of it, and the list of the routings.

use std::sync::Arc;

use askama::Template;
use axum::extract::{Path, Query, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Redirect, Response};
use axum::{Extension, Form};
use serde::Deserialize;

use super::banner::Banner;
use super::condition::Link;
use super::discard;
use super::original::Keeping;
use super::page::{Context, Failure, Page, blocking, message, render};
use super::queue;
use super::undo::{self, Offer};
use super::{Server, words};
use crate::auth::{self, Action, Actor, PersonActor, Scope};
use crate::config::{Config, Entry, quote};
use crate::i18n::Language;
use crate::routing::{Outcome, RemovalAnswer, Submission, Ticket};
use crate::store::{
    CopyChoice, Decisions, Detail, Discard, Error, FolderChoice, HistoryItem, NotStarted, Place,
    Routing, RoutingState, UndoStop,
};

/// How many routings a page lists.
const PAGE_SIZE: usize = 50;

/// What the form of the entries sends.
#[derive(Default)]
struct Chosen {
    entry_id: String,
    decisions: Decisions,
    /// The form asked for a confirmation, and has it.
    is_confirmed: bool,
    /// The last routing of the document when the page was made.
    known: Option<String>,
}

impl Chosen {
    fn read(fields: Vec<(String, String)>) -> Self {
        let mut chosen = Self::default();
        let (mut folder, mut into) = (None, None);
        for (name, value) in fields {
            match name.as_str() {
                "entry" => chosen.entry_id = value,
                "confirm_hold" => chosen.decisions.confirm_hold = value == "true",
                "confirmed" => chosen.is_confirmed = true,
                "last_routing" => chosen.known = Some(value),
                "folder" => folder = Some(value),
                "into" => into = Some(value),
                "unconfirmed" => {
                    chosen.decisions.unconfirmed.insert(value);
                }
                _ => chosen.decisions.copies.extend(copy_choice(&name, &value)),
            }
        }
        let folder = folder.zip(into);
        chosen.decisions.folder = folder.map(|(name, into)| FolderChoice { name, into });
        chosen
    }
}

/// The choice for a copy that a field of a form holds, if it does.
pub fn copy_choice(name: &str, value: &str) -> Option<(String, CopyChoice)> {
    let copy_id = name.strip_prefix("copy.")?;
    let choice = match value {
        "remove" => CopyChoice::Remove,
        "leave" => CopyChoice::Leave,
        _ => return None,
    };
    Some((copy_id.to_owned(), choice))
}

enum Step {
    Answer(Response),
    Wait(Ticket),
}

pub fn go_to(address: &str) -> Response {
    Redirect::to(address).into_response()
}

/// Routes a document with an entry, or asks first for what a person must confirm. The
/// answer leads to the page that tells the outcome.
pub async fn choose(
    language: Language,
    person: PersonActor,
    State(server): State<Server>,
    Extension(context): Extension<Arc<Context>>,
    Path(id): Path<String>,
    Form(fields): Form<Vec<(String, String)>>,
) -> Result<Response, Failure> {
    let chosen = Chosen::read(fields);
    let page = Page::new(language, context);
    let step = {
        let (server, person) = (server.clone(), person.clone());
        blocking(language, move || submit(&server, page, &id, chosen, person)).await?
    };
    let mut ticket = match step {
        Step::Answer(answer) => return Ok(answer),
        Step::Wait(ticket) => ticket,
    };
    // Still running or not, the page tells.
    server.desk.wait(&mut ticket).await;
    blocking(language, move || {
        let address = after(
            &server,
            &ticket.routing_id,
            &ticket.document_id,
            person.actor(),
        )?;
        Ok::<_, Error>(go_to(&address))
    })
    .await
}

fn submit(
    server: &Server,
    page: Page,
    document_id: &str,
    chosen: Chosen,
    person: PersonActor,
) -> Result<Step, Error> {
    let answer = |address: String| Ok(Step::Answer(go_to(&address)));
    let actor = person.actor();
    let document = match server.store.find_document(document_id)? {
        Some(Place::InQueue(document)) => document,
        Some(Place::Left(queue_id)) => {
            return answer(format!("/queues/{queue_id}?notice=already-routed"));
        }
        Some(Place::Discarded { discard_id, .. }) => {
            return Ok(Step::Answer(discard::outdated(&discard_id)));
        }
        None => {
            return Ok(Step::Answer(message(
                StatusCode::NOT_FOUND,
                page,
                "document-not-found",
            )));
        }
    };
    let scope = Scope::Queue(&document.queue_id);
    if !auth::may(actor, Action::Route, scope)
        || chosen.decisions.confirm_hold && !auth::may(actor, Action::ConfirmHold, scope)
    {
        return Ok(Step::Answer(StatusCode::FORBIDDEN.into_response()));
    }
    if let Some(ticket) = server.desk.ticket(document_id) {
        return Ok(Step::Wait(ticket));
    }
    let known = chosen.known.as_deref();
    if let Some(known) = known
        && let Some(last) = server.store.last_routing(document_id)?
        && last.id != known
    {
        return answer(after(server, &last.id, document_id, actor)?);
    }
    let page_of = |query: &str| format!("/documents/{}?{query}", document.id);
    let Some(config) = page.context.config() else {
        return answer(page_of("notice=config-invalid"));
    };
    let Some(entry) = entry(config, &chosen.entry_id) else {
        return answer(page_of("notice=entry-gone"));
    };
    // The document moved since the page was made, or the entry opens a queue now.
    if entry.queue != document.queue_id || entry.opens.is_some() {
        return answer(page_of("notice=move-outdated"));
    }
    let obstacle =
        server
            .store
            .check_choice(document_id, &entry.id, &chosen.decisions, actor, config)?;
    let missing = match obstacle {
        Some(NotStarted::HoldUnconfirmed) => Some("hold-unconfirmed"),
        Some(NotStarted::CopyUndecided) => Some("copy-undecided"),
        Some(NotStarted::FolderUndecided) => {
            let opened = opened(&entry.id);
            return answer(page_of(&format!("notice=folder-undecided&{opened}")));
        }
        // The executor decides, and settles first what it can.
        _ => None,
    };
    if let Some(missing) = missing {
        // The first choice asks; one that answered an older question is told why.
        let notice = if chosen.is_confirmed {
            format!("&notice={missing}")
        } else {
            String::new()
        };
        let asked = asked(&entry.id, chosen.decisions.folder.as_ref());
        return answer(page_of(&format!("{asked}{notice}")));
    }
    let submission =
        server
            .desk
            .submit(document_id, entry, chosen.decisions, person.clone(), known)?;
    match submission {
        Submission::Taken(ticket) => Ok(Step::Wait(ticket)),
        Submission::Overtaken(id) => answer(after(server, &id, document_id, actor)?),
        Submission::Reserved => answer(page_of("notice=copy-busy")),
    }
}

/// The query that asks about the choice of an entry, and keeps the folder of the choice.
fn asked(entry_id: &str, folder: Option<&FolderChoice>) -> String {
    let mut query = format!("entry={entry_id}");
    if let Some(FolderChoice { name, into }) = folder {
        query += &format!(
            "&folder={}&into={}",
            words::percent_encoded(name),
            words::percent_encoded(into)
        );
    }
    query
}

/// The query that shows the folders of an entry, and where they are on the page.
fn opened(entry_id: &str) -> String {
    format!("choose={entry_id}#choose-{entry_id}")
}

/// The entry of this id, in whatever queue.
pub fn entry<'c>(config: &'c Config, id: &str) -> Option<&'c Entry> {
    config.entries.iter().find(|entry| entry.id == id)
}

/// The address of the page that tells how a routing ended: the next document when this
/// one is routed, the same one otherwise.
pub fn after(
    server: &Server,
    routing_id: &str,
    document_id: &str,
    actor: &Actor,
) -> Result<String, Error> {
    let ticket = server.desk.ticket_of(routing_id);
    let asks = match ticket.and_then(|ticket| Some((ticket.outcome()?, ticket))) {
        Some((
            Outcome::NotStarted(
                NotStarted::HoldUnconfirmed
                | NotStarted::CopyUndecided
                | NotStarted::CopyUnconfirmed(_),
            ),
            ticket,
        )) => format!("&{}", asked(&ticket.entry_id, ticket.folder.as_ref())),
        Some((Outcome::NotStarted(NotStarted::FolderUndecided), ticket)) => {
            format!("&{}", opened(&ticket.entry_id))
        }
        _ => String::new(),
    };
    Ok(match server.store.find_document(document_id)? {
        Some(Place::Left(_)) => {
            let told = format!("routing={routing_id}");
            queue::go_on(server, document_id, actor, &told)?.1
        }
        Some(Place::Discarded { discard_id, .. }) => format!("/discards/{discard_id}"),
        _ => format!("/documents/{document_id}?routing={routing_id}{asks}"),
    })
}

#[derive(Deserialize)]
pub struct RemovalForm {
    confirm: Option<String>,
}

/// Removes a delivered copy that a person confirmed.
pub async fn remove_copy(
    language: Language,
    person: PersonActor,
    State(server): State<Server>,
    Extension(context): Extension<Arc<Context>>,
    Path((id, copy_id)): Path<(String, String)>,
    Form(RemovalForm { confirm }): Form<RemovalForm>,
) -> Result<Response, Failure> {
    let page = Page::new(language, context);
    blocking(language, move || {
        let queue_id = match server.store.find_document(&id)? {
            Some(Place::InQueue(document)) => document.queue_id,
            Some(Place::Left(queue_id)) => {
                let address = format!("/queues/{queue_id}?notice=already-routed");
                return Ok(go_to(&address));
            }
            Some(Place::Discarded { discard_id, .. }) => {
                return Ok(discard::outdated(&discard_id));
            }
            None => return Ok(message(StatusCode::NOT_FOUND, page, "document-not-found")),
        };
        if !auth::may(person.actor(), Action::RemoveCopy, Scope::Queue(&queue_id)) {
            return Ok(StatusCode::FORBIDDEN.into_response());
        }
        if confirm.as_deref() != Some("yes") {
            return Ok(go_to(&format!("/documents/{id}")));
        }
        let query = match server.desk.remove_copy(&id, &copy_id, &person)? {
            RemovalAnswer::Done => format!("?copy={copy_id}"),
            RemovalAnswer::Shared => "?notice=copy-shared".to_owned(),
            RemovalAnswer::Unchecked => "?notice=copy-unchecked".to_owned(),
            RemovalAnswer::Busy => "?notice=copy-busy".to_owned(),
            RemovalAnswer::NotFound => String::new(),
        };
        Ok::<_, Error>(go_to(&format!("/documents/{id}{query}")))
    })
    .await
}

#[derive(Template)]
#[template(path = "routing.html")]
struct RoutingPage {
    page: Page,
    file: String,
    /// The entry, the time and the person.
    about: Option<String>,
    confirmed_by: Option<String>,
    /// Why a demand for an undo changed nothing.
    notice: Option<String>,
    /// That an undo runs, or why it did not end.
    undo: Option<UndoNotice>,
    /// The way to the undo, when it may be asked for.
    undo_link: Option<Link>,
    /// The document in the queue where an undo put it.
    document_link: Option<Link>,
    original: Option<Keeping>,
    banner: Option<Banner>,
}

struct UndoNotice {
    is_running: bool,
    text: String,
}

/// The part of a page that shows a routing which is not over.
#[derive(Template)]
#[template(path = "banner.html")]
struct BannerFragment {
    page: Page,
    banner: Option<Banner>,
}

#[derive(Deserialize)]
pub struct ShowQuery {
    notice: Option<String>,
}

/// What became of a routing: a page, or the answer to a page that waits for its end.
pub async fn show(
    language: Language,
    person: PersonActor,
    State(server): State<Server>,
    Extension(context): Extension<Arc<Context>>,
    Path(id): Path<String>,
    Query(ShowQuery { notice }): Query<ShowQuery>,
    headers: HeaderMap,
) -> Result<Response, Failure> {
    let page = Page::new(language, context);
    let asks_for_end = queue::asks_for_a_part(&headers);
    blocking(language, move || {
        let banner = Banner::of(&server, &page, &id, None)?;
        let detail = server.store.routing(&id)?;
        let routing = detail.as_ref().map(|detail| &detail.routing);
        let document_id = match &routing {
            Some(routing) => Some(routing.document_id.clone()),
            None => server.desk.ticket_of(&id).map(|ticket| ticket.document_id),
        };
        let (Some(banner), Some(document_id)) = (banner, document_id) else {
            return Ok(if asks_for_end {
                queue::as_whole_page(go_to(&format!("/routings/{id}")))
            } else {
                message(StatusCode::NOT_FOUND, page, "routing-not-found")
            });
        };
        if asks_for_end {
            if banner.is_pending() {
                let banner = Some(banner);
                return Ok(render(StatusCode::OK, &BannerFragment { page, banner }));
            }
            let address = after(&server, &id, &document_id, person.actor())?;
            return Ok(queue::as_whole_page(go_to(&address)));
        }
        let offer = routing.and_then(|routing| undo::offer(&server, &page, routing));
        let mut document_link = None;
        let file = match server.store.find_document(&document_id)? {
            Some(Place::InQueue(document)) => {
                let is_undone = routing.map(|one| one.state) == Some(RoutingState::Undone);
                if is_undone && page.may_see(&document.queue_id) {
                    document_link = Some(Link {
                        address: format!("/documents/{document_id}"),
                        text: language.text("undo-open-document"),
                    });
                }
                document.original_name
            }
            _ => routing
                .map(|routing| routing.document_name.clone())
                .unwrap_or_default(),
        };
        let notice = match notice.as_deref() {
            Some("undo-outdated") => Some(language.text("undo-outdated")),
            Some("undo-expired") => Some(language.text("undo-expired")),
            Some("undo-busy") => Some(language.text("undo-busy")),
            _ => None,
        };
        let original = match routing {
            Some(routing) => Keeping::of(&server, &page, &document_id, &routing.queue_id)?,
            None => None,
        };
        let view = RoutingPage {
            original,
            file: quote(&file),
            notice,
            undo: detail
                .as_ref()
                .and_then(|detail| undo_notice(&page, detail, offer)),
            undo_link: match offer {
                Some(Offer::Undo) => Some("undo-ask"),
                Some(Offer::Again) => Some("undo-again"),
                Some(Offer::Running) | None => None,
            }
            .map(|key| Link {
                address: format!("/routings/{id}/undo"),
                text: language.text(key),
            }),
            document_link,
            about: routing.map(|routing| {
                let args = [
                    ("entry", words::choice(routing)),
                    ("time", words::time(language, &routing.started_at)),
                    ("actor", routing.actor_id.clone()),
                ];
                language.text_with("history-routing-line", args)
            }),
            confirmed_by: routing.and_then(|routing| confirmed_by(language, routing)),
            page,
            banner: Some(banner),
        };
        Ok::<_, Error>(render(StatusCode::OK, &view))
    })
    .await
}

/// What there is to say of an undo that is not done.
fn undo_notice(page: &Page, detail: &Detail, offer: Option<Offer>) -> Option<UndoNotice> {
    let undo = detail.undo.as_ref()?;
    let language = page.language;
    let is_running = match offer {
        Some(Offer::Running) => true,
        Some(Offer::Again) => false,
        // It ended, or the person has nothing to do with it.
        Some(Offer::Undo) | None => return None,
    };
    let text = if is_running {
        language.text("undo-running")
    } else {
        let why = undo.reason.unwrap_or(UndoStop::InternalError);
        let key = format!("undo-incomplete-{}", why.as_str().replace('_', "-"));
        let spot = undo.reason_spot.as_ref();
        let args = [
            (
                "destination",
                spot.map_or_else(String::new, |spot| page.spot(spot)),
            ),
            ("time", words::time(language, &undo.started_at)),
        ];
        language.text_with(&key, args)
    };
    Some(UndoNotice { is_running, text })
}

fn confirmed_by(language: Language, routing: &Routing) -> Option<String> {
    let actor = routing.confirmed_by.clone()?;
    Some(language.text_with("history-confirmed-by", [("actor", actor)]))
}

#[derive(Template)]
#[template(path = "history.html")]
struct HistoryPage {
    page: Page,
    rows: Vec<HistoryRow>,
    older: Option<String>,
}

struct HistoryRow {
    address: String,
    time: String,
    name: String,
    short_name: String,
    /// The label of the entry, or that the document was discarded.
    entry: String,
    mark: char,
    outcome: String,
    actor: String,
    confirmed_by: Option<String>,
    original: Option<Keeping>,
    /// What leads to the undo of this routing, or to the return of the document.
    action: Option<Link>,
}

#[derive(Deserialize)]
pub struct HistoryQuery {
    before: Option<String>,
}

/// The routings and the discards, the latest first.
pub async fn history(
    language: Language,
    State(server): State<Server>,
    Extension(context): Extension<Arc<Context>>,
    Query(HistoryQuery { before }): Query<HistoryQuery>,
) -> Result<Response, Failure> {
    let page = Page::new(language, context);
    blocking(language, move || {
        // One more tells whether there are older ones.
        let mut items = server.store.history(before.as_deref(), PAGE_SIZE + 1)?;
        let has_older = items.len() > PAGE_SIZE;
        items.truncate(PAGE_SIZE);
        let last = items.last().filter(|_| has_older);
        let older = last.map(|last| format!("/history?before={}", last.id()));
        items.retain(|item| page.may_see(item.queue_id()));
        let rows = items.iter().map(|item| {
            let original = Keeping::of(&server, &page, item.document_id(), item.queue_id())?;
            Ok(match item {
                HistoryItem::Routing(routing) => row(&server, &page, routing, original),
                HistoryItem::Discard(discard) => discard_row(&page, discard, original),
            })
        });
        let view = HistoryPage {
            rows: rows.collect::<Result<_, Error>>()?,
            page,
            older,
        };
        Ok::<_, Error>(render(StatusCode::OK, &view))
    })
    .await
}

fn discard_row(page: &Page, discard: &Discard, original: Option<Keeping>) -> HistoryRow {
    let language = page.language;
    let address = format!("/discards/{}", discard.id);
    let (mark, outcome) = match &discard.returned {
        None => ('–', language.text("history-outcome-discarded")),
        Some(returned) => {
            let time = ("time", words::time(language, &returned.at));
            let actor = ("actor", returned.actor_id.clone());
            let text = language.text_with("history-outcome-returned", [time, actor]);
            ('↶', text)
        }
    };
    let has_expired = original
        .as_ref()
        .is_some_and(|original| original.has_expired);
    let may_return =
        discard.returned.is_none() && !has_expired && page.may(Action::Discard, &discard.queue_id);
    HistoryRow {
        action: may_return.then(|| Link {
            address: address.clone(),
            text: language.text("discard-return-short"),
        }),
        address,
        time: words::time(language, &discard.discarded_at),
        name: quote(&discard.document_name),
        short_name: words::short_name(&discard.document_name),
        entry: language.text("history-discarded"),
        mark,
        outcome,
        actor: discard.actor_id.clone(),
        confirmed_by: None,
        original,
    }
}

fn row(server: &Server, page: &Page, routing: &Routing, original: Option<Keeping>) -> HistoryRow {
    let language = page.language;
    let mark = match routing.state {
        RoutingState::Running => '…',
        RoutingState::Done => '✓',
        RoutingState::Refused | RoutingState::Failed | RoutingState::Incomplete => '✗',
        RoutingState::Undone => '↶',
    };
    let key = format!("history-outcome-{}", routing.state.as_str());
    let mut outcome = language.text(&key);
    let more = match routing.state {
        RoutingState::Done => routing.only_missing.then_some("remaining"),
        RoutingState::Running | RoutingState::Undone => None,
        _ => routing.left_copies.then_some("partial"),
    };
    if let Some(more) = more {
        outcome += " · ";
        outcome += &language.text(&format!("history-outcome-{more}"));
    }
    let offer = undo::offer(server, page, routing);
    if let Some(more) = match offer {
        Some(Offer::Again) => Some("undo-incomplete"),
        Some(Offer::Running) => Some("undo-running"),
        Some(Offer::Undo) | None => None,
    } {
        outcome += " · ";
        outcome += &language.text(&format!("history-outcome-{more}"));
    }
    let address = format!("/routings/{}", routing.id);
    HistoryRow {
        action: match offer {
            Some(Offer::Undo) => Some("undo-short"),
            Some(Offer::Again) => Some("undo-again"),
            Some(Offer::Running) | None => None,
        }
        .map(|key| Link {
            address: format!("{address}/undo"),
            text: language.text(key),
        }),
        address,
        time: words::time(language, &routing.started_at),
        name: quote(&routing.document_name),
        short_name: words::short_name(&routing.document_name),
        entry: words::choice(routing),
        mark,
        outcome,
        actor: routing.actor_id.clone(),
        confirmed_by: confirmed_by(language, routing),
        original,
    }
}
