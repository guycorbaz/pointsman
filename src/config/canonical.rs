//! The only writer of configuration text.

use std::fmt::Write;

use super::{Action, Config, Consumer, OnNameTaken, SCHEMA};

/// Writes a configuration with every default, in a fixed order, so that equal
/// configurations have equal texts.
pub fn to_canonical_toml(config: &Config) -> String {
    let mut text = Writer(format!("schema = {SCHEMA}\n"));

    text.table("[store]");
    text.value("min_free_mb", config.store.min_free_mb);

    text.table("[snapshot]");
    text.value("enabled", config.snapshot.enabled);
    text.string("at", &config.snapshot.at);

    for destination in &config.destinations {
        text.table("[[destination]]");
        text.string("id", &destination.id);
        text.optional_string("label", destination.label.as_deref());
        text.string("path", &destination.path);
        text.string("consumer", name(&Consumer::ALL, destination.consumer));
        text.value("allow_delete", destination.allow_delete);
        text.string(
            "on_name_taken",
            name(&OnNameTaken::ALL, destination.on_name_taken),
        );
        text.optional_string("marker", destination.marker.as_deref());
        text.value("marker_in_parent", destination.marker_in_parent);
        text.optional_string("staging", destination.staging.as_deref());
        text.value("watches_subfolders", destination.watches_subfolders);
        text.optional_string("file_mode", destination.file_mode.as_deref());
        if let Some(group) = destination.file_group {
            text.value("file_group", group);
        }
        text.value("copy_timeout", destination.copy_timeout);
    }

    for queue in &config.queues {
        text.table("[[queue]]");
        text.string("id", &queue.id);
        text.string("label", &queue.label);
    }

    for input in &config.inputs {
        text.table("[[input]]");
        text.string("id", &input.id);
        text.optional_string("label", input.label.as_deref());
        text.string("path", &input.path);
        text.string("queue", &input.queue);
        text.value("scan_interval", input.scan_interval);
        text.value("quiet_period", input.quiet_period);
        text.value("check_complete", input.check_complete);
        text.value("reappear_days", input.reappear_days);
        let patterns: Vec<String> = input.ignore.iter().map(|pattern| quoted(pattern)).collect();
        text.value("ignore", format_args!("[{}]", patterns.join(", ")));
    }

    for entry in &config.entries {
        text.table("[[entry]]");
        text.string("id", &entry.id);
        text.string("queue", &entry.queue);
        text.string("label", &entry.label);
        text.string("description", &entry.description);
        text.0.push_str("route = [\n");
        for action in &entry.route {
            match action {
                Action::Copy(id) => text.line(format_args!("  {{ copy = {} }},", quoted(id))),
                Action::Release => text.line(format_args!("  {{ release = true }},")),
            }
        }
        text.0.push_str("]\n");
    }

    text.0
}

struct Writer(String);

impl Writer {
    fn line(&mut self, line: std::fmt::Arguments) {
        // Writing to a `String` cannot fail.
        let _ = writeln!(self.0, "{line}");
    }

    fn table(&mut self, header: &str) {
        self.line(format_args!("\n{header}"));
    }

    fn value(&mut self, key: &str, value: impl std::fmt::Display) {
        self.line(format_args!("{key} = {value}"));
    }

    fn string(&mut self, key: &str, value: &str) {
        self.value(key, quoted(value));
    }

    fn optional_string(&mut self, key: &str, value: Option<&str>) {
        if let Some(value) = value {
            self.string(key, value);
        }
    }
}

fn name<T: PartialEq>(names: &[(&'static str, T)], value: T) -> &'static str {
    names
        .iter()
        .find(|(_, known)| *known == value)
        .map_or("", |(name, _)| name)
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
