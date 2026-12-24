//! The web pages.

mod banner;
mod condition;
mod config;
mod discard;
mod file;
mod folders;
mod guard;
mod incidents;
mod moves;
mod original;
mod overview;
mod page;
mod queue;
mod routing;
mod take_back;
mod undo;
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
use crate::intake::{Monitor, Space};
use crate::jobs::LONGEST_AGE;
use crate::routing::{Activity, Desk};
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
    desk: Desk,
}

impl FromRef<Server> for Arc<Store> {
    fn from_ref(server: &Server) -> Self {
        server.store.clone()
    }
}

pub fn router(store: Arc<Store>, monitor: Monitor, desk: Desk) -> Router {
    let server = Server {
        store,
        monitor,
        desk,
    };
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
        .route("/documents/{id}/folders", get(folders::search))
        .route("/documents/{id}/route", post(routing::choose))
        .route("/documents/{id}/move", post(moves::choose))
        .route("/documents/{id}/send-back", post(moves::send_back))
        .route(
            "/documents/{id}/discard",
            get(discard::ask).post(discard::confirm),
        )
        .route(
            "/documents/{id}/copies/{copy_id}/remove",
            post(routing::remove_copy),
        )
        .route("/routings/{id}", get(routing::show))
        .route("/routings/{id}/undo", get(undo::ask).post(undo::confirm))
        .route("/discards/{id}", get(discard::show))
        .route("/discards/{id}/return", post(discard::take_back))
        .route("/history", get(routing::history))
        .route("/incidents", get(incidents::list))
        .route("/incidents/{id}/settle", post(incidents::settle))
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
        .route("/config/mail/password", post(config::set_password))
        .route("/config/mail/test", post(config::send_test))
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

/// Without any name, path, label or id.
#[derive(Serialize)]
struct Health {
    status: &'static str,
    version: &'static str,
    executor: &'static str,
    /// Seconds.
    oldest_running_routing_s: Option<u64>,
    config: Option<&'static str>,
    intake: Option<&'static str>,
    /// UTC, RFC 3339.
    snapshot_last_ok_at: Option<String>,
    free_mb: Option<u64>,
    /// File operations that passed their deadline and still hang. They do not change the
    /// status.
    abandoned_operations: usize,
}

/// 503 only when the database cannot be read or nothing will be routed until the next
/// start: anything less would restart a container that a restart does not help.
async fn health(language: Language, State(server): State<Server>) -> Response {
    let routing = server.desk.health();
    let mut health = Health {
        status: "degraded",
        version: VERSION,
        executor: match routing.activity {
            Activity::Idle => "idle",
            Activity::Running => "running",
            Activity::Stalled | Activity::Over => "stalled",
        },
        oldest_running_routing_s: routing.running.map(|(_, age)| age.as_secs()),
        config: None,
        intake: None,
        snapshot_last_ok_at: None,
        free_mb: None,
        abandoned_operations: routing.abandoned,
    };
    let read = blocking(language, move || health_at(&server, Timestamp::now()));
    let is_readable = match read.await {
        Ok(stored) => {
            let is_ok = stored.is_ok && health.executor != "stalled";
            health = Health {
                status: if is_ok { "ok" } else { "degraded" },
                config: Some(stored.config),
                intake: Some(stored.intake),
                snapshot_last_ok_at: stored.snapshot_last_ok.map(|time| format!("{time:.3}")),
                free_mb: stored.free_mb,
                ..health
            };
            true
        }
        Err(_) => false,
    };
    let status = if is_readable && routing.activity != Activity::Over {
        StatusCode::OK
    } else {
        StatusCode::SERVICE_UNAVAILABLE
    };
    (status, Json(health)).into_response()
}

/// What `/health` reads from the database and the disk.
struct Stored {
    is_ok: bool,
    config: &'static str,
    intake: &'static str,
    snapshot_last_ok: Option<Timestamp>,
    free_mb: Option<u64>,
}

fn health_at(server: &Server, now: Timestamp) -> Result<Stored, Error> {
    const MIB: u64 = 1024 * 1024;

    let active = server.store.active()?;
    let history = server.store.snapshot_history()?;
    let is_enabled = active
        .as_ref()
        .is_some_and(|revision| revision.settings().1.enabled);
    // Without any snapshot yet, the first one is due as long after the beginning.
    let since = history.last_ok.or(history.beginning);
    let is_late = is_enabled && since.is_some_and(|since| now.duration_since(since) > LONGEST_AGE);

    let config = active.as_ref().map(|revision| &revision.config);
    let is_paused = |config| matches!(server.monitor.space(config), Space::Paused { .. });
    // Without a configuration there is nothing to take yet: nothing is wrong.
    let (config, intake, is_paused) = match config {
        None => ("none", "paused_config", false),
        Some(Err(_)) => ("invalid", "paused_config", true),
        Some(Ok(config)) if is_paused(config) => ("valid", "paused_low_space", true),
        Some(Ok(_)) => ("valid", "running", false),
    };

    Ok(Stored {
        is_ok: !is_paused && !is_late,
        config,
        intake,
        snapshot_last_ok: history.last_ok,
        free_mb: server.monitor.free_space().ok().map(|free| free / MIB),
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
