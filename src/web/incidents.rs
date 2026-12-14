//! The list of what a person must look at, and the answers.

use std::sync::Arc;

use askama::Template;
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::{Extension, Form};
use serde::Deserialize;

use super::page::{Context, Failure, Page, blocking, message, render};
use super::queue::last_outcome;
use super::routing::go_to;
use super::{Server, words};
use crate::auth::{self, Action, PersonActor, Scope};
use crate::config::quote;
use crate::i18n::Language;
use crate::routing::SettlingAnswer;
use crate::store::{Error, Incident, IncidentKind, Routing, SettledAs, Settling};

#[derive(Template)]
#[template(path = "incidents.html")]
struct IncidentsPage {
    page: Page,
    notice: Option<String>,
    rows: Vec<Row>,
}

struct Row {
    id: String,
    opened: String,
    kind: String,
    /// Why the document was not routed.
    cause: Option<String>,
    document: Option<DocumentCell>,
    destination: Option<String>,
    /// What Pointsman last saw of the copy.
    copy: Option<String>,
    /// What somebody has to do.
    next: String,
    settling: Option<Answers>,
    /// Where an undo that did not end starts again.
    start_again: Option<String>,
}

struct DocumentCell {
    name: String,
    short_name: String,
    /// The document in its queue, or the routing that the incident comes from.
    address: Option<String>,
}

/// What the person may say of the copy.
enum Answers {
    Correction,
    StaysThere,
}

#[derive(Deserialize)]
pub struct ListQuery {
    notice: Option<String>,
}

/// The open incidents, the oldest first.
pub async fn list(
    language: Language,
    State(server): State<Server>,
    Extension(context): Extension<Arc<Context>>,
    Query(ListQuery { notice }): Query<ListQuery>,
) -> Result<Response, Failure> {
    let page = Page::new(language, context);
    let (page, rows) = blocking(language, move || {
        let mut incidents = server.store.open_incidents()?;
        incidents.retain(|incident| {
            let document = incident.document.as_ref();
            document.is_none_or(|document| page.may_see(&document.queue_id))
        });
        let rows = incidents.iter().map(|incident| {
            let last = match &incident.document {
                Some(document) if incident.kind == IncidentKind::RouteNotCompleted => {
                    server.store.last_uncompleted_routing(&document.id)?
                }
                _ => None,
            };
            Ok(row(&page, incident, last.as_ref()))
        });
        let rows = rows.collect::<Result<Vec<_>, Error>>()?;
        Ok::<_, Error>((page, rows))
    })
    .await?;
    let notice = match notice.as_deref() {
        Some("settled") => Some("incident-settled"),
        Some("already-closed") => Some("incident-already-closed"),
        Some("busy") => Some("incident-busy"),
        _ => None,
    };
    let view = IncidentsPage {
        notice: notice.map(|key| language.text(key)),
        rows,
        page,
    };
    Ok(render(StatusCode::OK, &view))
}

/// `last` is the routing that tells why the document was not routed.
fn row(page: &Page, incident: &Incident, last: Option<&Routing>) -> Row {
    let language = page.language;
    let kind = match incident.kind {
        IncidentKind::CorrectionNeeded => "incident-correction-needed",
        IncidentKind::UndoIncomplete => "incident-undo-incomplete",
        IncidentKind::RouteNotCompleted => "incident-route-not-completed",
        IncidentKind::RoutingOverdue => "incident-routing-overdue",
        IncidentKind::CopyNotTaken => "incident-copy-not-taken",
        IncidentKind::SnapshotFailed => "incident-snapshot-failed",
        IncidentKind::PurgeFailed => "incident-purge-failed",
    };
    let is_not_taken = incident.kind == IncidentKind::CopyNotTaken;
    let destination = incident.destination_id.as_ref();
    let destination = destination.or(last.and_then(|last| last.reason_destination_id.as_ref()));
    let copy = incident.copy.as_ref().map(|copy| {
        let args = [
            ("state", copy.state.as_str().to_owned()),
            ("consumer", copy.consumer.clone()),
            ("file", words::short_name(&copy.final_name)),
            ("time", words::time(language, &copy.published_at)),
        ];
        let key = if is_not_taken {
            "incident-copy-still-there"
        } else {
            "incident-copy"
        };
        language.text_with(key, args)
    });
    let of_routing = |end: &str| {
        let id = incident.routing_id.as_ref()?;
        Some(format!("/routings/{id}{end}"))
    };
    let is_undo = incident.kind == IncidentKind::UndoIncomplete;
    let may_settle = incident
        .document
        .as_ref()
        .is_some_and(|document| page.may(Action::SettleIncident, &document.queue_id));
    let settling = (copy.is_some() && may_settle).then_some(if is_not_taken {
        Answers::StaysThere
    } else {
        Answers::Correction
    });
    Row {
        id: incident.id.clone(),
        opened: words::time(language, &incident.opened_at),
        kind: language.text(kind),
        cause: last.and_then(|last| last_outcome(page, last)),
        document: incident.document.as_ref().map(|document| DocumentCell {
            name: quote(&document.name),
            short_name: words::short_name(&document.name),
            address: if document.is_queued {
                Some(format!("/documents/{}", document.id))
            } else {
                of_routing("")
            },
        }),
        destination: destination.map(|id| page.destination(id)),
        copy,
        next: language.text(&format!("{kind}-next")),
        settling,
        start_again: is_undo.then(|| of_routing("/undo")).flatten(),
    }
}

#[derive(Deserialize)]
pub struct SettleForm {
    answer: Option<String>,
}

/// Closes an incident about a copy with the answer of a person.
pub async fn settle(
    language: Language,
    person: PersonActor,
    State(server): State<Server>,
    Extension(context): Extension<Arc<Context>>,
    Path(id): Path<String>,
    Form(SettleForm { answer }): Form<SettleForm>,
) -> Result<Response, Failure> {
    let page = Page::new(language, context);
    blocking(language, move || {
        let queue_id = server.store.incident_document(&id)?.map(|(_, queue)| queue);
        let queue_id = queue_id.filter(|queue_id| page.may_see(queue_id));
        let Some(queue_id) = queue_id else {
            return Ok(message(StatusCode::NOT_FOUND, page, "incident-not-found"));
        };
        let scope = Scope::Queue(&queue_id);
        if !auth::may(person.actor(), Action::SettleIncident, scope) {
            return Ok(StatusCode::FORBIDDEN.into_response());
        }
        let answer = match answer.as_deref() {
            Some("removed_there") => SettledAs::RemovedThere,
            Some("kept_there") => SettledAs::KeptThere,
            _ => return Ok(go_to("/incidents")),
        };
        let notice = match server.desk.settle_incident(&id, answer, &person)? {
            SettlingAnswer::Ended(Settling::Done) => "?notice=settled",
            SettlingAnswer::Ended(Settling::AlreadyClosed) => "?notice=already-closed",
            // Only the end of the undo closes the incident of an undo.
            SettlingAnswer::Ended(Settling::NotFound) => "",
            SettlingAnswer::Busy => "?notice=busy",
        };
        Ok::<_, Error>(go_to(&format!("/incidents{notice}")))
    })
    .await
}
