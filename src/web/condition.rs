//! Why a document needs more than its turn, and what a person decides about it.

use super::Server;
use super::banner::Removable;
use super::discard;
use super::page::Page;
use super::words;
use crate::config::Entry;
use crate::i18n::FluentValue;
use crate::store::{
    CopyState, Delivered, Discard, Document, Duplicate, Error, Hold, RoutingState, destinations,
    left_out,
};

/// Why a document waits for a person, beyond its turn.
pub struct Condition {
    pub title: String,
    pub text: String,
    pub link: Option<Link>,
    /// One line per delivered copy.
    pub copies: Vec<CopyLine>,
}

pub struct Link {
    pub address: String,
    pub text: String,
}

pub struct CopyLine {
    pub text: String,
    pub removal: Option<Removable>,
}

/// The title of the first condition of a document, for a list.
pub fn badge(server: &Server, page: &Page, document: &Document) -> Result<Option<String>, Error> {
    Ok(match &document.hold {
        Some(hold) => Some(held(server, page, hold)?.title),
        None if document.partly_delivered => Some(page.language.text("document-partial-title")),
        // The list tells by itself that the last routing was undone.
        None if document.undone && document.last_outcome != Some(RoutingState::Undone) => {
            Some(page.language.text("document-undone-title"))
        }
        None => None,
    })
}

/// All conditions of a document, the one that matters most first.
pub fn conditions(
    server: &Server,
    page: &Page,
    document: &Document,
    copies: &[Delivered],
) -> Result<Vec<Condition>, Error> {
    let mut conditions = Vec::new();
    if let Some(hold) = &document.hold {
        conditions.push(held(server, page, hold)?);
    }
    if document.partly_delivered {
        conditions.push(partial(server, page, document, copies)?);
    } else if document.undone {
        conditions.push(undone(server, page, document, copies)?);
    }
    Ok(conditions)
}

fn held(server: &Server, page: &Page, hold: &Hold) -> Result<Condition, Error> {
    let language = page.language;
    Ok(match hold {
        Hold::Duplicate(duplicate) => duplicate_condition(server, page, duplicate)?,
        Hold::Restored { snapshot_at } => Condition {
            title: language.text("document-held-restore-title"),
            text: language.text_with(
                "document-held-restore",
                [("time", words::time(language, snapshot_at))],
            ),
            link: None,
            copies: Vec::new(),
        },
        Hold::SeenBefore { last_at } => Condition {
            title: language.text("document-held-duplicate-taken-title"),
            text: language.text_with(
                "document-held-seen-before",
                [("time", words::time(language, last_at))],
            ),
            link: None,
            copies: Vec::new(),
        },
    })
}

/// The queue where the earlier document waits, when the person may see it.
fn waits_in<'p>(page: &'p Page, duplicate: &Duplicate) -> Option<&'p super::page::QueueLine> {
    let id = duplicate.earlier_queue_id.as_ref()?;
    page.context.queue(id)
}

/// The earlier document is named only when the person may see it.
fn duplicate_condition(
    server: &Server,
    page: &Page,
    duplicate: &Duplicate,
) -> Result<Condition, Error> {
    let language = page.language;
    let file = words::short_name(&duplicate.earlier_name);
    if let Some(queue) = waits_in(page, duplicate) {
        return Ok(Condition {
            title: language.text("document-held-duplicate-queued-title"),
            text: language.text_with(
                "document-held-duplicate-queued",
                [("queue", queue.label.clone()), ("file", file)],
            ),
            link: Some(Link {
                address: format!("/documents/{}", duplicate.earlier_id),
                text: language.text("document-held-earlier-document-link"),
            }),
            copies: Vec::new(),
        });
    }
    if let Some(discard) = earlier_discard(server, page, duplicate)? {
        return Ok(Condition {
            title: language.text("document-held-duplicate-discarded-title"),
            text: language.text_with(
                "document-held-duplicate-discarded",
                [
                    ("time", words::time(language, &discard.discarded_at)),
                    ("actor", discard.actor_id),
                    ("file", file),
                ],
            ),
            link: Some(Link {
                address: format!("/discards/{}", discard.id),
                text: language.text("document-held-discard-link"),
            }),
            copies: Vec::new(),
        });
    }
    if let Some(routing) = earlier_routing(server, page, duplicate)? {
        return Ok(Condition {
            title: language.text("document-held-duplicate-title"),
            text: language.text_with(
                "document-held-duplicate",
                [
                    ("time", words::time(language, &routing.started_at)),
                    ("entry", routing.entry_label),
                    ("file", file),
                ],
            ),
            link: Some(Link {
                address: format!("/routings/{}", routing.id),
                text: language.text("document-held-earlier-link"),
            }),
            copies: Vec::new(),
        });
    }
    Ok(Condition {
        title: language.text("document-held-duplicate-taken-title"),
        text: language.text("document-held-duplicate-taken"),
        link: None,
        copies: Vec::new(),
    })
}

/// The discard of the earlier document, when the person may see it.
fn earlier_discard(
    server: &Server,
    page: &Page,
    duplicate: &Duplicate,
) -> Result<Option<Discard>, Error> {
    match &duplicate.earlier_discard_id {
        Some(id) => discard::find(server, page, id),
        None => Ok(None),
    }
}

/// The routing that sent the earlier document, when the person may see it.
fn earlier_routing(
    server: &Server,
    page: &Page,
    duplicate: &Duplicate,
) -> Result<Option<crate::store::Routing>, Error> {
    let routing = server.store.last_routing(&duplicate.earlier_id)?;
    Ok(routing.filter(|routing| {
        routing.state == RoutingState::Done && page.context.queue(&routing.queue_id).is_some()
    }))
}

/// The document is back after an undo, and some copies still count as delivered.
fn undone(
    server: &Server,
    page: &Page,
    document: &Document,
    copies: &[Delivered],
) -> Result<Condition, Error> {
    let language = page.language;
    let last = server.store.last_undone_routing(&document.id)?;
    let (entry, time) = last.map_or_else(Default::default, |last| {
        (last.entry_label, words::time(language, &last.started_at))
    });
    let args = [("entry", entry), ("time", time)];
    Ok(Condition {
        title: language.text("document-undone-title"),
        text: language.text_with("document-undone", args),
        link: Some(Link {
            address: "/incidents".to_owned(),
            text: language.text("document-undone-incidents-link"),
        }),
        copies: copy_lines(page, document, copies),
    })
}

/// One line per copy that counts as delivered.
fn copy_lines(page: &Page, document: &Document, copies: &[Delivered]) -> Vec<CopyLine> {
    let delivered = copies
        .iter()
        .filter(|copy| copy.state != CopyState::Removed);
    delivered
        .map(|copy| {
            let is_there = matches!(copy.state, CopyState::Present | CopyState::Left);
            CopyLine {
                text: delivered_copy(page, copy),
                removal: (is_there && !copy.already_present).then(|| {
                    Removable::new(
                        page,
                        &document.id,
                        &copy.id,
                        &copy.final_name,
                        &copy.destination_id,
                    )
                }),
            }
        })
        .collect()
}

fn partial(
    server: &Server,
    page: &Page,
    document: &Document,
    copies: &[Delivered],
) -> Result<Condition, Error> {
    let language = page.language;
    let delivered = || {
        copies
            .iter()
            .filter(|copy| copy.state != CopyState::Removed)
    };
    let names = |ids: Vec<&str>| {
        let names: Vec<_> = ids.into_iter().map(|id| page.destination(id)).collect();
        names.join(", ")
    };
    let last = server.store.last_routing(&document.id)?;
    let detail = match &last {
        Some(last) => server.store.routing(&last.id)?,
        None => None,
    };
    let lines = detail.iter().flat_map(|detail| &detail.lines);
    let missing: Vec<&str> = lines
        .map(|line| line.destination_id.as_str())
        .filter(|id| delivered().all(|copy| copy.destination_id != **id))
        .collect();
    let (entry, time) = last.map_or_else(Default::default, |last| {
        (last.entry_label, words::time(language, &last.started_at))
    });
    let received = delivered()
        .map(|copy| copy.destination_id.as_str())
        .collect();
    let args = [
        ("entry", FluentValue::from(entry)),
        ("time", time.into()),
        ("delivered", names(received).into()),
        ("count", missing.len().into()),
        ("missing", names(missing).into()),
    ];
    Ok(Condition {
        title: language.text("document-partial-title"),
        text: language.text_with("document-partial", args),
        link: None,
        copies: copy_lines(page, document, copies),
    })
}

/// What Pointsman last saw of a copy.
pub fn delivered_copy(page: &Page, copy: &Delivered) -> String {
    let key = match copy.state {
        CopyState::Gone => "routing-failed-copy-left-missing",
        CopyState::Changed => "routing-failed-copy-left-changed",
        _ if copy.already_present => "routing-copy-already-there",
        CopyState::Left => "routing-copy-left",
        _ => "routing-copy-delivered",
    };
    let args = [
        ("destination", page.destination(&copy.destination_id)),
        ("consumer", copy.consumer.clone()),
        ("file", words::short_name(&copy.final_name)),
    ];
    page.language.text_with(key, args)
}

/// The question that the first choice of an entry leads to.
pub struct Confirmation {
    pub entry_id: String,
    pub prompts: Vec<String>,
    pub confirms_hold: bool,
    pub copies: Vec<Decision>,
    pub button: String,
}

pub struct Decision {
    pub copy_id: String,
    pub text: String,
    /// Whether the person may have the copy removed.
    pub has_choice: bool,
}

/// What a person must confirm before this entry routes the document, if anything.
pub fn confirmation(
    server: &Server,
    page: &Page,
    document: &Document,
    copies: &[Delivered],
    entry: &Entry,
) -> Result<Option<Confirmation>, Error> {
    let language = page.language;
    let ask = |key| language.text_with(key, [("entry", entry.label.clone())]);
    let mut prompts = Vec::new();
    match &document.hold {
        None => {}
        Some(Hold::Restored { .. }) => prompts.push(ask("document-held-restore-confirm")),
        Some(Hold::SeenBefore { .. }) => {
            prompts.push(ask("document-held-taken-confirm-prompt"));
        }
        Some(Hold::Duplicate(duplicate)) => {
            prompts.push(ask(if waits_in(page, duplicate).is_some() {
                "document-held-taken-confirm-prompt"
            } else if earlier_discard(server, page, duplicate)?.is_some() {
                "document-held-discarded-confirm-prompt"
            } else if earlier_routing(server, page, duplicate)?.is_some() {
                "document-held-confirm-prompt"
            } else {
                "document-held-taken-confirm-prompt"
            }));
        }
    }
    let copies: Vec<Decision> = left_out(copies, entry)
        .map(|copy| Decision {
            copy_id: copy.id.clone(),
            text: delivered_copy(page, copy),
            has_choice: copy.state == CopyState::Present && !copy.already_present,
        })
        .collect();
    if !copies.is_empty() {
        prompts.push(ask("document-partial-other-entry-warning"));
    }
    let is_plain = copies.is_empty() && matches!(document.hold, Some(Hold::Restored { .. }));
    let button = if is_plain {
        "document-route"
    } else {
        "document-route-anyway"
    };
    Ok((!prompts.is_empty()).then(|| Confirmation {
        entry_id: entry.id.clone(),
        prompts,
        confirms_hold: document.hold.is_some(),
        copies,
        button: language.text(button),
    }))
}

/// How many copies a partly delivered document still needs from an entry whose route
/// counts on a copy that it already has, and asks for no decision about the others.
pub fn missing_copies(copies: &[Delivered], entry: &Entry) -> Option<usize> {
    let is_delivered = |id: &str| {
        copies
            .iter()
            .any(|copy| copy.state != CopyState::Removed && copy.destination_id == id)
    };
    let counts_on_one = destinations(entry).any(is_delivered);
    let asks_nothing = left_out(copies, entry).next().is_none();
    (counts_on_one && asks_nothing)
        .then(|| destinations(entry).filter(|id| !is_delivered(id)).count())
}
