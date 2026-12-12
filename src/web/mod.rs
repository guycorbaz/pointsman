//! The web pages.

mod config;
mod guard;
mod page;

use std::sync::Arc;

use askama::Template;
use axum::extract::{DefaultBodyLimit, Path, Request, State};
use axum::http::header::{CONTENT_SECURITY_POLICY, CONTENT_TYPE, X_CONTENT_TYPE_OPTIONS};
use axum::http::{HeaderName, HeaderValue, StatusCode};
use axum::middleware::{Next, from_fn, from_fn_with_state};
use axum::response::{IntoResponse, Redirect, Response};
use axum::routing::{get, post};
use axum::{Extension, Json, Router};
use rust_embed::RustEmbed;
use serde::Serialize;
use tower_http::set_header::SetResponseHeaderLayer;

use crate::i18n::Language;
use crate::store::{Revision, Store};
use page::{Failure, Page, blocking, render};

const VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(RustEmbed)]
#[folder = "assets/"]
struct Assets;

pub fn router(store: Arc<Store>) -> Router {
    let always = |name: HeaderName, value| {
        SetResponseHeaderLayer::overriding(name, HeaderValue::from_static(value))
    };
    Router::new()
        .route("/", get(home))
        .route("/config", get(config::show))
        .route("/config/export", get(config::export))
        .route(
            "/config/import",
            // The handler counts the bytes itself, to answer with a page.
            post(config::check_import).layer(DefaultBodyLimit::disable()),
        )
        .route(
            "/config/import/confirm",
            post(config::confirm_import).layer(DefaultBodyLimit::max(config::CONFIRM_LIMIT)),
        )
        .fallback(|| async { StatusCode::NOT_FOUND })
        .layer(from_fn(guard::same_origin_only))
        .layer(from_fn_with_state(store.clone(), with_active_revision))
        // Read-only, so outside the two layers above.
        .route("/health", get(health))
        .route("/assets/{*path}", get(asset))
        .with_state(store)
        // Added last, so that they also cover the 403, 404 and 405 answers.
        .layer(always(
            CONTENT_SECURITY_POLICY,
            "default-src 'self'; frame-ancestors 'self'",
        ))
        .layer(always(X_CONTENT_TYPE_OPTIONS, "nosniff"))
}

/// The revision a request runs with, put there by `with_active_revision`.
#[derive(Clone)]
struct Active(Option<Arc<Revision>>);

/// Loads the active revision; while there is none, sends every page to `/config`.
async fn with_active_revision(
    language: Language,
    State(store): State<Arc<Store>>,
    mut request: Request,
    next: Next,
) -> Result<Response, Failure> {
    let active = blocking(language, move || store.active()).await?;
    let path = request.uri().path();
    let is_config = path == "/config" || path.starts_with("/config/");
    if active.is_none() && request.method().is_safe() && !is_config {
        return Ok(Redirect::to("/config").into_response());
    }
    request.extensions_mut().insert(Active(active));
    Ok(next.run(request).await)
}

#[derive(Template)]
#[template(path = "home.html")]
struct Home {
    page: Page,
}

async fn home(language: Language, Extension(Active(active)): Extension<Active>) -> Response {
    let page = Page { language, active };
    render(StatusCode::OK, &Home { page })
}

#[derive(Serialize)]
struct Health {
    status: &'static str,
    version: &'static str,
}

async fn health() -> Json<Health> {
    Json(Health {
        status: "ok",
        version: VERSION,
    })
}

async fn asset(Path(path): Path<String>) -> Response {
    match Assets::get(&path) {
        Some(file) => {
            let content_type = file.metadata.mimetype().to_owned();
            ([(CONTENT_TYPE, content_type)], file.data).into_response()
        }
        None => StatusCode::NOT_FOUND.into_response(),
    }
}

#[cfg(test)]
mod tests;
