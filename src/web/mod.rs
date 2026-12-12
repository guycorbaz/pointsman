use askama::Template;
use axum::extract::Path;
use axum::http::header::{ACCEPT_LANGUAGE, CONTENT_SECURITY_POLICY, CONTENT_TYPE, VARY};
use axum::http::{HeaderMap, HeaderValue, StatusCode};
use axum::response::{Html, IntoResponse, Response};
use axum::routing::get;
use axum::{Json, Router};
use rust_embed::RustEmbed;
use serde::Serialize;
use tower_http::set_header::SetResponseHeaderLayer;

use crate::i18n::Language;

const VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(RustEmbed)]
#[folder = "assets/"]
struct Assets;

pub fn router() -> Router {
    Router::new()
        .route("/", get(home))
        .route("/health", get(health))
        .route("/assets/{*path}", get(asset))
        // Added last, so that it also covers the 404 and 405 answers.
        .layer(SetResponseHeaderLayer::overriding(
            CONTENT_SECURITY_POLICY,
            HeaderValue::from_static("default-src 'self'"),
        ))
}

#[derive(Template)]
#[template(path = "home.html")]
struct Home {
    language: Language,
}

async fn home(headers: HeaderMap) -> Result<impl IntoResponse, StatusCode> {
    let page = Home {
        language: language(&headers),
    };
    let html = page
        .render()
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    Ok(([(VARY, "Accept-Language")], Html(html)))
}

fn language(headers: &HeaderMap) -> Language {
    let values: Vec<&str> = headers
        .get_all(ACCEPT_LANGUAGE)
        .iter()
        .filter_map(|value| value.to_str().ok())
        .collect();
    Language::negotiate(&values.join(","))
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
mod tests {
    use axum::body::Body;
    use axum::http::Request;
    use http_body_util::BodyExt;
    use tower::ServiceExt;

    use super::*;

    async fn get(uri: &str, accept_language: Option<&str>) -> (StatusCode, HeaderMap, String) {
        let mut request = Request::get(uri);
        if let Some(value) = accept_language {
            request = request.header(ACCEPT_LANGUAGE, value);
        }
        let response = router()
            .oneshot(request.body(Body::empty()).unwrap())
            .await
            .unwrap();
        let (parts, body) = response.into_parts();
        let body = body.collect().await.unwrap().to_bytes();
        let body = String::from_utf8(body.to_vec()).unwrap();
        (parts.status, parts.headers, body)
    }

    #[tokio::test]
    async fn page_shows_the_name_and_version_in_english() {
        for accept_language in [None, Some("de"), Some("fr;q=0"), Some("fr;q=x")] {
            let (status, headers, body) = get("/", accept_language).await;
            assert_eq!(status, StatusCode::OK);
            assert_eq!(headers[CONTENT_TYPE], "text/html; charset=utf-8");
            assert_eq!(headers[VARY], "Accept-Language");
            assert!(body.contains(r#"<html lang="en">"#), "{body}");
            assert!(body.contains("<h1>Pointsman</h1>"), "{body}");
            assert!(body.contains(&format!("Version {VERSION}<")), "{body}");
            assert!(body.contains("sends each incoming file"), "{body}");
            assert!(!body.contains("Unknown localization"), "{body}");
        }
    }

    #[tokio::test]
    async fn page_is_french_for_a_french_browser() {
        let (status, headers, body) = get("/", Some("fr-CH, en;q=0.5")).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(headers[VARY], "Accept-Language");
        assert!(body.contains(r#"<html lang="fr">"#), "{body}");
        assert!(body.contains("<h1>Pointsman</h1>"), "{body}");
        assert!(body.contains(&format!("Version {VERSION}<")), "{body}");
        assert!(body.contains("envoie chaque fichier"), "{body}");
        assert!(!body.contains("Unknown localization"), "{body}");
    }

    #[tokio::test]
    async fn every_response_carries_the_content_security_policy() {
        for (uri, expected) in [
            ("/", StatusCode::OK),
            ("/health", StatusCode::OK),
            ("/assets/app.css", StatusCode::OK),
            ("/assets/missing.css", StatusCode::NOT_FOUND),
            ("/missing", StatusCode::NOT_FOUND),
        ] {
            let (status, headers, _) = get(uri, None).await;
            assert_eq!(status, expected, "{uri}");
            assert_eq!(
                headers[CONTENT_SECURITY_POLICY], "default-src 'self'",
                "{uri}"
            );
        }
    }

    #[tokio::test]
    async fn stylesheet_is_embedded_and_linked() {
        let (_, _, page) = get("/", None).await;
        assert!(page.contains(r#"href="/assets/app.css""#), "{page}");
        let (_, headers, _) = get("/assets/app.css", None).await;
        assert_eq!(headers[CONTENT_TYPE], "text/css");
    }

    #[tokio::test]
    async fn health_reports_ok_and_the_version() {
        let (status, headers, body) = get("/health", None).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(headers[CONTENT_TYPE], "application/json");
        assert_eq!(body, format!(r#"{{"status":"ok","version":"{VERSION}"}}"#));
    }
}
