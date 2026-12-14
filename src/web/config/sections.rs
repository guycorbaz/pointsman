//! The lists of the configured objects.

use std::collections::HashMap;

use super::form::{ObjectForm, address};
use crate::config::{self, Config, Consumer, Destination, Entry, Kind};
use crate::i18n::Language;
use crate::intake::Space;
use crate::web::overview::input_state;
use crate::web::page::{InputLine, Page};

pub struct Section {
    pub kind: Kind,
    pub title: String,
    /// What its objects are, and how they relate to the others.
    pub intro: String,
    pub add: String,
    /// What to say when there is no object.
    pub none: String,
    pub count: usize,
    /// While a form is open, only the list that it belongs to shows.
    pub is_shown: bool,
    pub groups: Vec<Group>,
}

/// The entries of one queue, or every object of another kind.
pub struct Group {
    pub title: Option<String>,
    pub rows: Vec<Row>,
}

pub struct Row {
    pub href: String,
    pub name: String,
    pub id: String,
    /// The folder.
    pub path: Option<String>,
    /// The queue, the destinations of the route, or the queue that the entry opens.
    pub leads_to: Option<String>,
    pub tags: Vec<Tag>,
    /// The state of an input, and whether it is a problem.
    pub state: Option<(String, bool)>,
    pub moves: Option<Moves>,
}

pub struct Tag {
    pub text: String,
    pub is_warning: bool,
}

/// The buttons that move an entry inside its queue.
pub struct Moves {
    pub up: String,
    pub down: String,
    pub is_first: bool,
    pub is_last: bool,
}

impl Row {
    fn new(kind: Kind, id: &str, name: &str) -> Self {
        Self {
            href: address(kind, id),
            name: name.to_owned(),
            id: id.to_owned(),
            path: None,
            leads_to: None,
            tags: Vec::new(),
            state: None,
            moves: None,
        }
    }
}

pub fn sections(page: &Page, config: &Config, form: Option<&ObjectForm>) -> Vec<Section> {
    let language = page.language;
    let section = |kind: Kind| {
        let text = |key: &str| language.text(&format!("configurator-{}-{key}", kind.name()));
        let is_shown = form.is_none_or(|form| form.kind() == Some(kind));
        let groups = if is_shown {
            groups(page, config, kind)
        } else {
            Vec::new()
        };
        let count = match kind {
            Kind::Destination => config.destinations.len(),
            Kind::Queue => config.queues.len(),
            Kind::Input => config.inputs.len(),
            Kind::Entry => config.entries.len(),
        };
        Section {
            kind,
            title: text("list"),
            intro: text("intro"),
            add: text("add"),
            none: text("none"),
            count,
            is_shown,
            groups,
        }
    };
    Kind::ALL.into_iter().map(section).collect()
}

fn groups(page: &Page, config: &Config, kind: Kind) -> Vec<Group> {
    let language = page.language;
    let queues: HashMap<&str, &str> = config
        .queues
        .iter()
        .map(|queue| (queue.id.as_str(), queue.label.as_str()))
        .collect();
    let rows = match kind {
        Kind::Destination => {
            let destinations = config.destinations.iter();
            destinations.map(|it| destination(language, it)).collect()
        }
        Kind::Queue => {
            let queues = config.queues.iter();
            queues
                .map(|queue| Row::new(kind, &queue.id, &queue.label))
                .collect()
        }
        Kind::Input => {
            let is_paused = matches!(page.context.space, Space::Paused { .. });
            let state = |line: &InputLine| input_state(language, line, is_paused);
            // Both come from the active revision, in its order.
            let lines = page.context.inputs.iter();
            let row = |(input, line): (&config::Input, &InputLine)| Row {
                path: Some(input.path.clone()),
                leads_to: queues.get(input.queue.as_str()).map(|&it| it.to_owned()),
                state: Some(state(line)),
                ..Row::new(kind, &input.id, input.name())
            };
            config.inputs.iter().zip(lines).map(row).collect()
        }
        Kind::Entry => return entries(language, config, &queues),
    };
    vec![Group { title: None, rows }]
}

fn destination(language: Language, destination: &Destination) -> Row {
    let tag = |key: &str, is_warning| Tag {
        text: language.text(&format!("configurator-destination-tag-{key}")),
        is_warning,
    };
    let consumer = match destination.consumer {
        Consumer::Takes => "takes",
        Consumer::Keeps => "keeps",
        Consumer::Unknown => "unknown",
    };
    let mut tags = vec![tag(consumer, false)];
    if destination.allow_delete {
        tags.push(tag("removes", true));
    }
    if destination.choose_folder {
        tags.push(tag("choose-folder", false));
    }
    Row {
        path: Some(destination.path.clone()),
        tags,
        ..Row::new(Kind::Destination, &destination.id, destination.name())
    }
}

/// The entries by queue: their order matters only there.
fn entries(language: Language, config: &Config, queues: &HashMap<&str, &str>) -> Vec<Group> {
    let destinations: HashMap<&str, &str> = config
        .destinations
        .iter()
        .map(|destination| (destination.id.as_str(), destination.name()))
        .collect();
    let mut by_queue: HashMap<&str, Vec<&Entry>> = HashMap::new();
    for entry in &config.entries {
        by_queue.entry(&entry.queue).or_default().push(entry);
    }
    let mut groups = Vec::new();
    for queue in &config.queues {
        let entries = by_queue.remove(queue.id.as_str()).unwrap_or_default();
        if entries.is_empty() {
            continue;
        }
        let row = |(index, entry): (usize, &&Entry)| {
            let copies = entry.route.iter().filter_map(|action| match action {
                config::Action::Copy(id) => destinations.get(id.as_str()).copied(),
                config::Action::Release => None,
            });
            let opens = entry.opens.as_ref();
            let opens = opens.map(|id| queues.get(id.as_str()).copied().unwrap_or(id));
            let tag = || Tag {
                text: language.text("configurator-entry-tag-opens"),
                is_warning: false,
            };
            let name = [("entry", entry.label.as_str())];
            Row {
                leads_to: Some(match opens {
                    Some(queue) => queue.to_owned(),
                    None => copies.collect::<Vec<_>>().join(" → "),
                }),
                tags: opens.map(|_| tag()).into_iter().collect(),
                moves: Some(Moves {
                    up: language.text_with("configurator-entry-up", name),
                    down: language.text_with("configurator-entry-down", name),
                    is_first: index == 0,
                    is_last: index + 1 == entries.len(),
                }),
                ..Row::new(Kind::Entry, &entry.id, &entry.label)
            }
        };
        groups.push(Group {
            title: Some(queue.label.clone()),
            rows: entries.iter().enumerate().map(row).collect(),
        });
    }
    groups
}
