//! The only writer of configuration text.

use std::fmt::Write;

use super::{
    Action, AlertSettings, Config, Destination, Draft, Entry, Input, JournalSettings, Queue,
    SCHEMA, SmtpSettings, SnapshotSettings, StoreSettings,
};

/// Writes a configuration with every default, in a fixed order, so that equal
/// configurations have equal texts.
pub fn to_canonical_toml(config: &Config) -> String {
    Draft::new(config).to_toml()
}

/// The first line of every configuration text.
pub fn schema() -> String {
    format!("schema = {SCHEMA}\n")
}

/// The line of the address of Pointsman; nothing without one.
pub fn address(address: Option<&str>) -> String {
    let mut text = Writer(String::new());
    text.optional_string("address", address);
    text.0
}

/// The table of the mail server; nothing without one.
pub fn smtp(smtp: Option<&SmtpSettings>) -> String {
    let Some(smtp) = smtp else {
        return String::new();
    };
    let mut text = Writer::table("[smtp]");
    text.string("host", &smtp.host);
    text.value("port", smtp.port);
    text.string("security", smtp.security.as_str());
    text.optional_string("user", smtp.user.as_deref());
    text.string("sender", &smtp.sender);
    text.string("recipient", &smtp.recipient);
    text.0
}

/// The table of the alerts; nothing while it holds only defaults, so that a configuration
/// written before this table existed keeps its text. The keys of the arrival email and of
/// the digest came later: they are written only with another value than their default, so
/// that a table written before them keeps its text too.
pub fn alerts(alerts: &AlertSettings) -> String {
    let default = AlertSettings::default();
    if *alerts == default {
        return String::new();
    }
    let mut text = Writer::table("[alerts]");
    text.strings("kinds", alerts.kinds.iter().copied());
    text.string("language", alerts.language.code());
    if alerts.arrival != default.arrival {
        text.value("arrival", alerts.arrival);
    }
    if alerts.arrival_pause != default.arrival_pause {
        text.value("arrival_pause", alerts.arrival_pause);
    }
    if alerts.digest_days != default.digest_days {
        let days = alerts.digest_days.iter().copied();
        text.strings("digest_days", days.map(super::weekday_code));
    }
    if alerts.digest_at != default.digest_at {
        text.string("digest_at", &alerts.digest_at);
    }
    text.0
}

pub fn store(store: &StoreSettings) -> String {
    let mut text = Writer::table("[store]");
    text.value("min_free_mb", store.min_free_mb);
    text.value("purge", store.purge);
    text.value("retention_days", store.retention_days);
    text.value("fingerprint_days", store.fingerprint_days);
    text.0
}

pub fn snapshot(snapshot: &SnapshotSettings) -> String {
    let mut text = Writer::table("[snapshot]");
    text.value("enabled", snapshot.enabled);
    text.string("at", &snapshot.at);
    text.0
}

pub fn journal(journal: &JournalSettings) -> String {
    let mut text = Writer::table("[journal]");
    text.value("retention_days", journal.retention_days);
    text.0
}

pub fn destination(destination: &Destination) -> String {
    let mut text = Writer::table("[[destination]]");
    text.string("id", &destination.id);
    text.optional_string("label", destination.label.as_deref());
    text.string("path", &destination.path);
    text.string("consumer", destination.consumer.as_str());
    text.value("allow_delete", destination.allow_delete);
    text.string("on_name_taken", destination.on_name_taken.as_str());
    text.optional_string("marker", destination.marker.as_deref());
    text.value("marker_in_parent", destination.marker_in_parent);
    text.optional_string("staging", destination.staging.as_deref());
    text.value("watches_subfolders", destination.watches_subfolders);
    text.optional_string("file_mode", destination.file_mode.as_deref());
    if let Some(group) = destination.file_group {
        text.value("file_group", group);
    }
    text.value("copy_timeout", destination.copy_timeout);
    if let Some(delay) = destination.expect_taken_within {
        text.value("expect_taken_within", delay);
    }
    text.value("choose_folder", destination.choose_folder);
    // Alone, these two are errors.
    if destination.choose_folder {
        text.optional_string("subfolder", destination.subfolder.as_deref());
        text.strings("exclude", destination.exclude.iter().map(String::as_str));
    }
    text.0
}

pub fn queue(queue: &Queue) -> String {
    let mut text = Writer::table("[[queue]]");
    text.string("id", &queue.id);
    text.string("label", &queue.label);
    text.0
}

pub fn input(input: &Input) -> String {
    let mut text = Writer::table("[[input]]");
    text.string("id", &input.id);
    text.optional_string("label", input.label.as_deref());
    text.string("path", &input.path);
    text.string("queue", &input.queue);
    text.value("scan_interval", input.scan_interval);
    text.value("quiet_period", input.quiet_period);
    text.value("check_complete", input.check_complete);
    text.value("reappear_days", input.reappear_days);
    text.strings("ignore", input.ignore.iter().map(String::as_str));
    text.0
}

pub fn entry(entry: &Entry) -> String {
    let mut text = Writer::table("[[entry]]");
    text.string("id", &entry.id);
    text.string("queue", &entry.queue);
    text.string("label", &entry.label);
    text.string("description", &entry.description);
    match &entry.opens {
        Some(queue) => text.string("opens", queue),
        None => text.route(&entry.route),
    }
    text.0
}

/// One table of a configuration text.
pub struct Writer(pub String);

impl Writer {
    fn line(&mut self, line: std::fmt::Arguments) {
        // Writing to a `String` cannot fail.
        let _ = writeln!(self.0, "{line}");
    }

    pub fn table(header: &str) -> Self {
        Self(format!("\n{header}\n"))
    }

    pub fn value(&mut self, key: &str, value: impl std::fmt::Display) {
        self.line(format_args!("{key} = {value}"));
    }

    pub fn string(&mut self, key: &str, value: &str) {
        self.value(key, quoted(value));
    }

    fn optional_string(&mut self, key: &str, value: Option<&str>) {
        if let Some(value) = value {
            self.string(key, value);
        }
    }

    pub fn strings<'a>(&mut self, key: &str, values: impl Iterator<Item = &'a str>) {
        let values: Vec<String> = values.map(quoted).collect();
        self.value(key, format_args!("[{}]", values.join(", ")));
    }

    pub fn route(&mut self, route: &[Action]) {
        self.line(format_args!("route = ["));
        for action in route {
            match action {
                Action::Copy(id) => self.line(format_args!("  {{ copy = {} }},", quoted(id))),
                Action::Release => self.line(format_args!("  {{ release = true }},")),
            }
        }
        self.line(format_args!("]"));
    }
}

/// A TOML basic string.
fn quoted(value: &str) -> String {
    let mut text = String::with_capacity(value.len() + 2);
    text.push('"');
    for c in value.chars() {
        match c {
            '"' | '\\' => {
                text.push('\\');
                text.push(c);
            }
            c if c.is_control() => {
                let _ = write!(text, "\\u{:04X}", u32::from(c));
            }
            c => text.push(c),
        }
    }
    text.push('"');
    text
}
