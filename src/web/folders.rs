//! The folders of a destination, from which a person chooses one for a document.

use std::sync::Arc;

use askama::Template;
use axum::Extension;
use axum::extract::{Path, Query, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use serde::Deserialize;
use unicode_normalization::UnicodeNormalization;
use unicode_normalization::char::is_combining_mark;

use super::page::{Context, Failure, Page, blocking, render};
use super::{Server, condition, discard, queue, routing, take_back, words};
use crate::auth::Action;
use crate::config::{Config, Destination, Entry, quote};
use crate::i18n::{FluentValue, Language};
use crate::store::{CopyState, Delivered, Document, Error, Place, Spot, choosing, destinations};

/// How many of the folders chosen most recently come first.
const RECENT: usize = 5;

/// The model of `folder_list.html`.
pub struct FolderList {
    pub recent: Vec<FolderButton>,
    pub folders: Vec<FolderButton>,
    /// How many there are, or how many the search found.
    pub count: String,
    /// Why there is no list.
    pub notice: Option<String>,
}

pub struct FolderButton {
    /// As the disk told it: the form sends it back.
    pub value: String,
    pub name: String,
    pub running: String,
    /// That a copy of the document is there.
    pub delivered: Option<String>,
}

/// An entry that asks for a folder, and the destination that has it.
#[derive(Clone, Copy)]
pub struct Offer<'c> {
    entry: &'c Entry,
    destination: &'c Destination,
}

impl<'c> Offer<'c> {
    /// `None` when the entry asks for no folder.
    pub fn of(config: &'c Config, entry: &'c Entry) -> Option<Self> {
        let destination = choosing(config, entry)?;
        Some(Self { entry, destination })
    }
}

/// An entry whose folders are shown.
pub struct OpenEntry {
    pub search: String,
    /// The same text for an address.
    pub encoded_search: String,
    /// The subfolder that receives the copy.
    pub subfolder: Option<String>,
    /// What the page says of the place, for the form.
    pub into: String,
    pub list: FolderList,
}

impl OpenEntry {
    /// Reads the folders that an entry offers now. Blocks, at most until the deadline of a
    /// page.
    pub fn read(
        server: &Server,
        page: &Page,
        (document, copies): (&Document, &[Delivered]),
        offer: Offer,
        search: &str,
    ) -> Result<Self, Error> {
        let subfolder = offer.destination.subfolder.as_deref();
        Ok(Self {
            search: search.to_owned(),
            encoded_search: words::percent_encoded(search),
            subfolder: subfolder.map(|subfolder| {
                let subfolder = [("subfolder", quote(subfolder))];
                page.language.text_with("folder-into", subfolder)
            }),
            into: offer.destination.place(),
            list: list(server, page, (document, copies), offer, search)?,
        })
    }
}

fn list(
    server: &Server,
    page: &Page,
    (document, copies): (&Document, &[Delivered]),
    offer: Offer,
    search: &str,
) -> Result<FolderList, Error> {
    let Offer { entry, destination } = offer;
    let language = page.language;
    let at = ("destination", destination.name().to_owned());
    let mut names = match server.desk.folders(destination) {
        Ok(names) => names,
        Err(obstacle) => {
            let reason = ("reason", take_back::reason(language, &obstacle));
            return Ok(FolderList {
                recent: Vec::new(),
                folders: Vec::new(),
                count: String::new(),
                notice: Some(if has_other_entry(page, offer) {
                    language.text_with("folder-unavailable-others", [at, reason])
                } else {
                    language.text_with("folder-unavailable", [at, reason])
                }),
            });
        }
    };
    if names.is_empty() {
        // Without a marker, an unmounted share looks the same.
        let key = if destination.marker.is_some() {
            "folder-none"
        } else {
            "folder-none-unmarked"
        };
        return Ok(FolderList {
            recent: Vec::new(),
            folders: Vec::new(),
            count: language.text_with(key, [at]),
            notice: None,
        });
    }
    names.sort_by_cached_key(|name| (fold(name), name.clone()));
    let typed = fold(search);
    let button = |name: &String| {
        let spot = Spot {
            destination_id: destination.id.clone(),
            folder: Some(name.clone()),
        };
        let mut copies = copies.iter();
        let is_there = copies.any(|copy| copy.state != CopyState::Removed && copy.is_at(&spot));
        FolderButton {
            value: name.clone(),
            name: quote(name),
            running: condition::running(page, document, entry, Some(name)),
            delivered: is_there.then(|| language.text("folder-delivered")),
        }
    };
    let is_search = !typed.is_empty();
    let recent: Vec<FolderButton> = if is_search {
        Vec::new()
    } else {
        let recent = server.store.recent_folders(&destination.id)?;
        let recent = recent.iter().filter(|name| names.contains(name));
        recent.take(RECENT).map(button).collect()
    };
    let found = names.iter().filter(|name| has_words(&fold(name), &typed));
    let folders: Vec<FolderButton> = found.map(button).collect();
    let key = if is_search {
        "folder-found"
    } else {
        "folder-all"
    };
    let count = [
        ("count", FluentValue::from(folders.len())),
        ("destination", at.1.into()),
    ];
    Ok(FolderList {
        count: language.text_with(key, count),
        recent,
        folders,
        notice: None,
    })
}

/// Whether the queue has an entry that does not copy to the destination of this one.
fn has_other_entry(page: &Page, Offer { entry, destination }: Offer) -> bool {
    let mut offered = queue::offered(page, &entry.queue).into_iter();
    offered.any(|entry| !destinations(entry).any(|id| id == destination.id))
}

/// A text as the search compares it: without capitals and accents, and with a space for each
/// hyphen, underscore and dot.
fn fold(text: &str) -> String {
    let mut folded = String::with_capacity(text.len());
    let plain = text.nfkd().filter(|c| !is_combining_mark(*c));
    for c in plain.flat_map(char::to_lowercase) {
        match c {
            '-' | '_' | '.' | '\u{2010}'..='\u{2015}' => folded.push(' '),
            'œ' => folded.push_str("oe"),
            'æ' => folded.push_str("ae"),
            'ß' => folded.push_str("ss"),
            'ø' => folded.push('o'),
            'ł' => folded.push('l'),
            'đ' => folded.push('d'),
            // A capital may bring a mark of its own.
            c if is_combining_mark(c) => {}
            c => folded.push(c),
        }
    }
    folded.trim().to_owned()
}

/// Whether a folded name has every word of a folded search.
fn has_words(name: &str, words: &str) -> bool {
    words.split_whitespace().all(|word| name.contains(word))
}

/// The part of the page that a search replaces.
#[derive(Template)]
#[template(path = "folder_list.html")]
struct ListFragment {
    page: Page,
    list: FolderList,
}

#[derive(Deserialize)]
pub struct SearchQuery {
    entry: String,
    #[serde(default)]
    q: String,
}

/// The folders that match a search, for a page that has the document. When the page is out of
/// date, another one takes its place and says why.
pub async fn search(
    language: Language,
    State(server): State<Server>,
    Extension(context): Extension<Arc<Context>>,
    Path(id): Path<String>,
    Query(SearchQuery { entry, q }): Query<SearchQuery>,
    headers: HeaderMap,
) -> Result<Response, Failure> {
    let page = Page::new(language, context);
    let is_part = queue::asks_for_a_part(&headers);
    let leave = move |answer: Response| {
        if is_part {
            queue::as_whole_page(answer)
        } else {
            answer
        }
    };
    blocking(language, move || {
        let document = match server.store.find_document(&id)? {
            Some(Place::InQueue(document)) => document,
            place => return Ok(leave(discard::elsewhere(page, place))),
        };
        if !page.may(Action::Triage, &document.queue_id) {
            return Ok(StatusCode::FORBIDDEN.into_response());
        }
        let found = match page.context.config() {
            None => Err("config-invalid"),
            Some(config) => match routing::entry(config, &entry) {
                None => Err("entry-gone"),
                Some(entry) if entry.queue != document.queue_id => Err("move-outdated"),
                Some(entry) => Offer::of(config, entry).ok_or("folder-undecided"),
            },
        };
        let found = match found {
            Ok(found) => found,
            Err(notice) => {
                let address = format!("/documents/{}?notice={notice}", document.id);
                return Ok(leave(routing::go_to(&address)));
            }
        };
        let copies = server.store.copies(&document.id)?;
        let list = list(&server, &page, (&document, &copies), found, &q)?;
        Ok::<_, Error>(render(StatusCode::OK, &ListFragment { page, list }))
    })
    .await
}

#[cfg(test)]
mod tests {
    use super::{fold, has_words};

    #[test]
    fn a_search_finds_every_typed_word_whatever_the_case_the_accents_and_the_hyphens() {
        let found = |name: &str, search: &str| has_words(&fold(name), &fold(search));
        for (name, search) in [
            ("2026-011_Élan-vital", "elan"),
            ("2026-011_Élan-vital", "VITAL  2026"),
            ("2026-011_Élan-vital", "élan_vital"),
            ("2026-011_Élan-vital", "ela 11"),
            ("E\u{301}lan", "é"),
            ("Cœur de pierre", "coeur"),
            ("Coeur de pierre", "cœur"),
            ("Straße", "STRASSE"),
            ("a.b", "a b"),
            ("ﬁlm", "film"),
            ("anything", ""),
            ("anything", " - "),
        ] {
            assert!(found(name, search), "{search} in {name}");
        }
        for (name, search) in [
            ("2026-011_Élan-vital", "elan mortel"),
            ("2026-011", "2026-012"),
            ("a", "a b"),
        ] {
            assert!(!found(name, search), "{search} in {name}");
        }
    }
}
