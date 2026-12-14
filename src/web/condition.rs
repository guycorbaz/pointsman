//! Why a document needs more than its turn, and what a person decides about it.

use super::Server;
use super::banner::Removable;
use super::discard;
use super::page::Page;
use super::words;
use crate::config::Entry;
use crate::i18n::FluentValue;
use crate::store::{
    CopyState, Delivered, Discard, Document, Duplicate, Error, FolderChoice, Hold, RoutingState,
    Spot, Step, StepState, left_out, spots,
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
    let unconfirmed = unconfirmed(server, document)?;
    if !unconfirmed.is_empty() {
        let names: Vec<_> = unconfirmed
            .iter()
            .map(|step| page.spot(&step.spot()))
            .collect();
        let args = [("destination", names.join(", "))];
        conditions.push(Condition {
            title: page.language.text("document-unconfirmed-title"),
            text: page.language.text_with("document-unconfirmed", args),
            link: None,
            copies: Vec::new(),
        });
    }
    if document.partly_delivered {
        conditions.push(partial(server, page, document, copies)?);
    } else if document.undone {
        conditions.push(undone(server, page, document, copies)?);
    }
    Ok(conditions)
}

/// The steps of a document whose copy may have arrived in a chosen folder.
fn unconfirmed(server: &Server, document: &Document) -> Result<Vec<Step>, Error> {
    let mut steps = server.store.unsettled_steps(&document.id)?;
    steps.retain(|step| step.state == StepState::Uncertain && step.chosen.is_some());
    Ok(steps)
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
                    ("entry", words::choice(&routing)),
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
        (
            words::choice(&last),
            words::time(language, &last.started_at),
        )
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
                    let named = (
                        copy.id.as_str(),
                        copy.final_name.as_str(),
                        copy.consumer.as_str(),
                    );
                    Removable::new(page, &document.id, named, &copy.spot())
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
    let names = |spots: &[Spot]| {
        let names: Vec<_> = spots.iter().map(|spot| page.spot(spot)).collect();
        names.join(", ")
    };
    let last = server.store.last_routing(&document.id)?;
    let detail = match &last {
        Some(last) => server.store.routing(&last.id)?,
        None => None,
    };
    let lines = detail.iter().flat_map(|detail| &detail.lines);
    let missing: Vec<Spot> = lines
        .map(|line| line.spot.clone())
        .filter(|spot| delivered().all(|copy| !copy.is_at(spot)))
        .collect();
    let (entry, time) = last.map_or_else(Default::default, |last| {
        (
            words::choice(&last),
            words::time(language, &last.started_at),
        )
    });
    let received: Vec<Spot> = delivered().map(Delivered::spot).collect();
    let args = [
        ("entry", FluentValue::from(entry)),
        ("time", time.into()),
        ("delivered", names(&received).into()),
        ("count", missing.len().into()),
        ("missing", names(&missing).into()),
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
        ("destination", page.spot(&copy.spot())),
        ("consumer", copy.consumer.clone()),
        ("file", words::short_name(&copy.final_name)),
    ];
    page.language.text_with(key, args)
}

/// The question that the first choice of an entry leads to.
pub struct Confirmation {
    pub entry_id: String,
    /// The folder that the person chose, when the entry asks for one.
    pub folder: Option<FolderChoice>,
    /// What the page says while the routing runs.
    pub running: String,
    pub prompts: Vec<String>,
    pub confirms_hold: bool,
    /// The ids of the steps that a prompt says the person goes on without.
    pub unconfirmed: Vec<String>,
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
    (entry, folder): (&Entry, Option<FolderChoice>),
) -> Result<Option<Confirmation>, Error> {
    let language = page.language;
    let name = folder.as_ref().map(|folder| folder.name.as_str());
    let label = words::entry(&entry.label, name);
    let ask = |key| language.text_with(key, [("entry", label.as_str())]);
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
    let unconfirmed = unconfirmed(server, document)?;
    for step in &unconfirmed {
        let destination = [("destination", page.spot(&step.spot()))];
        prompts.push(language.text_with("document-unconfirmed-prompt", destination));
    }
    let config = page.context.config();
    let spots = config.map_or_else(Vec::new, |config| spots(config, entry, name));
    let copies: Vec<Decision> = left_out(copies, &spots)
        .map(|copy| Decision {
            copy_id: copy.id.clone(),
            text: delivered_copy(page, copy),
            has_choice: copy.state == CopyState::Present && !copy.already_present,
        })
        .collect();
    if !copies.is_empty() {
        prompts.push(ask("document-partial-other-entry-warning"));
    }
    let is_plain = copies.is_empty()
        && unconfirmed.is_empty()
        && matches!(document.hold, Some(Hold::Restored { .. }));
    let button = if is_plain {
        "document-route"
    } else {
        "document-route-anyway"
    };
    let running = running(page, document, entry, name);
    Ok((!prompts.is_empty()).then(|| Confirmation {
        entry_id: entry.id.clone(),
        running,
        folder,
        prompts,
        confirms_hold: document.hold.is_some(),
        unconfirmed: unconfirmed.into_iter().map(|step| step.id).collect(),
        copies,
        button: language.text(button),
    }))
}

/// What the page says while an entry routes a document.
pub fn running(page: &Page, document: &Document, entry: &Entry, folder: Option<&str>) -> String {
    let args = [
        ("file", words::short_name(&document.original_name)),
        ("entry", words::entry(&entry.label, folder)),
    ];
    page.language.text_with("routing-running", args)
}

/// How many copies a partly delivered document still needs at the places of a route, when
/// one of them has its copy and no other copy asks for a decision.
pub fn missing_copies(copies: &[Delivered], spots: &[Spot]) -> Option<usize> {
    let is_delivered = |spot: &&Spot| {
        let mut copies = copies.iter();
        copies.any(|copy| copy.state != CopyState::Removed && copy.is_at(spot))
    };
    let count = spots.iter().filter(is_delivered).count();
    let asks_nothing = left_out(copies, spots).next().is_none();
    (count > 0 && asks_nothing).then(|| spots.len() - count)
}
