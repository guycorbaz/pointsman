//! Refuses the changes that another site sends through a visitor's browser.

use std::sync::Arc;

use axum::Extension;
use axum::extract::Request;
use axum::http::header::{HOST, ORIGIN};
use axum::http::uri::Authority;
use axum::http::{HeaderMap, StatusCode, Uri};
use axum::middleware::Next;
use axum::response::Response;

use super::page::{Context, Page, message};
use crate::i18n::Language;

const CROSS_SITE: &str = "cross-site";

pub async fn same_origin_only(
    language: Language,
    Extension(context): Extension<Arc<Context>>,
    request: Request,
    next: Next,
) -> Response {
    if !request.method().is_safe() && is_foreign(request.headers()) {
        tracing::warn!("a change sent by another site was refused");
        return message(
            StatusCode::FORBIDDEN,
            Page::new(language, context),
            "request-cross-site-refused",
        );
    }
    next.run(request).await
}

/// A client that sends neither header is not a browser, so nobody abuses it.
fn is_foreign(headers: &HeaderMap) -> bool {
    if headers
        .get("sec-fetch-site")
        .is_some_and(|site| site == CROSS_SITE)
    {
        return true;
    }
    let Some(origin) = headers.get(ORIGIN) else {
        return false;
    };
    let origin = origin.to_str().ok().and_then(parse_origin);
    let host = headers.get(HOST).and_then(|host| host.to_str().ok());
    match (origin, host.and_then(|host| host.parse().ok())) {
        (Some((origin, default_port)), Some(host)) => !same_host(&origin, &host, default_port),
        // `Origin: null`, or a header no browser sends.
        _ => true,
    }
}

fn parse_origin(origin: &str) -> Option<(Authority, u16)> {
    let origin: Uri = origin.parse().ok()?;
    let default_port = match origin.scheme_str()? {
        "http" => 80,
        "https" => 443,
        _ => return None,
    };
    Some((origin.authority()?.clone(), default_port))
}

/// Another port is another host: one machine often runs several applications.
fn same_host(a: &Authority, b: &Authority, default_port: u16) -> bool {
    let port = |authority: &Authority| authority.port_u16().unwrap_or(default_port);
    a.host().eq_ignore_ascii_case(b.host()) && port(a) == port(b)
}

#[cfg(test)]
mod tests {
    use axum::http::HeaderValue;

    use super::*;

    fn foreign(values: &[(&'static str, &'static str)]) -> bool {
        let mut headers = HeaderMap::new();
        for (name, value) in values {
            headers.insert(*name, HeaderValue::from_static(value));
        }
        is_foreign(&headers)
    }

    #[test]
    fn a_page_of_pointsman_is_not_foreign() {
        for values in [
            &[("host", "nas:8080")][..],
            &[("host", "nas:8080"), ("origin", "http://nas:8080")],
            &[("host", "NAS"), ("origin", "http://nas")],
            &[("host", "nas:80"), ("origin", "http://nas")],
            &[("host", "nas"), ("origin", "https://nas:443")],
            &[("host", "[::1]:8080"), ("origin", "http://[::1]:8080")],
            &[
                ("host", "nas"),
                ("origin", "http://nas"),
                ("sec-fetch-site", "same-origin"),
            ],
        ] {
            assert!(!foreign(values), "{values:?}");
        }
    }

    #[test]
    fn another_site_is_foreign() {
        for values in [
            &[("host", "nas"), ("sec-fetch-site", "cross-site")][..],
            &[
                ("host", "nas"),
                ("origin", "http://nas"),
                ("sec-fetch-site", "cross-site"),
            ],
            &[("host", "nas"), ("origin", "http://example.org")],
            &[("host", "nas:8080"), ("origin", "http://nas:9000")],
            &[("host", "nas:8080"), ("origin", "http://nas")],
            &[("host", "nas"), ("origin", "null")],
            &[("host", "nas"), ("origin", "http://nas.example.org")],
            &[("origin", "http://nas")],
        ] {
            assert!(foreign(values), "{values:?}");
        }
    }
}
