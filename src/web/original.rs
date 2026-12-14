//! What the history tells of the original of a document: until when it is kept, and the way
//! to it.

use jiff::Timestamp;

use super::condition::Link;
use super::page::Page;
use super::{Server, file, words};
use crate::auth::Action;
use crate::store::{Error, Original};

/// The original of a document, as a page shows it.
pub struct Keeping {
    pub text: String,
    /// `None` once it expired, or when the person may not see it.
    pub open: Option<Link>,
    pub has_expired: bool,
}

impl Keeping {
    /// Empty when the document is not in the history any more.
    pub fn of(
        server: &Server,
        page: &Page,
        document_id: &str,
        queue_id: &str,
    ) -> Result<Option<Self>, Error> {
        let Some((name, _, original)) = server.store.original(document_id)? else {
            return Ok(None);
        };
        let has_expired = original == Original::Expired;
        let language = page.language;
        let text = match end(page, original) {
            _ if has_expired => language.text("original-expired"),
            None => language.text("original-kept"),
            Some(end) => {
                // The next purge comes later than now, whatever the end of the period.
                let date = words::date(language, end.max(Timestamp::now()));
                language.text_with("original-kept-until", [("date", date)])
            }
        };
        let may_open = !has_expired && page.may(Action::View, queue_id);
        Ok(Some(Self {
            text,
            open: may_open.then(|| Link {
                address: format!("/documents/{document_id}/file"),
                text: language.text(if file::preview(&name).is_some() {
                    "original-open"
                } else {
                    "original-download"
                }),
            }),
            has_expired,
        }))
    }
}

/// When the period of an original ends; `None` while no end is known, or the purges are off.
fn end(page: &Page, original: Original) -> Option<Timestamp> {
    let retention = page.context.config()?.retention()?;
    original.end(retention.originals)
}
