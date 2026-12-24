//! The `/config` page: the configured objects, their forms, the import and the export.

mod form;
mod import;
mod mail;
mod object;
mod sections;

use std::borrow::Cow;
use std::sync::Arc;

use askama::Template;
use axum::Extension;
use axum::extract::FromRequestParts;
use axum::http::StatusCode;
use axum::http::header::{CONTENT_DISPOSITION, CONTENT_TYPE};
use axum::http::request::Parts;
use axum::response::{IntoResponse, Redirect, Response};
use jiff::ZonedDateTime;

use super::page::{Context, Page, render};
use super::words;
use crate::auth::{self, Action, ConfigActor, PersonActor, Scope};
use crate::config::{Config, Finding, Kind, quote};
use crate::i18n::Language;

use form::{Control, ObjectForm};
use import::ValidImport;
pub use import::{CONFIRM_LIMIT, check_import, confirm_import};
pub use mail::{send_test, set_password};
pub use object::{add, change, leave, open, open_settings, remove, save_settings, shift};
use sections::Section;

#[derive(Template)]
#[template(path = "config.html")]
struct ConfigPage {
    page: Page,
    /// The active revision in words.
    revision: Option<String>,
    /// Shown until every kind has an object.
    checklist: Vec<ChecklistItem>,
    /// The way of a document, in its order.
    path: Vec<PathStep>,
    ready: Option<Ready>,
    invalid_title: Option<String>,
    invalid: Vec<FindingLine>,
    outcome: Outcome,
    /// Empty when the active revision is invalid: nothing but an import changes it.
    sections: Vec<Section>,
    /// The number that a change made from this page starts from.
    base_revision: i64,
    form: Option<ObjectForm>,
}

struct ChecklistItem {
    kind: Kind,
    text: String,
    is_done: bool,
    /// The one to create now.
    is_next: bool,
}

struct PathStep {
    title: String,
    text: String,
}

/// What the last save completed: a file can now reach a queue.
struct Ready {
    text: String,
    queue_id: String,
    link: String,
}

/// What the last request did, shown at the top of the page.
enum Outcome {
    None,
    Problem {
        text: String,
        /// The address with the current values.
        reload: Option<String>,
    },
    Errors {
        title: String,
        errors: Vec<FindingLine>,
    },
    /// A form that was not saved.
    NotSaved {
        title: String,
        errors: Vec<FindingLink>,
    },
    Done {
        text: String,
        warnings_title: Option<String>,
        warnings: Vec<FindingLink>,
    },
    Valid(ValidImport),
    /// A form that deletes earlier than the active configuration, until it is confirmed.
    Unconfirmed(Unconfirmed),
}

/// What a person has to confirm, with the form that does it.
struct Unconfirmed {
    warning: Vec<String>,
    action: String,
    /// The fields of the form that asked.
    fields: Vec<(String, String)>,
    cancel: String,
}

/// The field that tells that a person read what the purges will delete.
const CONFIRM_PURGE: &str = "confirm_purge";

impl Outcome {
    fn done(text: String) -> Self {
        Self::Done {
            text,
            warnings_title: None,
            warnings: Vec::new(),
        }
    }
}

/// A finding of a saved or refused form, with the way to its field or its object.
struct FindingLink {
    text: String,
    code: &'static str,
    href: Option<String>,
}

struct FindingLine {
    text: String,
    code: &'static str,
    /// The line of the file, with its number.
    excerpt: Option<(usize, String)>,
}

/// The actor of a request that may read and change the configuration.
pub struct Administrator(ConfigActor);

impl<S: Sync> FromRequestParts<S> for Administrator {
    type Rejection = StatusCode;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, StatusCode> {
        let Ok(person) = PersonActor::from_request_parts(parts, state).await;
        let actor = ConfigActor::from(person);
        if auth::may(actor.actor(), Action::Configure, Scope::Install) {
            Ok(Self(actor))
        } else {
            Err(StatusCode::FORBIDDEN)
        }
    }
}

pub async fn show(
    language: Language,
    _: Administrator,
    Extension(context): Extension<Arc<Context>>,
) -> Response {
    let page = Page::new(language, context);
    config_page(StatusCode::OK, page, Outcome::None)
}

pub async fn export(_: Administrator, Extension(context): Extension<Arc<Context>>) -> Response {
    let Some(revision) = &context.active else {
        return Redirect::to("/config").into_response();
    };
    let name = format!(
        "pointsman-config-rev-{}-{}.toml",
        revision.number,
        ZonedDateTime::now().date()
    );
    (
        [
            (CONTENT_TYPE, "text/plain; charset=utf-8".to_owned()),
            (
                CONTENT_DISPOSITION,
                format!("attachment; filename=\"{name}\""),
            ),
        ],
        revision.toml.clone(),
    )
        .into_response()
}

fn config_page(status: StatusCode, page: Page, outcome: Outcome) -> Response {
    page_with_form(status, page, outcome, None, None)
}

fn page_with_form(
    status: StatusCode,
    page: Page,
    outcome: Outcome,
    form: Option<ObjectForm>,
    ready: Option<Ready>,
) -> Response {
    let language = page.language;
    let active = page.context.active.as_deref();
    let revision = active.map(|active| {
        let time = words::time(language, &active.created_at);
        language.text_with(
            "configurator-active-revision",
            [
                ("number", active.number.to_string()),
                ("time", time),
                ("actor", active.actor_id.clone()),
            ],
        )
    });
    let (invalid_title, invalid) = match active {
        Some(active) if let Err(errors) = &active.config => (
            Some(language.text_with("configurator-invalid-title", [("count", errors.len())])),
            finding_lines(language, errors, &active.toml),
        ),
        _ => (None, Vec::new()),
    };
    let base_revision = active.map_or(0, |active| active.number);
    let (checklist, sections) = match editable(&page.context) {
        None => (Vec::new(), Vec::new()),
        Some(config) => (
            checklist(language, &config),
            sections::sections(&page, &config, form.as_ref()),
        ),
    };
    render(
        status,
        &ConfigPage {
            page,
            revision,
            checklist,
            path: path(language),
            ready,
            invalid_title,
            invalid,
            outcome,
            sections,
            base_revision,
            form,
        },
    )
}

/// The configuration that the forms start from: an empty one before the first
/// revision, none when the active revision is invalid.
fn editable(context: &Context) -> Option<Cow<'_, Config>> {
    match context.active {
        None => Some(Cow::Owned(Config::default())),
        Some(_) => context.config().map(Cow::Borrowed),
    }
}

fn has_object(config: &Config, kind: Kind) -> bool {
    !match kind {
        Kind::Destination => config.destinations.is_empty(),
        Kind::Queue => config.queues.is_empty(),
        Kind::Input => config.inputs.is_empty(),
        Kind::Entry => config.entries.is_empty(),
    }
}

fn is_complete(config: &Config) -> bool {
    Kind::ALL.into_iter().all(|kind| has_object(config, kind))
}

/// Empty once there is nothing left to do.
fn checklist(language: Language, config: &Config) -> Vec<ChecklistItem> {
    if is_complete(config) {
        return Vec::new();
    }
    let next = Kind::ALL
        .into_iter()
        .find(|kind| !has_object(config, *kind));
    let item = |kind: Kind| ChecklistItem {
        kind,
        text: language.text(&format!("firstrun-{}", kind.name())),
        is_done: has_object(config, kind),
        is_next: next == Some(kind),
    };
    Kind::ALL.into_iter().map(item).collect()
}

fn path(language: Language) -> Vec<PathStep> {
    let step = |kind: Kind| PathStep {
        title: language.text(&format!("configurator-{}-title", kind.name())),
        text: language.text(&format!("configurator-path-{}", kind.name())),
    };
    [Kind::Input, Kind::Queue, Kind::Entry, Kind::Destination]
        .map(step)
        .into()
}

/// Says that Pointsman is ready, when the change from `before` to `after` made it so.
fn ready(language: Language, before: &Config, after: &Config) -> Option<Ready> {
    let input = after.inputs.first()?;
    if is_complete(before) || !is_complete(after) {
        return None;
    }
    let queue = after.queues.iter().find(|queue| queue.id == input.queue)?;
    Some(Ready {
        text: language.text_with("firstrun-ready", [("input", input.name())]),
        queue_id: queue.id.clone(),
        link: language.text_with("firstrun-open-queue", [("queue", queue.label.as_str())]),
    })
}

fn message(language: Language, finding: &Finding) -> String {
    language.text_with(&finding.message_key(), finding.message_args())
}

fn finding_lines(language: Language, findings: &[Finding], text: &str) -> Vec<FindingLine> {
    let source: Vec<&str> = text.lines().collect();
    findings
        .iter()
        .map(|finding| {
            let message = message(language, finding);
            let text = match finding.line {
                None => message,
                Some(line) => {
                    let line = ("line", line.to_string());
                    if finding.path.is_empty() {
                        let args = [line, ("message", message)];
                        language.text_with("import-error-file-line", args)
                    } else {
                        let args = [line, ("key", finding.path.clone()), ("message", message)];
                        language.text_with("import-error-line", args)
                    }
                }
            };
            FindingLine {
                text,
                code: finding.code.as_str(),
                excerpt: finding
                    .line
                    .and_then(|line| Some((line, quote(source.get(line - 1)?)))),
            }
        })
        .collect()
}
