//! The import of a configuration file, in two steps.

use std::sync::Arc;

use axum::Extension;
use axum::extract::multipart::{Multipart, MultipartError, MultipartRejection};
use axum::extract::rejection::FormRejection;
use axum::extract::{Form, State};
use axum::http::StatusCode;
use axum::response::Response;
use serde::Deserialize;

use super::{
    Administrator, FindingLine, Outcome, config_page, editable, finding_lines, message,
    page_with_form, ready,
};
use crate::config::{self, Checked, Code, Finding, IMPORT_LIMIT};
use crate::i18n::Language;
use crate::store::{Activation, ActivationError, Error, Source, Store};
use crate::web::Server;
use crate::web::page::{Context, Failure, Page, blocking};

/// Largest confirmation form, in bytes. The form carries the canonical text, which
/// must pass whenever the check accepted the file: the defaults written out make a
/// dense file about ten times longer, and the percent-encoding up to three times,
/// six times for a line end.
pub const CONFIRM_LIMIT: usize = 64 * IMPORT_LIMIT;

/// How much of a file that is too large is still received, and dropped. A browser
/// shows no answer before its upload ends, only a broken connection.
const DRAIN_LIMIT: usize = 256 * IMPORT_LIMIT;

/// A checked file that waits for its confirmation.
pub struct ValidImport {
    pub counts: Vec<String>,
    pub warnings_title: Option<String>,
    pub warnings: Vec<FindingLine>,
    /// What the purges will delete, when the file makes them delete earlier.
    pub purge_warning: Vec<String>,
    pub toml: String,
    pub base_revision: i64,
}

/// First step of the import: checks the file and stores nothing.
pub async fn check_import(
    language: Language,
    _: Administrator,
    State(store): State<Arc<Store>>,
    Extension(context): Extension<Arc<Context>>,
    form: Result<Multipart, MultipartRejection>,
) -> Result<Response, Failure> {
    let page = Page::new(language, context);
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
                reload: None,
            };
            return Ok(config_page(StatusCode::PAYLOAD_TOO_LARGE, page, outcome));
        }
    };
    blocking(language, move || check_file(&store, page, &bytes)).await
}

fn no_file(page: Page) -> Response {
    let outcome = Outcome::Problem {
        text: page.language.text("import-no-file"),
        reload: None,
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

fn check_file(store: &Store, page: Page, bytes: &[u8]) -> Result<Response, Error> {
    let language = page.language;
    let checked = config::decode(bytes)
        .map_err(|finding| vec![finding])
        .and_then(|text| Ok((text, config::parse_toml(text, store.data_folders())?)));
    let (text, mut checked) = match checked {
        Ok(checked) => checked,
        Err(errors) => {
            // Lossy, only to quote the lines: a file that is not UTF-8 has errors too.
            return Ok(refused(page, &errors, &String::from_utf8_lossy(bytes)));
        }
    };
    let toml = config::to_canonical_toml(&checked.config);
    if page
        .context
        .active
        .as_ref()
        .is_some_and(|active| active.toml == toml)
    {
        let text = language.text("import-no-change");
        return Ok(config_page(StatusCode::OK, page, Outcome::done(text)));
    }
    let in_use = store.removed_in_use(&checked.config)?;
    if !in_use.is_empty() {
        return Ok(refused(page, &in_use, text));
    }
    config::check_folders(&mut checked);
    let Checked {
        config, warnings, ..
    } = checked;
    let purge_warning = store.purge_warning(&config)?;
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
        purge_warning: purge_warning.map_or_else(Vec::new, |it| it.texts(language).into()),
        toml,
        base_revision: page
            .context
            .active
            .as_ref()
            .map_or(0, |active| active.number),
    };
    Ok(config_page(StatusCode::OK, page, Outcome::Valid(valid)))
}

#[derive(Deserialize)]
pub struct Confirmation {
    toml: String,
    base_revision: i64,
    confirm_purge: Option<String>,
}

/// Second step of the import: checks the text again and activates it.
pub async fn confirm_import(
    language: Language,
    Administrator(actor): Administrator,
    State(server): State<Server>,
    Extension(context): Extension<Arc<Context>>,
    form: Result<Form<Confirmation>, FormRejection>,
) -> Result<Response, Failure> {
    let Ok(Form(Confirmation {
        toml,
        base_revision,
        confirm_purge,
    })) = form
    else {
        return Ok(no_file(Page::new(language, context)));
    };
    blocking(language, move || {
        let (store, source, base) = (&server.store, Source::Import, Some(base_revision));
        let result = if confirm_purge.as_deref() == Some("yes") {
            store.activate_confirmed(&toml, source, base, &actor)
        } else {
            store.activate_revision(&toml, source, base, &actor)
        };
        let current = Context::load(&server, actor.actor())?;
        let page = Page::new(language, Arc::new(current));
        Ok(match result {
            Ok(Activation::Added { number }) => {
                let number = [("number", number.to_string())];
                let done = Outcome::done(language.text_with("import-done", number));
                let before = editable(&context);
                let after = page.context.config();
                let ready = before
                    .zip(after)
                    .and_then(|(before, after)| ready(language, &before, after));
                page_with_form(StatusCode::OK, page, done, None, ready)
            }
            Ok(Activation::Unchanged { .. }) => {
                let text = language.text("import-no-change");
                config_page(StatusCode::OK, page, Outcome::done(text))
            }
            Err(ActivationError::Refused(findings)) => refused(page, &findings, &toml),
            // The first step again, which asks.
            Err(ActivationError::Unconfirmed(_)) => {
                return check_file(&server.store, page, toml.as_bytes());
            }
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
            reload: Some("/config".to_owned()),
        };
        return config_page(StatusCode::CONFLICT, page, outcome);
    }
    let outcome = Outcome::Errors {
        title: language.text_with("import-errors-title", [("count", findings.len())]),
        errors: finding_lines(language, findings, text),
    };
    config_page(StatusCode::UNPROCESSABLE_ENTITY, page, outcome)
}
