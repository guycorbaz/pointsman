//! What every page shares: the language, the active revision, the error page.

use std::convert::Infallible;
use std::fmt::Display;
use std::sync::Arc;

use askama::Template;
use axum::extract::FromRequestParts;
use axum::http::header::{ACCEPT_LANGUAGE, VARY};
use axum::http::request::Parts;
use axum::http::{HeaderMap, StatusCode};
use axum::response::{Html, IntoResponse, Response};

use crate::i18n::Language;
use crate::store::Revision;

/// The model of `layout.html`.
pub struct Page {
    pub language: Language,
    pub active: Option<Arc<Revision>>,
}

impl Page {
    pub fn version(&self) -> String {
        self.language
            .text_with("app-version", [("version", super::VERSION)])
    }

    pub fn is_invalid(&self) -> bool {
        self.active
            .as_ref()
            .is_some_and(|revision| revision.config.is_err())
    }
}

impl<S: Sync> FromRequestParts<S> for Language {
    type Rejection = Infallible;

    async fn from_request_parts(parts: &mut Parts, _state: &S) -> Result<Self, Infallible> {
        Ok(language(&parts.headers))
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
        // The active revision is unknown here: reading it may be what failed.
        let page = Page {
            language: self.language,
            active: None,
        };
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
