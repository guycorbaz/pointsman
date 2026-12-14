//! What a page says of a routing: how it ended, destination by destination.

use serde_json::Value;

use super::Server;
use super::condition::Link;
use super::page::Page;
use super::routing;
use super::take_back::Demand;
use super::words;
use crate::i18n::{FluentValue, Language};
use crate::routing::{Outcome, Ticket};
use crate::store::{
    CopyOutcome, CopyState, Detail, Error, Line, LineCopy, NotStarted, Place, Routing,
    RoutingState, Spot, StepState, UndoneCopy,
};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Tone {
    /// The routing waits or runs.
    Pending,
    Success,
    Danger,
    Neutral,
}

/// The model of `banner.html`.
pub struct Banner {
    /// The routing that it tells of.
    pub routing_id: Option<String>,
    pub tone: Tone,
    pub text: String,
    /// The address that tells when a pending routing ends.
    pub poll: Option<String>,
    pub lines: Vec<BannerLine>,
    /// What "delivered" means.
    pub meaning: Option<String>,
    pub link: Option<Link>,
}

pub struct BannerLine {
    /// ✓, ✗ or –.
    pub mark: char,
    pub text: String,
    /// The copy that a person may have removed.
    pub removal: Option<Removable>,
}

/// The model of `copy_removal.html`.
pub struct Removable {
    pub document_id: String,
    pub copy_id: String,
    pub prompt: String,
}

impl Removable {
    /// `copy` has the id, the file name and the consumer of the copy.
    pub fn new(
        page: &Page,
        document_id: &str,
        (copy_id, name, consumer): (&str, &str, &str),
        spot: &Spot,
    ) -> Self {
        Self {
            document_id: document_id.to_owned(),
            copy_id: copy_id.to_owned(),
            prompt: page.language.text_with(
                "routing-copy-remove-prompt",
                [
                    ("file", words::short_name(name)),
                    ("destination", page.spot(spot)),
                    ("consumer", consumer.to_owned()),
                ],
            ),
        }
    }
}

impl Banner {
    fn new(tone: Tone, text: String) -> Self {
        Self {
            routing_id: None,
            tone,
            text,
            poll: None,
            lines: Vec::new(),
            meaning: None,
            link: None,
        }
    }

    /// Tells what an undo or a discard did with each copy of the document.
    pub fn with_outcomes(mut self, page: &Page, copies: &[UndoneCopy], demand: Demand) -> Self {
        for copy in copies {
            let (mark, key) = match copy.outcome {
                CopyOutcome::Removed => ('✓', "undo-outcome-removed"),
                CopyOutcome::Left => ('–', "undo-outcome-left"),
                CopyOutcome::Gone => ('–', "undo-outcome-gone"),
                CopyOutcome::Changed => ('–', "undo-outcome-changed"),
                CopyOutcome::AlreadyPresent if demand == Demand::Discard => {
                    ('–', "discard-outcome-already-present")
                }
                CopyOutcome::AlreadyPresent => ('–', "undo-outcome-already-present"),
            };
            let args = [
                ("destination", page.spot(&copy.spot)),
                ("consumer", copy.consumer.clone()),
                ("file", words::short_name(&copy.final_name)),
            ];
            self.lines.push(BannerLine {
                mark,
                text: page.language.text_with(key, args),
                removal: None,
            });
        }
        let is_left = |copy: &UndoneCopy| {
            !matches!(
                copy.outcome,
                CopyOutcome::Removed | CopyOutcome::AlreadyPresent
            )
        };
        if copies.iter().any(is_left) {
            self.meaning = Some(page.language.text("undo-done-meaning"));
        }
        self
    }

    pub fn danger(text: String) -> Self {
        Self::new(Tone::Danger, text)
    }

    pub fn neutral(text: String) -> Self {
        Self::new(Tone::Neutral, text)
    }

    /// The code that a failed or refused routing keeps, as the end of its Fluent key.
    pub fn key(code: &str) -> String {
        code.replace('_', "-")
    }

    pub fn is_pending(&self) -> bool {
        self.tone == Tone::Pending
    }

    /// Whether a person has to see the lines at once.
    pub fn is_open(&self) -> bool {
        matches!(self.tone, Tone::Danger | Tone::Neutral)
    }

    pub fn class(&self) -> &'static str {
        match self.tone {
            Tone::Pending => "box-pending",
            Tone::Success => "box-success",
            Tone::Danger => "box-danger",
            Tone::Neutral => "box-neutral",
        }
    }

    pub fn mark(&self) -> char {
        match self.tone {
            Tone::Pending => '…',
            Tone::Success => '✓',
            Tone::Danger => '✗',
            Tone::Neutral => 'ℹ',
        }
    }

    pub fn role(&self) -> &'static str {
        if self.tone == Tone::Danger {
            "alert"
        } else {
            "status"
        }
    }

    /// What there is to say of a routing; `None` when it is unknown, or of a queue that
    /// the person may not see. `waiting` is the document on the page, whose copies may
    /// be removed from there.
    pub fn of(
        server: &Server,
        page: &Page,
        routing_id: &str,
        waiting: Option<&str>,
    ) -> Result<Option<Self>, Error> {
        let banner = Self::find(server, page, routing_id, waiting)?;
        Ok(banner.map(|banner| Self {
            routing_id: Some(routing_id.to_owned()),
            ..banner
        }))
    }

    fn find(
        server: &Server,
        page: &Page,
        routing_id: &str,
        waiting: Option<&str>,
    ) -> Result<Option<Self>, Error> {
        if let Some(ticket) = server.desk.ticket_of(routing_id) {
            match ticket.outcome() {
                None => return pending(server, page, &ticket),
                Some(Outcome::NotStarted(why)) => {
                    return Ok(Some(not_started(page, &why, &ticket.entry_id)));
                }
                Some(Outcome::Broken) => {
                    let text = page.language.text("routing-broken");
                    return Ok(Some(Self::danger(text)));
                }
                Some(Outcome::Ended) => {}
            }
        }
        let Some(detail) = server.store.routing(routing_id)? else {
            return Ok(None);
        };
        Ok(page.may_see(&detail.routing.queue_id).then(|| {
            let removable = waiting == Some(&detail.routing.document_id);
            ended(page, &detail, removable)
        }))
    }
}

fn pending(server: &Server, page: &Page, ticket: &Ticket) -> Result<Option<Banner>, Error> {
    let Some(Place::InQueue(document)) = server.store.find_document(&ticket.document_id)? else {
        return Ok(None);
    };
    if !page.may_see(&document.queue_id) {
        return Ok(None);
    }
    let key = if server.desk.is_waiting(ticket) {
        "routing-waiting"
    } else {
        "routing-running"
    };
    let folder = ticket.folder.as_ref().map(|folder| folder.name.as_str());
    let args = [
        ("file", words::short_name(&document.original_name)),
        ("entry", words::entry(&ticket.entry_label, folder)),
    ];
    let text = page.language.text_with(key, args);
    Ok(Some(running(page.language, text, &ticket.routing_id)))
}

fn running(language: Language, text: String, routing_id: &str) -> Banner {
    Banner {
        poll: Some(format!("/routings/{routing_id}")),
        meaning: Some(language.text("routing-pending-long")),
        ..Banner::new(Tone::Pending, text)
    }
}

fn not_started(page: &Page, why: &NotStarted, entry_id: &str) -> Banner {
    let language = page.language;
    let is_there = |config| routing::entry(config, entry_id).is_some();
    let code = match why {
        NotStarted::NotQueued => {
            return Banner::neutral(language.text("routing-already-routed"));
        }
        NotStarted::Claimed => "claimed",
        // In another queue than the document by now, or it opens a queue.
        NotStarted::EntryGone if page.context.config().is_some_and(is_there) => {
            return Banner::neutral(language.text("move-outdated"));
        }
        NotStarted::EntryGone => "entry-gone",
        NotStarted::ConfigInvalid => "config-invalid",
        NotStarted::HoldUnconfirmed => "hold-unconfirmed",
        NotStarted::CopyUndecided => "copy-undecided",
        NotStarted::FolderUndecided => "folder-undecided",
        NotStarted::CopyGoing(spot) => {
            let args = [("destination", page.spot(spot))];
            return Banner::danger(language.text_with("routing-refused-copy-going", args));
        }
        NotStarted::Uncertain(spots) | NotStarted::CopyUnconfirmed(spots) => {
            let names: Vec<_> = spots.iter().map(|spot| page.spot(spot)).collect();
            let args = [("destination", names.join(", "))];
            let is_lost = matches!(why, NotStarted::CopyUnconfirmed(_));
            let key = if is_lost {
                "routing-refused-copy-unconfirmed"
            } else if spots.iter().any(|spot| spot.folder.is_some()) {
                "routing-refused-uncertain-folder"
            } else {
                "routing-refused-uncertain"
            };
            return Banner::danger(language.text_with(key, args));
        }
    };
    Banner::danger(language.text(&format!("routing-refused-{code}")))
}

/// What the store knows of a routing.
fn ended(page: &Page, detail: &Detail, removable: bool) -> Banner {
    let language = page.language;
    let Detail { routing, end, .. } = detail;
    let file = ("file", words::short_name(&routing.document_name));
    let entry = ("entry", words::choice(routing));
    let mut banner = match routing.state {
        RoutingState::Running => {
            let text = language.text_with("routing-running", [file, entry]);
            return running(language, text, &routing.id);
        }
        RoutingState::Done => {
            let is_new = |line: &&Line| {
                matches!(line.step, StepState::Published | StepState::AlreadyPresent)
            };
            let count = detail.lines.iter().filter(is_new).count();
            let key = match (count, routing.only_missing) {
                (0, _) => "routing-done-earlier",
                (_, true) => "routing-done-remaining",
                (_, false) => "routing-done",
            };
            let args = [
                ("file", FluentValue::from(file.1)),
                ("entry", entry.1.into()),
                ("count", count.into()),
            ];
            let meaning = if routing.only_missing {
                "routing-done-meaning-earlier"
            } else {
                "routing-done-meaning"
            };
            Banner {
                meaning: Some(language.text(meaning)),
                ..Banner::new(Tone::Success, language.text_with(key, args))
            }
        }
        RoutingState::Refused => refused(page, end),
        RoutingState::Undone => return undone(page, detail),
        RoutingState::Failed => Banner::danger(failure(page, detail)),
        RoutingState::Incomplete => {
            let copies = detail.lines.iter().filter_map(|line| {
                let is_there = line.copy.as_ref()?.state == CopyState::Present;
                is_there.then(|| page.spot(&line.spot))
            });
            let copies: Vec<_> = copies.collect();
            Banner::danger(if copies.is_empty() {
                language.text("routing-incomplete-no-copy")
            } else {
                language.text_with("routing-incomplete", [("copies", copies.join(", "))])
            })
        }
    };
    if routing.state != RoutingState::Refused {
        let lines = detail.lines.iter();
        let removable = removable.then_some(routing);
        banner
            .lines
            .extend(lines.map(|line| of_destination(page, detail, line, removable)));
    }
    for decided in &detail.decided {
        let destination = ("destination", page.spot(&decided.spot));
        let text = if decided.is_removed {
            language.text_with(
                "routing-copy-removed-by-person",
                [destination, ("actor", routing.actor_id.clone())],
            )
        } else {
            language.text_with("routing-copy-left", [destination])
        };
        banner.lines.push(BannerLine {
            mark: '–',
            text,
            removal: None,
        });
    }
    banner
}

/// What an undo did with each copy of the document.
fn undone(page: &Page, Detail { routing, undo, .. }: &Detail) -> Banner {
    let language = page.language;
    let args = |time: String, actor: String| {
        [
            ("file", words::short_name(&routing.document_name)),
            ("entry", words::choice(routing)),
            ("time", time),
            ("actor", actor),
        ]
    };
    let Some(undo) = undo else {
        let text = language.text_with("undo-done", args(String::new(), String::new()));
        return Banner::neutral(text);
    };
    let time = words::time(language, &undo.started_at);
    let text = language.text_with("undo-done", args(time, undo.actor_id.clone()));
    Banner::neutral(text).with_outcomes(page, &undo.copies, Demand::Undo)
}

/// The first destination that is not ready gives the sentence; when there are more,
/// each has its line.
fn refused(page: &Page, end: &Value) -> Banner {
    let language = page.language;
    let reasons: Vec<(String, String)> = end["reasons"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|reason| {
            let folder = reason["chosen_folder"].as_str();
            let spot = Spot {
                destination_id: reason["destination_id"].as_str()?.to_owned(),
                folder: folder.map(str::to_owned),
            };
            Some((
                page.spot(&spot),
                format!("routing-refused-{}", Banner::key(reason["code"].as_str()?)),
            ))
        })
        .collect();
    let Some((destination, key)) = reasons.first() else {
        return Banner::danger(language.text("routing-broken"));
    };
    let first = language.text_with(key, [("destination", destination.as_str())]);
    let mut banner = Banner::danger(first);
    if reasons.len() > 1 {
        let line = |(destination, key): &(String, String)| BannerLine {
            mark: '✗',
            text: language.text_with(
                "routing-copy-not-ready",
                [
                    ("destination", destination.clone()),
                    ("reason", language.text(&format!("{key}.short"))),
                ],
            ),
            removal: None,
        };
        banner.lines = reasons.iter().map(line).collect();
    }
    banner
}

fn failure(
    page: &Page,
    Detail {
        routing,
        end,
        lines,
        ..
    }: &Detail,
) -> String {
    let language = page.language;
    let spot = routing.reason_spot.as_ref();
    let code = routing.reason.as_deref().unwrap_or("io_error");
    // The one thing that fails at a place outside the route.
    let is_removal = spot.is_some_and(|spot| lines.iter().all(|line| line.spot != *spot));
    let key = if is_removal {
        "routing-failed-removal".to_owned()
    } else {
        format!("routing-failed-{}", Banner::key(code))
    };
    let file = end["final_name"].as_str().unwrap_or(&routing.document_name);
    let args = [
        (
            "destination",
            spot.map_or_else(String::new, |spot| page.spot(spot)),
        ),
        ("file", words::short_name(file)),
    ];
    language.text_with(&key, args)
}

/// What became of one copy of a route.
fn of_destination(
    page: &Page,
    Detail { routing, end, .. }: &Detail,
    line: &Line,
    removable: Option<&Routing>,
) -> BannerLine {
    let language = page.language;
    let destination = page.spot(&line.spot);
    // A route has each destination once.
    let destination_id = &line.spot.destination_id;
    let is_removed = list_has(&end["removed"], |id| id.as_str() == Some(destination_id));
    let why = end["kept"]
        .as_array()
        .into_iter()
        .flatten()
        .find_map(|kept| {
            (kept["destination_id"] == destination_id.as_str())
                .then(|| kept["why"].as_str())
                .flatten()
        });
    let has_failed = routing.state != RoutingState::Done;
    let (mark, key) = match (&line.copy, line.step) {
        (None, StepState::Skipped) => ('✓', "routing-copy-earlier"),
        (None, StepState::Uncertain) => ('–', "routing-copy-uncertain"),
        (None, StepState::Failed) => ('✗', "routing-copy-failed"),
        (None, _) => ('–', "routing-copy-not-attempted"),
        (
            Some(LineCopy {
                removed_by: Some(_),
                ..
            }),
            _,
        ) => ('–', "routing-copy-removed-by-person"),
        (Some(copy), _) if is_removed || copy.state == CopyState::Removed => {
            ('–', "routing-copy-removed")
        }
        (Some(copy), _) if copy.already_present => ('✓', "routing-copy-already-there"),
        (Some(copy), _) if has_failed && copy.state == CopyState::Gone => {
            ('–', "routing-failed-copy-left-missing")
        }
        (Some(copy), _) if has_failed && copy.state == CopyState::Changed => {
            ('–', "routing-failed-copy-left-changed")
        }
        (Some(_), _) if why == Some("unchecked") => ('–', "routing-failed-copy-left-unchecked"),
        (Some(_), _) if why == Some("io_error") => ('✗', "routing-failed-copy-left-io-error"),
        (Some(_), _) if has_failed => ('–', "routing-copy-left-kept"),
        (Some(_), _) => ('✓', "routing-copy-delivered"),
    };
    let copy = line.copy.as_ref();
    let state = line.earlier.or(copy.map(|copy| copy.state));
    let args = [
        ("destination", destination),
        ("consumer", line.consumer.clone()),
        (
            "state",
            state.map_or("present", CopyState::as_str).to_owned(),
        ),
        (
            "file",
            copy.map_or_else(String::new, |copy| words::short_name(&copy.final_name)),
        ),
        (
            "actor",
            copy.and_then(|copy| copy.removed_by.clone())
                .unwrap_or_default(),
        ),
    ];
    let removal = copy
        .zip(removable)
        .filter(|(copy, _)| copy.state == CopyState::Present && !copy.already_present)
        .map(|(copy, routing)| {
            Removable::new(
                page,
                &routing.document_id,
                (&copy.id, &copy.final_name, &line.consumer),
                &line.spot,
            )
        });
    BannerLine {
        mark,
        text: language.text_with(key, args),
        removal,
    }
}

fn list_has(list: &Value, test: impl Fn(&Value) -> bool) -> bool {
    list.as_array().is_some_and(|list| list.iter().any(test))
}
