//! The page that asks before an undo or a discard: what happens to each copy, or why
//! nothing can be done.

use std::collections::{BTreeMap, BTreeSet};

use askama::Template;
use axum::http::StatusCode;
use axum::response::Response;

use super::page::{Page, render};
use super::routing::copy_choice;
use super::words;
use crate::config::quote;
use crate::i18n::Language;
use crate::routing::{Found, Obstacle, Survey, TakeBackRefusal};
use crate::store::{CopyChoice, Delivered, Refusal as Refused, Spot};

/// What a person wants to take back.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Demand {
    Undo,
    Discard,
    /// The return of a discarded document.
    Return,
}

impl Demand {
    /// The start of the Fluent keys that have a text of their own for it.
    fn prefix(self) -> &'static str {
        match self {
            Self::Undo => "undo",
            Self::Discard => "discard",
            Self::Return => "return",
        }
    }
}

/// What the form of the page sends.
pub struct Answer {
    pub is_confirmed: bool,
    pub choices: BTreeMap<String, CopyChoice>,
    /// The ids of the copies that the page said would be removed.
    pub announced: BTreeSet<String>,
    /// The ids of the steps that the person goes on without.
    pub unconfirmed: BTreeSet<String>,
}

impl Answer {
    pub fn read(fields: Vec<(String, String)>) -> Self {
        let is_confirmed = fields.iter().any(|(name, value)| {
            let field = (name.as_str(), value.as_str());
            field == ("confirm", "yes")
        });
        let choices = fields
            .iter()
            .filter_map(|(name, value)| copy_choice(name, value))
            .collect();
        let all = |field: &str| {
            let named = fields.iter().filter(|(name, _)| name == field);
            named.map(|(_, value)| value.clone()).collect()
        };
        Self {
            is_confirmed,
            choices,
            announced: all("announced"),
            unconfirmed: all("unconfirmed"),
        }
    }
}

#[derive(Template)]
#[template(path = "take_back.html")]
struct TakeBackPage {
    page: Page,
    /// Where the form goes, and where the page is.
    address: String,
    /// The page that the person came from.
    back: String,
    file: String,
    words: Words,
    /// Why the person is asked again.
    notice: Option<String>,
    /// Why there is nothing to confirm.
    refusal: Option<Refusal>,
    copies: Vec<CopyLine>,
}

/// The texts that depend on the demand.
pub struct Words {
    pub title: String,
    pub prompts: Vec<String>,
    /// The ids of the steps that a prompt says the person goes on without.
    pub unconfirmed: Vec<String>,
    /// Whether to say what Pointsman does with copies.
    pub tells_of_copies: bool,
    pub confirm: String,
}

/// The model of `refusal.html`.
pub struct Refusal {
    pub text: String,
    /// One per destination.
    pub reasons: Vec<String>,
}

struct CopyLine {
    id: String,
    text: String,
    has_choice: bool,
    /// The page says that it will be removed: the form tells so.
    is_announced: bool,
}

/// The two addresses and the file name of the page.
pub struct Subject<'a> {
    pub address: String,
    pub back: String,
    pub file: &'a str,
}

/// The page with the question, or with the reason why there is none.
pub fn show(
    page: Page,
    demand: Demand,
    subject: Subject,
    words: Words,
    asked: Result<Survey, Refusal>,
    is_asked_again: bool,
) -> Response {
    let (copies, refusal) = match asked {
        Ok(copies) => (copies, None),
        Err(refusal) => (Vec::new(), Some(refusal)),
    };
    let view = TakeBackPage {
        address: subject.address,
        back: subject.back,
        file: quote(subject.file),
        words,
        notice: is_asked_again.then(|| page.language.text("undo-asked-again")),
        refusal,
        copies: copies
            .iter()
            .map(|(copy, found)| CopyLine {
                id: copy.id.clone(),
                text: line(&page, demand, copy, *found),
                has_choice: *found == Found::Asks,
                is_announced: *found == Found::Removable,
            })
            .collect(),
        page,
    };
    render(StatusCode::OK, &view)
}

/// Why nothing was done, in words.
pub fn refused(page: &Page, demand: Demand, why: &TakeBackRefusal) -> Refusal {
    let language = page.language;
    let (end, destinations) = match why {
        TakeBackRefusal::ConfigInvalid => ("config-invalid", &[][..]),
        TakeBackRefusal::NoQueue => ("no-queue", &[][..]),
        TakeBackRefusal::Destinations(destinations) => ("destinations", destinations.as_slice()),
    };
    let line = |(spot, obstacle): &(Spot, Obstacle)| {
        let reason = ("reason", reason(language, obstacle));
        let destination = ("destination", page.spot(spot));
        language.text_with("routing-copy-not-ready", [destination, reason])
    };
    Refusal {
        text: language.text(&format!("{}-refused-{end}", demand.prefix())),
        reasons: destinations.iter().map(line).collect(),
    }
}

/// Why a destination cannot be used now, in a few words.
pub fn reason(language: Language, obstacle: &Obstacle) -> String {
    match obstacle {
        // Where nobody chooses any more, what to do matters.
        Obstacle::NotReady(Refused::FolderMissing) => language.text("undo-refused-folder-missing"),
        Obstacle::NotReady(refusal) => {
            let code = refusal.as_str().replace('_', "-");
            language.text(&format!("routing-refused-{code}.short"))
        }
        Obstacle::NoAnswer => language.text("undo-refused-no-answer"),
    }
}

/// What will happen to a copy, in the words of what its destination does with files.
fn line(page: &Page, demand: Demand, copy: &Delivered, found: Found) -> String {
    let key = match found {
        Found::Removable => "undo-copy-removable",
        Found::Asks => "undo-copy-asks",
        Found::Gone => "undo-copy-gone",
        Found::Changed => "undo-copy-changed",
        Found::AlreadyThere if demand == Demand::Discard => "discard-copy-already-there",
        Found::AlreadyThere => "undo-copy-already-there",
        Found::Shared => "undo-copy-shared",
        Found::Unchecked => "undo-copy-unchecked",
        Found::Unconfigured => "undo-copy-unconfigured",
        Found::CutShort => "undo-copy-cut-short",
    };
    let args = [
        ("destination", page.spot(&copy.spot())),
        ("consumer", copy.consumer.clone()),
        ("file", words::short_name(&copy.final_name)),
    ];
    page.language.text_with(key, args)
}
