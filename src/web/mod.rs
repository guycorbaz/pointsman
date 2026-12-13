//! The web pages.

mod config;
mod file;
mod guard;
mod overview;
mod page;
mod queue;
mod words;

use std::sync::Arc;

use axum::extract::{DefaultBodyLimit, FromRef, Path, Request, State};
use axum::http::header::{CONTENT_SECURITY_POLICY, CONTENT_TYPE, X_CONTENT_TYPE_OPTIONS};
use axum::http::{HeaderName, HeaderValue, StatusCode};
use axum::middleware::{Next, from_fn, from_fn_with_state};
use axum::response::{IntoResponse, Redirect, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use jiff::Timestamp;
use rust_embed::RustEmbed;
use serde::Serialize;
use tower_http::set_header::SetResponseHeaderLayer;

use crate::auth::PersonActor;
use crate::i18n::Language;
use crate::intake::Monitor;
use crate::jobs::LONGEST_AGE;
use crate::store::{Error, Store};
use page::{Context, Failure, blocking};

const VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(RustEmbed)]
#[folder = "assets/"]
struct Assets;

/// What the handlers work with.
#[derive(Clone)]
pub struct Server {
    store: Arc<Store>,
    monitor: Monitor,
}

impl FromRef<Server> for Arc<Store> {
    fn from_ref(server: &Server) -> Self {
        server.store.clone()
    }
}

pub fn router(store: Arc<Store>, monitor: Monitor) -> Router {
    let server = Server { store, monitor };
    let always = |name: HeaderName, value| {
        SetResponseHeaderLayer::overriding(name, HeaderValue::from_static(value))
    };
    Router::new()
        .route("/", get(overview::show))
        .route("/queues/{id}", get(queue::show))
        .route("/queues/{id}/documents", get(queue::list))
        .route("/documents/{id}", get(queue::show_document))
        .route("/documents/{id}/file", get(file::serve))
        .route("/documents/{id}/claim", post(queue::claim))
        .route("/documents/{id}/skip", post(queue::skip))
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
        .route(
            "/config/settings",
            get(config::open_settings).post(config::save_settings),
        )
        .route("/config/{kind}", get(config::leave).post(config::add))
        // `GET /config/{kind}/new` too: see `config::open`.
        .route(
            "/config/{kind}/{id}",
            get(config::open).post(config::change),
        )
        .route(
            "/config/{kind}/{id}/remove",
            get(config::leave).post(config::remove),
        )
        .route(
            "/config/{kind}/{id}/move",
            get(config::leave).post(config::shift),
        )
        .fallback(|| async { StatusCode::NOT_FOUND })
        .layer(from_fn(guard::same_origin_only))
        .layer(from_fn_with_state(server.clone(), with_context))
        // Read-only, so outside the two layers above.
        .route("/health", get(health))
        .route("/assets/{*path}", get(asset))
        .with_state(server)
        // Added last, so that they also cover the 403, 404 and 405 answers.
        .layer(always(
            CONTENT_SECURITY_POLICY,
            "default-src 'self'; frame-ancestors 'self'",
        ))
        .layer(always(X_CONTENT_TYPE_OPTIONS, "nosniff"))
}

/// Loads the state a page shows; while there is no revision, sends every page to `/config`.
async fn with_context(
    language: Language,
    person: PersonActor,
    State(server): State<Server>,
    mut request: Request,
    next: Next,
) -> Result<Response, Failure> {
    let context = blocking(language, move || Context::load(&server, person.actor())).await?;
    let path = request.uri().path();
    let is_config = path == "/config" || path.starts_with("/config/");
    if context.active.is_none() && request.method().is_safe() && !is_config {
        return Ok(Redirect::to("/config").into_response());
    }
    request.extensions_mut().insert(Arc::new(context));
    Ok(next.run(request).await)
}

#[derive(Serialize)]
struct Health {
    status: &'static str,
    version: &'static str,
    /// UTC, RFC 3339.
    snapshot_last_ok_at: Option<String>,
}

/// 503 only when the database cannot be read: anything less would restart a container
/// that a restart does not help.
async fn health(language: Language, State(store): State<Arc<Store>>) -> Response {
    match blocking(language, move || health_at(&store, Timestamp::now())).await {
        Ok(health) => Json(health).into_response(),
        Err(_) => {
            let health = Health {
                status: "degraded",
                version: VERSION,
                snapshot_last_ok_at: None,
            };
            (StatusCode::SERVICE_UNAVAILABLE, Json(health)).into_response()
        }
    }
}

fn health_at(store: &Store, now: Timestamp) -> Result<Health, Error> {
    let active = store.active()?;
    let history = store.snapshot_history()?;
    let is_enabled = active.is_some_and(|revision| revision.settings().1.enabled);
    // Without any snapshot yet, the first one is due as long after the beginning.
    let since = history.last_ok.or(history.beginning);
    let is_late = since.is_some_and(|since| now.duration_since(since) > LONGEST_AGE);
    Ok(Health {
        status: if is_enabled && is_late {
            "degraded"
        } else {
            "ok"
        },
        version: VERSION,
        snapshot_last_ok_at: history.last_ok.map(|time| format!("{time:.3}")),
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
