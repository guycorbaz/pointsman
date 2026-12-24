//! What every page shares: the language, the state of Pointsman, the error page.

use std::convert::Infallible;
use std::fmt::Display;
use std::sync::Arc;

use askama::Template;
use axum::extract::FromRequestParts;
use axum::http::header::{ACCEPT_LANGUAGE, VARY};
use axum::http::request::Parts;
use axum::http::{HeaderMap, StatusCode};
use axum::response::{Html, IntoResponse, Response};
use jiff::Timestamp;

use super::{Server, words};
use crate::auth::{self, Action, Actor, PersonActor, Scope};
use crate::config::{Config, quote};
use crate::i18n::{FluentValue, Language};
use crate::intake::{InputStatus, Reason, Space};
use crate::routing::{Activity, Health};
use crate::store::{Error, MailBacklog, Revision, SnapshotFailure, Spot, Waiting};

/// The state of Pointsman that a request runs with.
pub struct Context {
    /// `None` when nothing is known.
    actor: Option<Actor>,
    pub active: Option<Arc<Revision>>,
    /// The queues the actor may see.
    pub queues: Vec<QueueLine>,
    /// The inputs, in the order of the configuration.
    pub inputs: Vec<InputLine>,
    pub space: Space,
    /// The last snapshot failed.
    pub snapshot: Option<SnapshotNotice>,
    /// What the executor of the routings does.
    pub routing: Option<Health>,
    /// How many incidents are open, in the queues the actor may see and about Pointsman.
    pub incidents: u64,
    pub mail: MailState,
}

/// What the pages tell about the emails. Never the password itself.
#[derive(Clone, Copy, Default)]
pub struct MailState {
    /// Whether a password of the mail server is stored.
    pub has_password: bool,
    /// The emails that wait since the mail server failed to take one.
    backlog: Option<MailBacklog>,
}

#[derive(Clone, Copy)]
pub struct SnapshotNotice {
    failure: SnapshotFailure,
    last_ok: Option<Timestamp>,
}

#[derive(Debug)]
pub struct QueueLine {
    pub id: String,
    pub label: String,
    pub waiting: Waiting,
}

impl QueueLine {
    /// Whether a document of this queue needs more than its turn.
    pub fn needs_attention(&self) -> bool {
        self.waiting.held > 0 || self.waiting.partial > 0
    }
}

pub struct InputLine {
    pub label: String,
    /// `None` before the first scan.
    pub status: Option<InputStatus>,
}

impl Context {
    /// Knows nothing: reading the state may be what failed.
    fn unknown() -> Self {
        Self {
            actor: None,
            active: None,
            queues: Vec::new(),
            inputs: Vec::new(),
            space: Space::Enough,
            snapshot: None,
            routing: None,
            incidents: 0,
            mail: MailState::default(),
        }
    }

    /// Reads the database and the free space, so it may block.
    pub fn load(server: &Server, actor: &Actor) -> Result<Self, Error> {
        let active = server.store.active()?;
        let Some(revision) = active else {
            return Ok(Self::unknown());
        };
        let mut waiting = server.store.waiting()?;
        let nothing = Waiting {
            count: 0,
            held: 0,
            restored: 0,
            partial: 0,
            oldest: None,
        };
        let (mut queues, inputs, space) = match &revision.config {
            Ok(config) => {
                let queues = config.queues.iter().map(|queue| QueueLine {
                    id: queue.id.clone(),
                    label: queue.label.clone(),
                    waiting: waiting.remove(&queue.id).unwrap_or(nothing.clone()),
                });
                let space = server.monitor.space(config);
                (queues.collect::<Vec<_>>(), inputs(server, config), space)
            }
            // The documents stay within reach, under the id of their queue.
            Err(_) => {
                let queues = waiting.into_iter().map(|(id, waiting)| QueueLine {
                    label: id.clone(),
                    id,
                    waiting,
                });
                (queues.collect(), Vec::new(), Space::Enough)
            }
        };
        let snapshot = if revision.settings().1.enabled {
            let history = server.store.snapshot_history()?;
            history.failure.map(|failure| SnapshotNotice {
                failure,
                last_ok: history.last_ok,
            })
        } else {
            None
        };
        queues.retain(|queue| auth::may(actor, Action::View, Scope::Queue(&queue.id)));
        let incidents = server.store.open_incident_counts()?;
        let incidents = incidents
            .iter()
            .filter(|(queue, _)| {
                let queue = queue.as_ref();
                queue.is_none_or(|queue| auth::may(actor, Action::View, Scope::Queue(queue)))
            })
            .map(|(_, count)| count)
            .sum();
        Ok(Self {
            actor: Some(actor.clone()),
            active: Some(revision),
            queues,
            inputs,
            space,
            snapshot,
            routing: Some(server.desk.health()),
            incidents,
            mail: MailState {
                has_password: server.store.has_mail_password()?,
                backlog: server.store.mail_backlog()?,
            },
        })
    }

    pub fn config(&self) -> Option<&Config> {
        self.active
            .as_ref()
            .and_then(|revision| revision.config.as_ref().ok())
    }

    pub fn is_invalid(&self) -> bool {
        self.active.is_some() && self.config().is_none()
    }

    pub fn queue(&self, id: &str) -> Option<&QueueLine> {
        self.queues.iter().find(|queue| queue.id == id)
    }
}

fn inputs(server: &Server, config: &Config) -> Vec<InputLine> {
    let mut status = server.monitor.status();
    config
        .inputs
        .iter()
        .map(|input| InputLine {
            label: input.label.as_ref().unwrap_or(&input.id).clone(),
            status: status.remove(&input.id),
        })
        .collect()
}

/// The model of `layout.html`.
pub struct Page {
    pub language: Language,
    pub context: Arc<Context>,
    /// The queue this page is about, marked in the navigation.
    pub queue_id: Option<String>,
}

impl Page {
    pub fn new(language: Language, context: Arc<Context>) -> Self {
        Self {
            language,
            context,
            queue_id: None,
        }
    }

    pub fn version(&self) -> String {
        self.language
            .text_with("app-version", [("version", super::VERSION)])
    }

    /// Whether the person may see the documents of a queue, also of one that the
    /// configuration no longer has.
    pub fn may_see(&self, queue_id: &str) -> bool {
        self.may(Action::View, queue_id)
    }

    /// Whether the person may do this with the documents of a queue.
    pub fn may(&self, action: Action, queue_id: &str) -> bool {
        let actor = self.context.actor.as_ref();
        actor.is_some_and(|actor| auth::may(actor, action, Scope::Queue(queue_id)))
    }

    /// The name of a destination, or its id when the configuration has none for it.
    pub fn destination(&self, id: &str) -> String {
        let destinations = self.context.config().map(|config| &config.destinations);
        let mut destinations = destinations.into_iter().flatten();
        destinations
            .find(|destination| destination.id == id)
            .map_or(id, |destination| destination.name())
            .to_owned()
    }

    /// The name of the place of a copy: the destination, and the folder chosen there.
    pub fn spot(&self, spot: &Spot) -> String {
        let destination = self.destination(&spot.destination_id);
        let Some(folder) = &spot.folder else {
            return destination;
        };
        let args = [("destination", destination), ("folder", quote(folder))];
        self.language.text_with("folder-place", args)
    }

    /// The warning that a routing takes too long, with the address of its details.
    pub fn routing_stalled(&self) -> Option<(String, String)> {
        let health = self.context.routing.as_ref()?;
        let (id, age) = health.running.as_ref()?;
        (health.activity == Activity::Stalled).then(|| {
            let minutes = age.as_secs() / 60;
            let text = self
                .language
                .text_with("routing-running-long", [("minutes", minutes)]);
            (text, format!("/routings/{id}"))
        })
    }

    /// Whether nothing will be routed until the next start.
    pub fn is_routing_over(&self) -> bool {
        let health = self.context.routing.as_ref();
        health.is_some_and(|health| health.activity == Activity::Over)
    }

    pub fn is_current(&self, queue: &QueueLine) -> bool {
        self.queue_id.as_ref() == Some(&queue.id)
    }

    /// The warning that the space runs low.
    pub fn space_low(&self) -> Option<String> {
        let Space::Low { free, floor } = self.context.space else {
            return None;
        };
        let size = |bytes| words::size(self.language, bytes);
        let args = [("free", size(free)), ("threshold", size(floor))];
        Some(self.language.text_with("data-space-low", args))
    }

    /// The notice that intake takes nothing for lack of space.
    pub fn space_paused(&self) -> Option<String> {
        let Space::Paused { free } = self.context.space else {
            return None;
        };
        let free = [("free", words::size(self.language, free))];
        Some(self.language.text_with("data-space-paused", free))
    }

    /// The warning that the last snapshot failed.
    pub fn snapshot_failed(&self) -> Option<String> {
        let SnapshotNotice { failure, last_ok } = self.context.snapshot?;
        let reason = failure.as_str().replace('_', "-");
        let reason = self.language.text(&format!("snapshot-failed-{reason}"));
        Some(match last_ok {
            Some(time) => {
                let time = words::time(self.language, &time.to_string());
                let args = [("reason", reason), ("time", time)];
                self.language.text_with("snapshot-failed", args)
            }
            None => self
                .language
                .text_with("snapshot-failed-none-yet", [("reason", reason)]),
        })
    }

    /// The warning that emails wait because the mail server did not take one, with the reason.
    pub fn mail_waiting(&self) -> Option<String> {
        let MailBacklog { waiting, failure } = self.context.mail.backlog?;
        let reason = failure.as_str().replace('_', "-");
        let reason = self.language.text(&format!("mail-failure-{reason}"));
        let args = [
            ("count", FluentValue::from(waiting)),
            ("reason", reason.into()),
        ];
        Some(self.language.text_with("mail-waiting", args))
    }

    /// The notice that documents are held since a restore.
    pub fn restore_held(&self) -> Option<String> {
        let queues = self.context.queues.iter();
        let count: u64 = queues.map(|queue| queue.waiting.restored).sum();
        (count > 0).then(|| {
            self.language
                .text_with("restore-held-notice", [("count", count)])
        })
    }

    /// One sentence per problem of an input.
    pub fn input_notices(&self) -> Vec<String> {
        let mut notices = Vec::new();
        for InputLine { label, status } in &self.context.inputs {
            let Some(status) = status else {
                continue;
            };
            let mut notice = |key, reason: &str| {
                let args = [
                    ("input", FluentValue::from(label.as_str())),
                    ("reason", reason.into()),
                ];
                notices.push(self.language.text_with(key, args));
            };
            if let Some(reason) = status.unavailable {
                let reason = reason.as_str().replace('_', "-");
                let reason = self.language.text(&format!("input-unavailable-{reason}"));
                notice("input-unavailable", &reason);
            }
            if let Some(reason) = status.source_kept {
                let reason = reason.as_str().replace('_', "-");
                let reason = self.language.text(&format!("input-source-kept-{reason}"));
                notice("input-source-kept", &reason);
            }
            if status.failed {
                notice("input-failed", "");
            }
            if status.not_taken.contains_key(&Reason::UnreadableName) {
                notice("input-error-unreadable-name", "");
            }
        }
        notices
    }
}

impl<S: Sync> FromRequestParts<S> for Language {
    type Rejection = Infallible;

    async fn from_request_parts(parts: &mut Parts, _state: &S) -> Result<Self, Infallible> {
        Ok(language(&parts.headers))
    }
}

/// Until users exist, every request is the one local person's.
impl<S: Sync> FromRequestParts<S> for PersonActor {
    type Rejection = Infallible;

    async fn from_request_parts(_: &mut Parts, _: &S) -> Result<Self, Infallible> {
        Ok(Self::local())
    }
}

fn language(headers: &HeaderMap) -> Language {
    let values: Vec<&str> = headers
        .get_all(ACCEPT_LANGUAGE)
        .iter()
        .filter_map(|value| value.to_str().ok())
        .collect();
    Language::negotiate(&values.join(","))
}

pub fn render(status: StatusCode, page: &impl Template) -> Response {
    match page.render() {
        Ok(html) => (status, [(VARY, "Accept-Language")], Html(html)).into_response(),
        Err(_) => {
            tracing::error!("a page could not be rendered");
            StatusCode::INTERNAL_SERVER_ERROR.into_response()
        }
    }
}

#[derive(Template)]
#[template(path = "message.html")]
struct MessagePage {
    page: Page,
    message: String,
}

/// A page that holds one refusal or failure.
pub fn message(status: StatusCode, page: Page, key: &str) -> Response {
    let message = page.language.text(key);
    render(status, &MessagePage { page, message })
}

/// The answer to a request that failed inside Pointsman; the cause goes to the log.
pub struct Failure {
    language: Language,
}

impl Failure {
    pub fn new(language: Language, error: &impl Display) -> Self {
        tracing::error!(%error, "a request failed");
        Self { language }
    }
}

impl IntoResponse for Failure {
    fn into_response(self) -> Response {
        let page = Page::new(self.language, Arc::new(Context::unknown()));
        message(StatusCode::INTERNAL_SERVER_ERROR, page, "error-internal")
    }
}

/// Runs work that reads the database or the file system away from the async threads.
pub async fn blocking<T, E>(
    language: Language,
    work: impl FnOnce() -> Result<T, E> + Send + 'static,
) -> Result<T, Failure>
where
    T: Send + 'static,
    E: Display + Send + 'static,
{
    match tokio::task::spawn_blocking(work).await {
        Ok(Ok(value)) => Ok(value),
        Ok(Err(error)) => Err(Failure::new(language, &error)),
        // Not the panic message: it may quote data.
        Err(_) => Err(Failure::new(language, &"a blocking task panicked")),
    }
}
