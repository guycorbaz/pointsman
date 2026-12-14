//! The stored file of a document.

use std::fs::File;
use std::sync::Arc;

use axum::Extension;
use axum::body::Body;
use axum::extract::{Path, Request, State};
use axum::http::header::{CACHE_CONTROL, CONTENT_DISPOSITION, CONTENT_TYPE};
use axum::http::{HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};
use tower_http::services::ServeFile;

use super::Server;
use super::page::{Context, Failure, Page, blocking, message};
use crate::auth::{self, Action, PersonActor, Scope};
use crate::i18n::Language;
use crate::store::{Error, Original, Place, Store};

/// The types a browser may show: the preview allow-list of `contract.yaml`. No other
/// type is ever served as itself, because some can run scripts as Pointsman.
const PREVIEWS: [(&str, &str, Preview); 6] = [
    ("pdf", "application/pdf", Preview::Document),
    ("jpg", "image/jpeg", Preview::Image),
    ("jpeg", "image/jpeg", Preview::Image),
    ("png", "image/png", Preview::Image),
    ("gif", "image/gif", Preview::Image),
    ("webp", "image/webp", Preview::Image),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Preview {
    Document,
    Image,
}

/// How a browser can show a file, by its name; `None` when it cannot.
pub fn preview(name: &str) -> Option<Preview> {
    allowed(name).map(|(_, preview)| preview)
}

fn allowed(name: &str) -> Option<(&'static str, Preview)> {
    let (_, extension) = name.rsplit_once('.')?;
    PREVIEWS
        .into_iter()
        .find(|(known, ..)| extension.eq_ignore_ascii_case(known))
        .map(|(_, content_type, preview)| (content_type, preview))
}

/// Whether the stored file can be opened and has the size that was taken.
pub fn is_readable(store: &Store, document_id: &str, size: u64) -> bool {
    File::open(store.documents_folder().join(document_id))
        .and_then(|file| file.metadata())
        .is_ok_and(|metadata| metadata.is_file() && metadata.len() == size)
}

/// An original that may be served.
struct Found {
    queue_id: String,
    name: String,
    original: Original,
    is_readable: bool,
}

impl Found {
    fn read(store: &Store, id: &str) -> Result<Option<Self>, Error> {
        let queue_id = match store.find_document(id)? {
            Some(Place::InQueue(document)) => document.queue_id,
            Some(Place::Discarded { queue_id, .. } | Place::Left(queue_id)) => queue_id,
            None => return Ok(None),
        };
        let Some((_, size, _)) = store.original(id)? else {
            return Ok(None);
        };
        let is_readable = is_readable(store, id, size);
        // After the file, which a purge deletes once it changed the state.
        Ok(store.original(id)?.map(|(name, _, original)| Self {
            queue_id,
            name,
            original,
            is_readable,
        }))
    }
}

/// The stored bytes, to show or to download, also after the document left its queue.
pub async fn serve(
    language: Language,
    person: PersonActor,
    State(server): State<Server>,
    Extension(context): Extension<Arc<Context>>,
    Path(id): Path<String>,
    request: Request,
) -> Result<Response, Failure> {
    let page = Page::new(language, context);
    let found = {
        let (store, id) = (server.store.clone(), id.clone());
        blocking(language, move || Found::read(&store, &id)).await?
    };
    let Some(found) = found else {
        return Ok(message(StatusCode::NOT_FOUND, page, "document-not-found"));
    };
    let scope = Scope::Queue(&found.queue_id);
    if !auth::may(person.actor(), Action::View, scope) {
        return Ok(StatusCode::FORBIDDEN.into_response());
    }

    if found.original == Original::Expired {
        return Ok(message(StatusCode::GONE, page, "original-expired-page"));
    }

    let path = server.store.documents_folder().join(&id);
    // Answers a request for a part of the file too, as PDF viewers send them.
    let served = if found.is_readable {
        ServeFile::new(path).try_call(request).await.ok()
    } else {
        None
    };
    let mut response = match served {
        Some(response)
            if response.status().is_success()
                || response.status() == StatusCode::NOT_MODIFIED
                || response.status() == StatusCode::RANGE_NOT_SATISFIABLE =>
        {
            response.map(Body::new)
        }
        _ => {
            tracing::error!(document_id = id, "the stored file cannot be read");
            let status = StatusCode::INTERNAL_SERVER_ERROR;
            return Ok(message(status, page, "queue-file-unreadable"));
        }
    };
    let (content_type, disposition) = match allowed(&found.name) {
        Some((content_type, _)) => (content_type, "inline"),
        None => ("application/octet-stream", "attachment"),
    };
    let headers = response.headers_mut();
    headers.insert(CONTENT_TYPE, HeaderValue::from_static(content_type));
    // Asked again each time, so that a browser shows no file that is gone.
    headers.insert(CACHE_CONTROL, HeaderValue::from_static("private, no-cache"));
    let disposition = content_disposition(disposition, &found.name);
    if let Ok(disposition) = HeaderValue::from_str(&disposition) {
        headers.insert(CONTENT_DISPOSITION, disposition);
    }
    Ok(response)
}

/// The header with the original name (RFC 6266): in ASCII for old programs, then
/// percent-encoded.
fn content_disposition(kind: &str, name: &str) -> String {
    let plain: String = name
        .chars()
        .map(|c| match c {
            'a'..='z' | 'A'..='Z' | '0'..='9' | '.' | '-' | '_' | ' ' => c,
            _ => '_',
        })
        .collect();
    let encoded: String = name
        .bytes()
        .map(|byte| match byte {
            b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' | b'.' | b'-' | b'_' => {
                char::from(byte).to_string()
            }
            _ => format!("%{byte:02X}"),
        })
        .collect();
    format!("{kind}; filename=\"{plain}\"; filename*=UTF-8''{encoded}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_allowed_types_have_a_preview() {
        for name in [
            "a.pdf", "a.PDF", "a.b.Jpeg", "a.jpg", "a.png", "a.gif", "a.webp",
        ] {
            assert!(preview(name).is_some(), "{name}");
        }
        for name in [
            "a.svg",
            "a.html",
            "a.docx",
            "a.tiff",
            "pdf",
            "a.pdf.exe",
            "a.",
        ] {
            assert_eq!(preview(name), None, "{name}");
        }
    }

    #[test]
    fn a_name_cannot_break_out_of_its_header() {
        assert_eq!(
            content_disposition("inline", "a\"; x=\r\né.pdf"),
            "inline; filename=\"a__ x____.pdf\"; filename*=UTF-8''a%22%3B%20x%3D%0D%0A%C3%A9.pdf"
        );
    }
}
