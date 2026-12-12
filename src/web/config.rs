//! The `/config` page: import in two steps, export.

use std::sync::Arc;

use askama::Template;
use axum::Extension;
use axum::extract::multipart::{Multipart, MultipartError, MultipartRejection};
use axum::extract::rejection::FormRejection;
use axum::extract::{Form, FromRequestParts, State};
use axum::http::StatusCode;
use axum::http::header::{CONTENT_DISPOSITION, CONTENT_TYPE};
use axum::http::request::Parts;
use axum::response::{IntoResponse, Redirect, Response};
use jiff::tz::TimeZone;
use jiff::{Timestamp, ZonedDateTime};
use serde::Deserialize;

use super::Active;
use super::page::{Failure, Page, blocking, render};
use crate::auth::{self, Action, ConfigActor, PersonActor, Scope};
use crate::config::{self, Checked, Code, Finding, IMPORT_LIMIT, quote};
use crate::i18n::Language;
use crate::store::{Activation, ActivationError, Error, Source, Store};

/// Largest confirmation form, in bytes. The form carries the canonical text, which
/// must pass whenever the check accepted the file: the defaults written out make a
/// dense file about ten times longer, and the percent-encoding up to three times,
/// six times for a line end.
pub const CONFIRM_LIMIT: usize = 64 * IMPORT_LIMIT;

/// How much of a file that is too large is still received, and dropped. A browser
/// shows no answer before its upload ends, only a broken connection.
const DRAIN_LIMIT: usize = 256 * IMPORT_LIMIT;

#[derive(Template)]
#[template(path = "config.html")]
struct ConfigPage {
    page: Page,
    /// The active revision in words.
    revision: Option<String>,
    invalid_title: Option<String>,
    invalid: Vec<FindingLine>,
    outcome: Outcome,
}

/// What the last request did, shown at the top of the page.
enum Outcome {
    None,
    Problem {
        text: String,
        reload: bool,
    },
    Errors {
        title: String,
        errors: Vec<FindingLine>,
    },
    Done {
        text: String,
    },
    Valid(ValidImport),
}

/// A checked file that waits for its confirmation.
struct ValidImport {
    counts: Vec<String>,
    warnings_title: Option<String>,
    warnings: Vec<FindingLine>,
    toml: String,
    base_revision: i64,
}

struct FindingLine {
    text: String,
    code: &'static str,
    /// The line of the file, with its number.
    excerpt: Option<(usize, String)>,
}

/// Until users exist, every request is the one local person's.
impl<S: Sync> FromRequestParts<S> for PersonActor {
    type Rejection = std::convert::Infallible;

    async fn from_request_parts(_: &mut Parts, _: &S) -> Result<Self, Self::Rejection> {
        Ok(Self::local())
    }
}

/// The actor of a request that may read and change the configuration.
pub struct Administrator(ConfigActor);

impl<S: Sync> FromRequestParts<S> for Administrator {
    type Rejection = StatusCode;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, StatusCode> {
        let Ok(person) = PersonActor::from_request_parts(parts, state).await;
        let actor = ConfigActor::from(person);
        if auth::may(&actor, Action::Configure, Scope::Install) {
            Ok(Self(actor))
        } else {
            Err(StatusCode::FORBIDDEN)
        }
    }
}

pub async fn show(
    language: Language,
    _: Administrator,
    Extension(Active(active)): Extension<Active>,
) -> Response {
    let page = Page { language, active };
    config_page(StatusCode::OK, page, Outcome::None)
}

pub async fn export(_: Administrator, Extension(Active(active)): Extension<Active>) -> Response {
    let Some(revision) = active else {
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

/// First step of the import: checks the file and stores nothing.
pub async fn check_import(
    language: Language,
    _: Administrator,
    State(store): State<Arc<Store>>,
    Extension(Active(active)): Extension<Active>,
    form: Result<Multipart, MultipartRejection>,
) -> Result<Response, Failure> {
    let page = Page { language, active };
    let upload = match form {
        Ok(form) => read_upload(form).await.unwrap_or(Upload::Missing),
        Err(_) => Upload::Missing,
    };
    let bytes = match upload {
        Upload::File(bytes) => bytes,
        Upload::Missing => return Ok(no_file(page)),
        Upload::TooLarge => {
            let outcome = Outcome::Problem {
                text: language.text("import-too-large"),
                reload: false,
            };
            return Ok(config_page(StatusCode::PAYLOAD_TOO_LARGE, page, outcome));
        }
    };
    blocking(language, move || {
        Ok::<_, Error>(check_file(&store, page, &bytes))
    })
    .await
}

fn no_file(page: Page) -> Response {
    let outcome = Outcome::Problem {
        text: page.language.text("import-no-file"),
        reload: false,
    };
    config_page(StatusCode::BAD_REQUEST, page, outcome)
}

enum Upload {
    File(Vec<u8>),
    Missing,
    TooLarge,
}

async fn read_upload(mut form: Multipart) -> Result<Upload, MultipartError> {
    while let Some(mut field) = form.next_field().await? {
        if field.name() != Some("file") {
            continue;
        }
        // What a browser sends when no file was chosen.
        let unnamed = field.file_name().is_none_or(str::is_empty);
        let mut bytes = Vec::new();
        let mut received = 0;
        while let Some(chunk) = field.chunk().await? {
            received += chunk.len();
            if received <= IMPORT_LIMIT {
                bytes.extend_from_slice(&chunk);
            } else {
                bytes = Vec::new();
            }
            if received > DRAIN_LIMIT {
                break;
            }
        }
        return Ok(if received > IMPORT_LIMIT {
            Upload::TooLarge
        } else if unnamed && bytes.is_empty() {
            Upload::Missing
        } else {
            Upload::File(bytes)
        });
    }
    Ok(Upload::Missing)
}

fn check_file(store: &Store, page: Page, bytes: &[u8]) -> Response {
    let language = page.language;
    let checked = config::decode(bytes)
        .map_err(|finding| vec![finding])
        .and_then(|text| Ok((text, config::parse_toml(text, store.data_folders())?)));
    let (text, mut checked) = match checked {
        Ok(checked) => checked,
        Err(errors) => {
            // Lossy, only to quote the lines: a file that is not UTF-8 has errors too.
            return refused(page, &errors, &String::from_utf8_lossy(bytes));
        }
    };
    let toml = config::to_canonical_toml(&checked.config);
    if page
        .active
        .as_ref()
        .is_some_and(|active| active.toml == toml)
    {
        let text = language.text("import-no-change");
        return config_page(StatusCode::OK, page, Outcome::Done { text });
    }
    config::check_folders(&mut checked);
    let Checked {
        config, warnings, ..
    } = checked;
    let count = |key, count: usize| language.text_with(key, [("count", count)]);
    let valid = ValidImport {
        counts: vec![
            count("import-count-inputs", config.inputs.len()),
            count("import-count-destinations", config.destinations.len()),
            count("import-count-queues", config.queues.len()),
            count("import-count-entries", config.entries.len()),
        ],
        warnings_title: (!warnings.is_empty())
            .then(|| count("import-warnings-title", warnings.len())),
        warnings: finding_lines(language, &warnings, text),
        toml,
        base_revision: page.active.as_ref().map_or(0, |active| active.number),
    };
    config_page(StatusCode::OK, page, Outcome::Valid(valid))
}

#[derive(Deserialize)]
pub struct Confirmation {
    toml: String,
    base_revision: i64,
}

/// Second step of the import: checks the text again and activates it.
pub async fn confirm_import(
    language: Language,
    Administrator(actor): Administrator,
    State(store): State<Arc<Store>>,
    Extension(Active(active)): Extension<Active>,
    form: Result<Form<Confirmation>, FormRejection>,
) -> Result<Response, Failure> {
    let Ok(Form(Confirmation {
        toml,
        base_revision,
    })) = form
    else {
        return Ok(no_file(Page { language, active }));
    };
    blocking(language, move || {
        let result = store.activate_revision(&toml, Source::Import, Some(base_revision), &actor);
        let page = Page {
            language,
            active: store.active()?,
        };
        let done = |text| Outcome::Done { text };
        Ok(match result {
            Ok(Activation::Added { number }) => {
                let number = [("number", number.to_string())];
                let text = language.text_with("import-done", number);
                config_page(StatusCode::OK, page, done(text))
            }
            Ok(Activation::Unchanged { .. }) => {
                let text = language.text("import-no-change");
                config_page(StatusCode::OK, page, done(text))
            }
            Err(ActivationError::Refused(findings)) => refused(page, &findings, &toml),
            Err(ActivationError::Store(error)) => return Err(error),
        })
    })
    .await
}

/// The page for an import that stored nothing because of `findings`.
fn refused(page: Page, findings: &[Finding], text: &str) -> Response {
    let language = page.language;
    if let [stale] = findings
        && stale.code == Code::RevisionStale
    {
        let outcome = Outcome::Problem {
            text: message(language, stale),
            reload: true,
        };
        return config_page(StatusCode::CONFLICT, page, outcome);
    }
    let outcome = Outcome::Errors {
        title: language.text_with("import-errors-title", [("count", findings.len())]),
        errors: finding_lines(language, findings, text),
    };
    config_page(StatusCode::UNPROCESSABLE_ENTITY, page, outcome)
}

fn config_page(status: StatusCode, page: Page, outcome: Outcome) -> Response {
    let language = page.language;
    let revision = page.active.as_ref().map(|active| {
        let time = local_time(language, &active.created_at, &TimeZone::system());
        language.text_with(
            "configurator-active-revision",
            [
                ("number", active.number.to_string()),
                ("time", time),
                ("actor", active.actor_id.clone()),
            ],
        )
    });
    let (invalid_title, invalid) = match page.active.as_deref() {
        Some(active) if let Err(errors) = &active.config => (
            Some(language.text_with("configurator-invalid-title", [("count", errors.len())])),
            finding_lines(language, errors, &active.toml),
        ),
        _ => (None, Vec::new()),
    };
    render(
        status,
        &ConfigPage {
            page,
            revision,
            invalid_title,
            invalid,
            outcome,
        },
    )
}

fn message(language: Language, finding: &Finding) -> String {
    let args = finding
        .args
        .iter()
        .map(|(name, value)| (*name, value.as_str()));
    language.text_with(&finding.message_key(), args)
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

/// A stored time in words, in the time zone of the container.
fn local_time(language: Language, stored: &str, zone: &TimeZone) -> String {
    let Ok(time) = stored.parse::<Timestamp>() else {
        return quote(stored);
    };
    let time = time.to_zoned_datetime(zone.clone());
    language.text_with(
        "date-time",
        [
            ("day", time.day().to_string()),
            ("month", format!("m{}", time.month())),
            ("year", time.year().to_string()),
            ("time", time.strftime("%H:%M").to_string()),
        ],
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_stored_time_is_shown_in_the_zone_of_the_container() {
        let zurich = TimeZone::get("Europe/Zurich").unwrap();
        for (language, zone, expected) in [
            (Language::English, &zurich, "1 Jan 2027, 00:30"),
            (Language::French, &zurich, "1 janv. 2027, 00:30"),
            (Language::English, &TimeZone::UTC, "31 Dec 2026, 23:30"),
            (Language::French, &TimeZone::UTC, "31 déc. 2026, 23:30"),
        ] {
            let shown = local_time(language, "2026-12-31T23:30:00.123Z", zone);
            assert_eq!(shown, expected);
        }
        assert_eq!(local_time(Language::English, "broken", &zurich), "broken");
    }
}
