//! What a form submits, and the configuration text it stands for.

use super::canonical::Writer;
use super::draft::{DAYS, KINDS};
use super::{Action, Config, Consumer, Destination, Entry, Input, Kind, OnNameTaken, Queue};

/// The field of an entry, with no key of its own, that says which of its two groups counts.
pub const DOES: &str = "does";
pub const ROUTES: &str = "route";
pub const OPENS: &str = "opens";

/// The fields of a form, named by the keys of the configuration: `path`,
/// `route[0].copy`. An absent field reads as an empty one.
#[derive(Clone, Debug, Default)]
pub struct Fields(Vec<(String, String)>);

impl Fields {
    pub fn new(fields: Vec<(String, String)>) -> Self {
        Self(fields)
    }

    /// The fields of an object that does not exist yet.
    pub fn of_new(kind: Kind) -> Self {
        let mut fields = Self::default();
        match kind {
            Kind::Destination => {
                fields.set("consumer", Consumer::Unknown.as_str());
                fields.set("on_name_taken", OnNameTaken::Suffix.as_str());
            }
            Kind::Input => fields.set("check_complete", true),
            Kind::Entry => {
                fields.set(DOES, ROUTES);
                fields.set_steps(&[""]);
            }
            Kind::Queue => {}
        }
        fields
    }

    pub fn of_settings(config: &Config) -> Self {
        let mut fields = Self::default();
        fields.set("store.min_free_mb", config.store.min_free_mb);
        fields.set("store.purge", config.store.purge);
        fields.set("store.retention_days", config.store.retention_days);
        fields.set("store.fingerprint_days", config.store.fingerprint_days);
        fields.set("journal.retention_days", config.journal.retention_days);
        fields.set("snapshot.enabled", config.snapshot.enabled);
        fields.set("snapshot.at", &config.snapshot.at);
        fields.set("address", config.address.as_deref().unwrap_or_default());
        if let Some(smtp) = &config.smtp {
            fields.set("smtp.host", &smtp.host);
            fields.set("smtp.port", smtp.port);
            fields.set("smtp.security", smtp.security.as_str());
            fields.set("smtp.user", smtp.user.as_deref().unwrap_or_default());
            fields.set("smtp.sender", &smtp.sender);
            fields.set("smtp.recipient", &smtp.recipient);
        }
        fields.set(KINDS, "");
        for kind in &config.alerts.kinds {
            fields.set(KINDS, kind);
        }
        fields.set("alerts.language", config.alerts.language.code());
        fields.set("alerts.arrival", config.alerts.arrival);
        fields.set("alerts.arrival_pause", config.alerts.arrival_pause);
        fields.set(DAYS, "");
        for day in &config.alerts.digest_days {
            fields.set(DAYS, super::weekday_code(*day));
        }
        fields.set("alerts.digest_at", &config.alerts.digest_at);
        fields
    }

    /// The fields of a configured object.
    pub fn of_object(config: &Config, kind: Kind, id: &str) -> Option<Self> {
        match kind {
            Kind::Destination => {
                let mut destinations = config.destinations.iter();
                destinations.find(|it| it.id == id).map(Self::from)
            }
            Kind::Queue => config.queues.iter().find(|it| it.id == id).map(Self::from),
            Kind::Input => config.inputs.iter().find(|it| it.id == id).map(Self::from),
            Kind::Entry => config.entries.iter().find(|it| it.id == id).map(Self::from),
        }
    }

    /// Every field with its value.
    pub fn all(&self) -> impl Iterator<Item = (&str, &str)> {
        let fields = self.0.iter();
        fields.map(|(name, value)| (name.as_str(), value.as_str()))
    }

    pub fn has(&self, name: &str) -> bool {
        self.0.iter().any(|(field, _)| field == name)
    }

    pub fn get(&self, name: &str) -> &str {
        self.0
            .iter()
            .find(|(field, _)| field == name)
            .map_or("", |(_, value)| value)
    }

    /// Every value of a field that a form sends several times.
    pub fn every<'f>(&'f self, name: &'f str) -> impl Iterator<Item = &'f str> {
        let values = self.0.iter().filter(move |(field, _)| field == name);
        values.map(|(_, value)| value.as_str())
    }

    /// Whether a box is ticked, or the choice `true` made.
    pub fn is_on(&self, name: &str) -> bool {
        self.get(name) == "true"
    }

    /// The destinations of the copy steps, in the order of their numbers.
    pub fn steps(&self) -> Vec<&str> {
        let number = |name: &str| -> Option<usize> {
            let number = name.strip_prefix("route[")?.strip_suffix("].copy")?;
            number.parse().ok()
        };
        let mut steps: Vec<(usize, &str)> = self
            .0
            .iter()
            .filter_map(|(name, value)| Some((number(name)?, value.as_str())))
            .collect();
        steps.sort_by_key(|(number, _)| *number);
        steps.into_iter().map(|(_, id)| id).collect()
    }

    pub fn set_steps(&mut self, steps: &[&str]) {
        self.0.retain(|(name, _)| !name.starts_with("route["));
        for (index, id) in steps.iter().enumerate() {
            self.set(&format!("route[{index}].copy"), id);
        }
    }

    fn set(&mut self, name: &str, value: impl ToString) {
        self.0.push((name.to_owned(), value.to_string()));
    }

    /// The table of an object. A value that fits no type of its key is written as a
    /// text, for the validator to refuse it. `stored` holds the patterns of the object
    /// before the change.
    pub(super) fn to_toml(&self, kind: Kind, id: &str, stored: &[String]) -> String {
        let mut text = Writer::table(&format!("[[{}]]", kind.name()));
        if !id.is_empty() {
            text.string("id", id);
        }
        match kind {
            Kind::Destination => {
                self.optional(&mut text, "label", "label");
                text.string("path", self.get("path"));
                self.optional(&mut text, "consumer", "consumer");
                self.flag(&mut text, "allow_delete", "allow_delete");
                self.optional(&mut text, "on_name_taken", "on_name_taken");
                self.optional(&mut text, "marker", "marker");
                self.flag(&mut text, "marker_in_parent", "marker_in_parent");
                self.optional(&mut text, "staging", "staging");
                self.flag(&mut text, "watches_subfolders", "watches_subfolders");
                self.optional(&mut text, "file_mode", "file_mode");
                self.number(&mut text, "file_group", "file_group");
                self.number(&mut text, "copy_timeout", "copy_timeout");
                self.number(&mut text, "expect_taken_within", "expect_taken_within");
                self.flag(&mut text, "choose_folder", "choose_folder");
                self.optional(&mut text, "subfolder", "subfolder");
                if !self.get("exclude").is_empty() {
                    self.patterns(&mut text, "exclude", stored);
                }
            }
            Kind::Queue => text.string("label", self.get("label")),
            Kind::Input => {
                self.optional(&mut text, "label", "label");
                text.string("path", self.get("path"));
                text.string("queue", self.get("queue"));
                self.number(&mut text, "scan_interval", "scan_interval");
                self.number(&mut text, "quiet_period", "quiet_period");
                self.flag(&mut text, "check_complete", "check_complete");
                self.number(&mut text, "reappear_days", "reappear_days");
                self.patterns(&mut text, "ignore", stored);
            }
            Kind::Entry => {
                for key in ["queue", "label", "description"] {
                    text.string(key, self.get(key));
                }
                // The form shows both. What is filled in beside the choice is written too, for
                // the validator to refuse: nothing that a person set goes without a word.
                let (steps, does_open) = (self.steps(), self.get(DOES) == OPENS);
                if does_open || !self.get("opens").is_empty() {
                    text.string("opens", self.get("opens"));
                }
                if !does_open || steps.iter().any(|id| !id.is_empty()) {
                    let copies = steps.into_iter().map(|id| Action::Copy(id.to_owned()));
                    text.route(&copies.chain([Action::Release]).collect::<Vec<_>>());
                }
            }
        }
        text.0
    }

    /// Writes the patterns of a field, one per line.
    fn patterns(&self, text: &mut Writer, key: &str, stored: &[String]) {
        let typed = plain_lines(self.get(key));
        // An imported pattern may hold a line break, which the lines of the field cannot
        // show: a field left as it was keeps the stored patterns.
        if typed == plain_lines(&stored.join("\n")) {
            text.strings(key, stored.iter().map(String::as_str));
        } else {
            text.strings(key, typed.split('\n').filter(|line| !line.is_empty()));
        }
    }

    /// Writes a text, unless the field is empty.
    pub(super) fn optional(&self, text: &mut Writer, key: &str, field: &str) {
        let value = self.get(field);
        if !value.is_empty() {
            text.string(key, value);
        }
    }

    /// Writes a box: a browser sends nothing for one that is not ticked.
    pub(super) fn flag(&self, text: &mut Writer, key: &str, field: &str) {
        match self.get(field) {
            "true" => text.value(key, true),
            "" | "false" => text.value(key, false),
            other => text.string(key, other),
        }
    }

    /// Writes a number, unless the field is empty.
    pub(super) fn number(&self, text: &mut Writer, key: &str, field: &str) {
        let typed = self.get(field).trim();
        if typed.is_empty() {
            return;
        }
        let (sign, digits) = match typed.strip_prefix('-') {
            Some(digits) => ("-", digits),
            None => ("", typed.strip_prefix('+').unwrap_or(typed)),
        };
        if digits.is_empty() || !digits.bytes().all(|byte| byte.is_ascii_digit()) {
            text.string(key, typed);
        } else {
            // TOML allows no leading zero.
            let digits = digits.trim_start_matches('0');
            let digits = if digits.is_empty() { "0" } else { digits };
            text.value(key, format_args!("{sign}{digits}"));
        }
    }
}

/// A browser shows each line end alike, and sends it as CRLF.
fn plain_lines(text: &str) -> String {
    text.replace("\r\n", "\n").replace('\r', "\n")
}

impl From<&Destination> for Fields {
    fn from(destination: &Destination) -> Self {
        let text = |value: &Option<String>| value.clone().unwrap_or_default();
        let mut fields = Self::default();
        fields.set("label", text(&destination.label));
        fields.set("path", &destination.path);
        fields.set("consumer", destination.consumer.as_str());
        fields.set("allow_delete", destination.allow_delete);
        fields.set("on_name_taken", destination.on_name_taken.as_str());
        fields.set("marker", text(&destination.marker));
        fields.set("marker_in_parent", destination.marker_in_parent);
        fields.set("staging", text(&destination.staging));
        fields.set("watches_subfolders", destination.watches_subfolders);
        fields.set("file_mode", text(&destination.file_mode));
        if let Some(group) = destination.file_group {
            fields.set("file_group", group);
        }
        fields.set("copy_timeout", destination.copy_timeout);
        if let Some(delay) = destination.expect_taken_within {
            fields.set("expect_taken_within", delay);
        }
        fields.set("choose_folder", destination.choose_folder);
        fields.set("subfolder", text(&destination.subfolder));
        fields.set("exclude", destination.exclude.join("\n"));
        fields
    }
}

impl From<&Queue> for Fields {
    fn from(queue: &Queue) -> Self {
        let mut fields = Self::default();
        fields.set("label", &queue.label);
        fields
    }
}

impl From<&Input> for Fields {
    fn from(input: &Input) -> Self {
        let mut fields = Self::default();
        fields.set("label", input.label.as_deref().unwrap_or_default());
        fields.set("path", &input.path);
        fields.set("queue", &input.queue);
        fields.set("scan_interval", input.scan_interval);
        fields.set("quiet_period", input.quiet_period);
        fields.set("check_complete", input.check_complete);
        fields.set("reappear_days", input.reappear_days);
        fields.set("ignore", input.ignore.join("\n"));
        fields
    }
}

impl From<&Entry> for Fields {
    fn from(entry: &Entry) -> Self {
        let mut fields = Self::default();
        fields.set("queue", &entry.queue);
        fields.set("label", &entry.label);
        fields.set("description", &entry.description);
        let copies = entry.route.iter().filter_map(|action| match action {
            Action::Copy(id) => Some(id.as_str()),
            Action::Release => None,
        });
        let mut steps: Vec<&str> = copies.collect();
        match &entry.opens {
            Some(queue) => {
                fields.set(DOES, OPENS);
                fields.set("opens", queue);
                // One to fill in, for a person who changes the choice.
                steps.push("");
            }
            None => fields.set(DOES, ROUTES),
        }
        fields.set_steps(&steps);
        fields
    }
}
