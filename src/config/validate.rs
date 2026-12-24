//! The one validator. It reports every error it finds and never reads the file system.

use std::collections::{HashMap, HashSet};
use std::path::PathBuf;

use globset::Glob;
use toml::de::{DeTable, DeValue};
use toml::{Spanned, de};

use super::{
    Action, AlertSettings, Checked, Code, Config, Consumer, Destination, Entry, Finding,
    INCIDENT_KINDS, Input, JournalSettings, LANGUAGES, Lines, OnNameTaken, Queue, SCHEMA, Security,
    Severity, SmtpSettings, SnapshotSettings, StoreSettings, WEEKDAYS, is_folder_name, is_inside,
};

const LONGEST_ID: usize = 48;
const LONGEST_LABEL: usize = 80;
const LONGEST_DESCRIPTION: usize = 200;
const LONGEST_PATTERN: usize = 200;
const LONGEST_ADDRESS: usize = 200;
/// Of a host name, as the names of the network allow.
const LONGEST_HOST: usize = 253;
const LONGEST_USER: usize = 200;
/// In days.
const SHORTEST_PERIOD: i64 = 7;
const LONGEST_PERIOD: i64 = 36_500;

/// A file of 1 MiB can hold millions of overlapping folder pairs; past this
/// many errors, the rest is not reported. The titles of the lists, in `config.ftl`
/// and `configurator.ftl`, name this number.
const MOST_ERRORS: usize = 1000;

/// A configuration text as parsed, before any rule is applied.
type RawConfig<'t> = DeTable<'t>;

pub fn syntax_findings(text: &str, errors: &[de::Error]) -> Vec<Finding> {
    let lines = LineIndex::new(text);
    let mut findings: Vec<Finding> = errors
        .iter()
        .take(MOST_ERRORS)
        .map(|error| {
            let offset = error.span().map_or(0, |span| span.start);
            let (line, column) = lines.position(text, offset);
            let detail = format!("{} (column {column})", error.message());
            Finding::new(Code::TomlSyntax, "", Some(line), &[("detail", &detail)])
        })
        .collect();
    sort(&mut findings);
    findings
}

pub fn sort(findings: &mut [Finding]) {
    findings.sort_by(|a, b| (a.line, &a.path).cmp(&(b.line, &b.path)));
}

pub fn validate(
    raw: &RawConfig,
    text: &str,
    data_folders: &[PathBuf],
) -> Result<Checked, Vec<Finding>> {
    let mut check = Check {
        index: LineIndex::new(text),
        data_folders,
        lines: Lines::new(),
        copies: Vec::new(),
        findings: Vec::new(),
        errors: 0,
    };
    let config = check.config(raw);
    check.references(&config);
    check.folders(&config);

    sort(&mut check.findings);
    if check.errors > 0 {
        check
            .findings
            .retain(|finding| finding.code.severity() == Severity::Error);
        return Err(check.findings);
    }
    Ok(Checked {
        config,
        warnings: check.findings,
        lines: check.lines,
    })
}

/// Start of each line, to turn a byte offset into a line number.
struct LineIndex(Vec<usize>);

impl LineIndex {
    fn new(text: &str) -> Self {
        let breaks = text.bytes().enumerate().filter(|(_, byte)| *byte == b'\n');
        Self(
            std::iter::once(0)
                .chain(breaks.map(|(at, _)| at + 1))
                .collect(),
        )
    }

    /// 1-based line.
    fn line(&self, offset: usize) -> usize {
        self.0.partition_point(|start| *start <= offset)
    }

    /// 1-based line and column, the latter in characters.
    fn position(&self, text: &str, offset: usize) -> (usize, usize) {
        let line = self.line(offset);
        let before = text.get(self.0[line - 1]..offset).unwrap_or_default();
        (line, before.chars().count() + 1)
    }
}

/// One table of the file with its place in the configuration.
struct Table<'t, 'i> {
    values: &'t DeTable<'i>,
    /// `input[0]`, or nothing for the top level.
    path: String,
    line: usize,
}

impl Table<'_, '_> {
    fn key_path(&self, key: &str) -> String {
        if self.path.is_empty() {
            key.to_owned()
        } else {
            format!("{}.{key}", self.path)
        }
    }
}

/// Reads the raw tables into a `Config` and collects the findings.
///
/// An unusable value is reported once and read as an empty text, which the rules
/// between objects skip; the resulting `Config` is dropped because of the error.
struct Check<'d> {
    index: LineIndex,
    data_folders: &'d [PathBuf],
    lines: Lines,
    /// Path and destination id of every copy action.
    copies: Vec<(String, String)>,
    findings: Vec<Finding>,
    errors: usize,
}

impl Check<'_> {
    fn report(&mut self, code: Code, path: &str, line: usize, args: &[(&'static str, &str)]) {
        if code.severity() == Severity::Error {
            self.errors += 1;
            if self.errors > MOST_ERRORS {
                return;
            }
        }
        self.findings
            .push(Finding::new(code, path, Some(line), args));
    }

    /// Reports on a key that was read, at its line.
    fn report_key(&mut self, code: Code, path: &str, args: &[(&'static str, &str)]) {
        let line = self.lines.get(path).copied().unwrap_or(1);
        self.report(code, path, line, args);
    }

    // ---- objects ----

    fn config(&mut self, raw: &RawConfig) -> Config {
        let top = Table {
            values: raw,
            path: String::new(),
            line: 1,
        };
        self.known_keys(
            &top,
            &[
                "schema",
                "address",
                "store",
                "snapshot",
                "journal",
                "smtp",
                "alerts",
                "destination",
                "queue",
                "input",
                "entry",
            ],
        );
        self.schema(&top);
        let (store, snapshot) = (self.store(&top), self.snapshot(&top));
        Config {
            address: self.address(&top),
            journal: self.journal(&top, &store),
            store,
            snapshot,
            smtp: self.smtp(&top),
            alerts: self.alerts(&top),
            destinations: self.objects(&top, "destination", Self::destination),
            queues: self.objects(&top, "queue", Self::queue),
            inputs: self.objects(&top, "input", Self::input),
            entries: self.objects(&top, "entry", Self::entry),
        }
    }

    fn schema(&mut self, top: &Table) {
        let Some(value) = self.value(top, "schema") else {
            self.report(Code::SchemaMissing, "schema", 1, &[]);
            return;
        };
        let DeValue::Integer(integer) = value.get_ref() else {
            self.wrong_type("schema", "schema", "integer");
            return;
        };
        if parse_integer(integer) != Some(SCHEMA) {
            let args = [
                ("found", integer.as_str()),
                ("supported", &SCHEMA.to_string()),
            ];
            self.report_key(Code::SchemaUnsupported, "schema", &args);
        }
    }

    fn store(&mut self, top: &Table) -> StoreSettings {
        let empty = DeTable::new();
        let table = self.section(top, "store", &empty);
        let known = ["min_free_mb", "purge", "retention_days", "fingerprint_days"];
        self.known_keys(&table, &known);
        let default = StoreSettings::default();
        let settings = StoreSettings {
            min_free_mb: self.integer(&table, "min_free_mb", default.min_free_mb, 100, 1_048_576),
            purge: self.boolean(&table, "purge", default.purge),
            retention_days: self.period(&table, "retention_days", default.retention_days),
            fingerprint_days: self.period(&table, "fingerprint_days", default.fingerprint_days),
        };
        // The content must be known when the file of an expired document comes back. A default
        // stands for a refused period.
        let is_refused = |found: &Finding| {
            let path = found.path.as_str();
            ["store.retention_days", "store.fingerprint_days"].contains(&path)
        };
        if settings.fingerprint_days <= settings.retention_days
            && !self.findings.iter().any(is_refused)
        {
            self.report_shorter(
                Code::RetentionFingerprintsShorter,
                &table.key_path("fingerprint_days"),
                settings.fingerprint_days,
                settings.retention_days,
            );
        }
        settings
    }

    /// Reports a period that is too short for the one of the originals.
    fn report_shorter(&mut self, code: Code, own: &str, days: i64, originals: i64) {
        let (days, originals) = (days.to_string(), originals.to_string());
        let args = [("days", days.as_str()), ("originals", originals.as_str())];
        // The default may be what is too short.
        let path = if self.lines.contains_key(own) {
            own
        } else {
            "store.retention_days"
        };
        self.report_key(code, path, &args);
    }

    /// The events of a document must not go before its original.
    fn journal(&mut self, top: &Table, store: &StoreSettings) -> JournalSettings {
        let empty = DeTable::new();
        let table = self.section(top, "journal", &empty);
        self.known_keys(&table, &["retention_days"]);
        let default = JournalSettings::default().retention_days;
        let retention_days = self.period(&table, "retention_days", default);
        // A default stands for a refused period.
        let is_refused = |found: &Finding| {
            found.path.ends_with(".retention_days")
                && found.code != Code::RetentionFingerprintsShorter
        };
        if retention_days < store.retention_days && !self.findings.iter().any(is_refused) {
            let own = table.key_path("retention_days");
            let code = Code::RetentionJournalShorter;
            self.report_shorter(code, &own, retention_days, store.retention_days);
        }
        JournalSettings { retention_days }
    }

    fn snapshot(&mut self, top: &Table) -> SnapshotSettings {
        let empty = DeTable::new();
        let table = self.section(top, "snapshot", &empty);
        self.known_keys(&table, &["enabled", "at"]);
        let default = SnapshotSettings::default();
        let enabled = self.boolean(&table, "enabled", default.enabled);
        let at = match self.string(&table, "at") {
            None => default.at,
            Some(at) => {
                if !is_time_of_day(&at) {
                    self.report_key(Code::TimeInvalid, &table.key_path("at"), &[("key", "at")]);
                }
                at
            }
        };
        SnapshotSettings { enabled, at }
    }

    /// The address under which people open Pointsman. It goes into every email, so it must
    /// hold no secret.
    fn address(&mut self, top: &Table) -> Option<String> {
        let address = self.filled_string(top, "address")?.trim().to_owned();
        let (scheme, rest) = address.split_once("://").unwrap_or(("", &address));
        let host = rest.split(['/', '?', '#']).next().unwrap_or_default();
        // Wherever it stands, also in an address that is wrong otherwise.
        if address.contains('@') {
            // Not quoted: what stands there may be a password.
            self.report_key(Code::AddressCredentials, "address", &[]);
            return None;
        }
        let is_web = ["http", "https"]
            .iter()
            .any(|known| scheme.eq_ignore_ascii_case(known));
        let is_plain = |c: char| !c.is_whitespace() && !c.is_control() && !"?#\\".contains(c);
        if !is_web
            || host.is_empty()
            || !address.chars().all(is_plain)
            || address.chars().count() > LONGEST_ADDRESS
        {
            let args = [("address", address.as_str())];
            self.report_key(Code::AddressInvalid, "address", &args);
            return None;
        }
        Some(address)
    }

    /// The mail server. Without the table there is none, and Pointsman sends no email.
    fn smtp(&mut self, top: &Table) -> Option<SmtpSettings> {
        if !top.values.contains_key("smtp") {
            return None;
        }
        let empty = DeTable::new();
        let table = self.section(top, "smtp", &empty);
        if std::ptr::eq(table.values, &empty) {
            // Not a table: reported.
            return None;
        }
        let known = ["host", "port", "security", "user", "sender", "recipient"];
        self.known_keys(&table, &known);
        Some(SmtpSettings {
            host: self.required(&table, "host", Self::host),
            port: self.integer(&table, "port", SmtpSettings::PORT, 1, 65_535),
            security: self.choice(&table, "security", &Security::ALL, Security::Starttls),
            user: self.line_of_text(&table, "user", LONGEST_USER),
            sender: self.required(&table, "sender", Self::email),
            recipient: self.required(&table, "recipient", Self::email),
        })
    }

    /// The name or the IP address of a host, alone.
    fn host(&mut self, table: &Table, key: &str) -> Option<String> {
        let host = self.filled_string(table, key)?.trim().to_owned();
        let is_plain = |c: char| c.is_ascii_alphanumeric() || ".-:".contains(c);
        // One colon would be a port; an IPv6 address has more.
        let has_port = host.matches(':').count() == 1;
        if host.len() > LONGEST_HOST || !host.chars().all(is_plain) || has_port {
            let args = [("host", host.as_str())];
            self.report_key(Code::HostInvalid, &table.key_path(key), &args);
        }
        Some(host)
    }

    /// One email address, without a name beside it.
    fn email(&mut self, table: &Table, key: &str) -> Option<String> {
        let address = self.filled_string(table, key)?.trim().to_owned();
        if address.parse::<lettre::Address>().is_err() {
            let args = [("key", key), ("value", address.as_str())];
            self.report_key(Code::EmailInvalid, &table.key_path(key), &args);
        }
        Some(address)
    }

    /// What sends an email. The kinds are a set: their order and a repeated one mean nothing.
    fn alerts(&mut self, top: &Table) -> AlertSettings {
        let empty = DeTable::new();
        let table = self.section(top, "alerts", &empty);
        let known = [
            "kinds",
            "language",
            "arrival",
            "arrival_pause",
            "digest_days",
            "digest_at",
        ];
        self.known_keys(&table, &known);
        let default = AlertSettings::default();
        let kinds = match self.chosen(&table, "kinds", &INCIDENT_KINDS) {
            None => default.kinds,
            Some(chosen) => INCIDENT_KINDS
                .into_iter()
                .filter(|kind| chosen.iter().any(|it| it == kind))
                .collect(),
        };
        // A set as well; an empty one means no digest.
        let codes = WEEKDAYS.map(|(code, _)| code);
        let digest_days = match self.chosen(&table, "digest_days", &codes) {
            None => default.digest_days,
            Some(chosen) => WEEKDAYS
                .into_iter()
                .filter(|(code, _)| chosen.iter().any(|it| it == code))
                .map(|(_, day)| day)
                .collect(),
        };
        let digest_at = match self.string(&table, "digest_at") {
            None => default.digest_at,
            Some(at) => {
                if !is_time_of_day(&at) {
                    let args = [("key", "digest_at")];
                    self.report_key(Code::TimeInvalid, &table.key_path("digest_at"), &args);
                }
                at
            }
        };
        AlertSettings {
            digest_days,
            digest_at,
            kinds,
            language: self.choice(&table, "language", &LANGUAGES, default.language),
            arrival: self.boolean(&table, "arrival", default.arrival),
            // From one minute to one week.
            arrival_pause: self.integer(&table, "arrival_pause", default.arrival_pause, 1, 10_080),
        }
    }

    /// The values chosen in a list of allowed ones; `None` without the key.
    fn chosen(&mut self, table: &Table, key: &str, allowed: &[&str]) -> Option<Vec<String>> {
        let path = table.key_path(key);
        let items = match self.value(table, key)?.get_ref() {
            DeValue::Array(items) => items,
            _ => {
                self.wrong_type(&path, key, "strings");
                return None;
            }
        };
        let mut chosen = Vec::new();
        for (index, item) in items.iter().enumerate() {
            let path = format!("{path}[{index}]");
            let line = self.index.line(item.span().start);
            match item.get_ref() {
                DeValue::String(value) if allowed.contains(&value.as_ref()) => {
                    chosen.push(value.clone().into_owned());
                }
                DeValue::String(_) => {
                    let args = [("key", key), ("allowed", &allowed.join(", "))];
                    self.report(Code::ValueAllowed, &path, line, &args);
                }
                _ => {
                    let args = [("key", key), ("expected", "strings")];
                    self.report(Code::ValueType, &path, line, &args);
                }
            }
        }
        Some(chosen)
    }

    fn destination(&mut self, table: &Table) -> Destination {
        self.known_keys(
            table,
            &[
                "id",
                "label",
                "path",
                "consumer",
                "allow_delete",
                "on_name_taken",
                "marker",
                "marker_in_parent",
                "staging",
                "watches_subfolders",
                "file_mode",
                "file_group",
                "copy_timeout",
                "expect_taken_within",
                "choose_folder",
                "subfolder",
                "exclude",
            ],
        );
        let destination = Destination {
            id: self.id(table),
            label: self.line_of_text(table, "label", LONGEST_LABEL),
            path: self.required(table, "path", Self::folder),
            consumer: self.choice(table, "consumer", &Consumer::ALL, Consumer::Unknown),
            allow_delete: self.boolean(table, "allow_delete", false),
            on_name_taken: self.choice(
                table,
                "on_name_taken",
                &OnNameTaken::ALL,
                OnNameTaken::Suffix,
            ),
            marker: self.marker(table),
            marker_in_parent: self.boolean(table, "marker_in_parent", false),
            staging: self.folder(table, "staging"),
            watches_subfolders: self.boolean(table, "watches_subfolders", false),
            file_mode: self.file_mode(table),
            file_group: self
                .value(table, "file_group")
                .is_some()
                .then(|| self.integer(table, "file_group", 0, 0, 4_294_967_294)),
            copy_timeout: self.integer(table, "copy_timeout", Destination::COPY_TIMEOUT, 10, 3600),
            expect_taken_within: self
                .value(table, "expect_taken_within")
                .is_some()
                .then(|| self.integer(table, "expect_taken_within", 1440, 1, 43_200)),
            choose_folder: self.boolean(table, "choose_folder", false),
            subfolder: self.subfolder(table),
            exclude: self.patterns(table, "exclude"),
        };
        if !destination.choose_folder {
            for (is_set, key, code) in [
                (
                    destination.subfolder.is_some(),
                    "subfolder",
                    Code::SubfolderNeedsChooseFolder,
                ),
                (
                    !destination.exclude.is_empty(),
                    "exclude",
                    Code::ExcludeNeedsChooseFolder,
                ),
            ] {
                if is_set {
                    self.report_key(code, &table.key_path(key), &[]);
                }
            }
        }
        if destination.allow_delete && destination.consumer != Consumer::Takes {
            let path = table.key_path("allow_delete");
            self.report_key(Code::AllowDeleteNotTakes, &path, &[]);
        }
        if destination.expect_taken_within.is_some() {
            let path = table.key_path("expect_taken_within");
            if destination.consumer != Consumer::Takes {
                self.report_key(Code::ExpectTakenWithinNotTakes, &path, &[]);
            } else if self.value(table, "marker").is_none() {
                self.report_key(Code::ExpectTakenWithinNeedsMarker, &path, &[]);
            }
        }
        destination
    }

    fn queue(&mut self, table: &Table) -> Queue {
        self.known_keys(table, &["id", "label"]);
        Queue {
            id: self.id(table),
            label: self.required(table, "label", |check, table, key| {
                check.line_of_text(table, key, LONGEST_LABEL)
            }),
        }
    }

    fn input(&mut self, table: &Table) -> Input {
        self.known_keys(
            table,
            &[
                "id",
                "label",
                "path",
                "queue",
                "scan_interval",
                "quiet_period",
                "check_complete",
                "reappear_days",
                "ignore",
            ],
        );
        Input {
            id: self.id(table),
            label: self.line_of_text(table, "label", LONGEST_LABEL),
            path: self.required(table, "path", Self::folder),
            queue: self.required(table, "queue", Self::filled_string),
            scan_interval: self.integer(table, "scan_interval", Input::SCAN_INTERVAL, 2, 3600),
            quiet_period: self.integer(table, "quiet_period", Input::QUIET_PERIOD, 5, 86_400),
            check_complete: self.boolean(table, "check_complete", true),
            reappear_days: self.integer(table, "reappear_days", Input::REAPPEAR_DAYS, 0, 90),
            ignore: self.patterns(table, "ignore"),
        }
    }

    fn entry(&mut self, table: &Table) -> Entry {
        self.known_keys(
            table,
            &["id", "queue", "label", "description", "route", "opens"],
        );
        let has = |key: &str| table.values.contains_key(key);
        let (has_route, has_opens) = (has("route"), has("opens"));
        let entry = Entry {
            id: self.id(table),
            queue: self.required(table, "queue", Self::filled_string),
            label: self.required(table, "label", |check, table, key| {
                check.line_of_text(table, key, LONGEST_LABEL)
            }),
            description: self.required(table, "description", |check, table, key| {
                check.line_of_text(table, key, LONGEST_DESCRIPTION)
            }),
            route: self.route(table, "route").unwrap_or_default(),
            opens: self.filled_string(table, "opens"),
        };
        if has_route && has_opens {
            self.report_key(Code::EntryBoth, &table.key_path("opens"), &[]);
        } else if !has_route && !has_opens {
            let path = table.key_path("route");
            self.report(Code::EntryNeither, &path, table.line, &[]);
        }
        if entry.opens.as_ref() == Some(&entry.queue) {
            let path = table.key_path("opens");
            self.report_key(Code::EntryOpensOwnQueue, &path, &[]);
        }
        entry
    }

    // ---- values ----

    /// The value of a key, after noting its line.
    fn value<'t, 'i>(
        &mut self,
        table: &Table<'t, 'i>,
        key: &str,
    ) -> Option<&'t Spanned<DeValue<'i>>> {
        let (name, value) = table.values.get_key_value(key)?;
        let line = self.index.line(name.span().start);
        self.lines.insert(table.key_path(key), line);
        Some(value)
    }

    fn known_keys(&mut self, table: &Table, known: &[&str]) {
        for name in table.values.keys() {
            let key = name.get_ref().as_ref();
            if !known.contains(&key) {
                let line = self.index.line(name.span().start);
                let path = table.key_path(key);
                self.report(Code::KeyUnknown, &path, line, &[("key", key)]);
            }
        }
    }

    fn wrong_type(&mut self, path: &str, key: &str, expected: &str) {
        self.report_key(
            Code::ValueType,
            path,
            &[("key", key), ("expected", expected)],
        );
    }

    /// A `[name]` table; an absent one has every default.
    fn section<'t, 'i>(
        &mut self,
        top: &Table<'t, 'i>,
        name: &str,
        empty: &'t DeTable<'i>,
    ) -> Table<'t, 'i> {
        let values = match self.value(top, name).map(Spanned::get_ref) {
            None => empty,
            Some(DeValue::Table(values)) => values,
            Some(_) => {
                self.wrong_type(name, name, "table");
                empty
            }
        };
        Table {
            values,
            path: name.to_owned(),
            line: self.lines.get(name).copied().unwrap_or(1),
        }
    }

    /// The `[[name]]` tables, in their order.
    fn objects<T>(
        &mut self,
        top: &Table,
        name: &str,
        read: impl Fn(&mut Self, &Table) -> T,
    ) -> Vec<T> {
        let items = match self.value(top, name).map(Spanned::get_ref) {
            None => return Vec::new(),
            Some(DeValue::Array(items)) => items,
            Some(_) => {
                self.wrong_type(name, name, "tables");
                return Vec::new();
            }
        };
        let mut objects = Vec::new();
        for (index, item) in items.iter().enumerate() {
            let path = format!("{name}[{index}]");
            let line = self.index.line(item.span().start);
            if let DeValue::Table(values) = item.get_ref() {
                objects.push(read(self, &Table { values, path, line }));
            } else {
                self.lines.insert(path.clone(), line);
                self.wrong_type(&path, name, "table");
                // An empty object keeps the place of this one, so that the paths
                // of the next ones stay right; its own findings mean nothing.
                let (findings, errors) = (self.findings.len(), self.errors);
                let values = &DeTable::new();
                objects.push(read(self, &Table { values, path, line }));
                self.findings.truncate(findings);
                self.errors = errors;
            }
        }
        objects
    }

    /// Reports an absent key, and reads it as empty.
    fn required<T: Default>(
        &mut self,
        table: &Table,
        key: &str,
        read: impl Fn(&mut Self, &Table, &str) -> Option<T>,
    ) -> T {
        if !table.values.contains_key(key) {
            let path = table.key_path(key);
            self.report(Code::KeyMissing, &path, table.line, &[("key", key)]);
        }
        read(self, table, key).unwrap_or_default()
    }

    fn string(&mut self, table: &Table, key: &str) -> Option<String> {
        let value = self.value(table, key)?;
        if let DeValue::String(text) = value.get_ref() {
            return Some(text.clone().into_owned());
        }
        self.wrong_type(&table.key_path(key), key, "string");
        None
    }

    fn boolean(&mut self, table: &Table, key: &str, default: bool) -> bool {
        match self.value(table, key).map(Spanned::get_ref) {
            None => default,
            Some(DeValue::Boolean(value)) => *value,
            Some(_) => {
                self.wrong_type(&table.key_path(key), key, "boolean");
                default
            }
        }
    }

    fn integer(&mut self, table: &Table, key: &str, default: i64, min: i64, max: i64) -> i64 {
        let Some(value) = self.value(table, key) else {
            return default;
        };
        let path = table.key_path(key);
        let DeValue::Integer(integer) = value.get_ref() else {
            self.wrong_type(&path, key, "integer");
            return default;
        };
        match parse_integer(integer) {
            Some(number) if (min..=max).contains(&number) => number,
            _ => {
                let (min, max) = (min.to_string(), max.to_string());
                let args = [("key", key), ("min", min.as_str()), ("max", max.as_str())];
                self.report_key(Code::NumberRange, &path, &args);
                default
            }
        }
    }

    /// A number of days that something is kept.
    fn period(&mut self, table: &Table, key: &str, default: i64) -> i64 {
        if let Some(DeValue::Integer(days)) = self.value(table, key).map(Spanned::get_ref)
            && parse_integer(days).is_some_and(|days| days < SHORTEST_PERIOD)
        {
            let args = [("min", &*SHORTEST_PERIOD.to_string())];
            self.report_key(Code::RetentionFloor, &table.key_path(key), &args);
            return default;
        }
        self.integer(table, key, default, SHORTEST_PERIOD, LONGEST_PERIOD)
    }

    fn choice<T: Copy>(&mut self, table: &Table, key: &str, names: &[(&str, T)], default: T) -> T {
        let Some(text) = self.string(table, key) else {
            return default;
        };
        if let Some((_, value)) = names.iter().find(|(name, _)| *name == text) {
            return *value;
        }
        let allowed: Vec<&str> = names.iter().map(|(name, _)| *name).collect();
        let args = [("key", key), ("allowed", &allowed.join(", "))];
        self.report_key(Code::ValueAllowed, &table.key_path(key), &args);
        default
    }

    fn id(&mut self, table: &Table) -> String {
        self.required(table, "id", |check, table, key| {
            let id = check.string(table, key)?;
            if !is_id(&id) {
                check.report_key(Code::IdInvalid, &table.key_path(key), &[("id", &id)]);
            }
            Some(id)
        })
    }

    fn filled_string(&mut self, table: &Table, key: &str) -> Option<String> {
        let text = self.string(table, key)?;
        if text.is_empty() {
            self.report_key(Code::TextEmpty, &table.key_path(key), &[("key", key)]);
            return None;
        }
        Some(text)
    }

    /// A label or a description, without the white space around it.
    fn line_of_text(&mut self, table: &Table, key: &str, longest: usize) -> Option<String> {
        let text = self.string(table, key)?.trim().to_owned();
        let path = table.key_path(key);
        if text.is_empty() {
            self.report_key(Code::TextEmpty, &path, &[("key", key)]);
        }
        if text.chars().count() > longest {
            let args = [("key", key), ("max", &longest.to_string())];
            self.report_key(Code::TextTooLong, &path, &args);
        }
        if text.chars().any(breaks_line) {
            self.report_key(Code::TextMultiline, &path, &[("key", key)]);
        }
        Some(text)
    }

    /// An absolute path, outside the data folder.
    fn folder(&mut self, table: &Table, key: &str) -> Option<String> {
        let folder = self.filled_string(table, key)?;
        let path = table.key_path(key);
        let code = if !folder.starts_with('/') {
            Code::PathNotAbsolute
        } else if folder[1..].split('/').any(is_special_component) {
            Code::PathNotNormal
        } else if self
            .data_folders
            .iter()
            .filter_map(|data| data.to_str())
            .any(|data| is_inside(&folder, data))
        {
            Code::PathInsideData
        } else {
            return Some(folder);
        };
        self.report_key(code, &path, &[("path", &folder)]);
        None
    }

    fn marker(&mut self, table: &Table) -> Option<String> {
        let marker = self.string(table, "marker")?;
        // An absolute, empty or unfinished path has an empty component.
        if marker.split('/').any(is_special_component) {
            let args = [("marker", marker.as_str())];
            self.report_key(Code::MarkerInvalid, &table.key_path("marker"), &args);
        }
        Some(marker)
    }

    fn file_mode(&mut self, table: &Table) -> Option<String> {
        let mode = self.string(table, "file_mode")?;
        let valid = matches!(mode.len(), 3 | 4)
            && mode.bytes().all(|digit| digit.is_ascii_digit())
            && u32::from_str_radix(&mode, 8).is_ok_and(|bits| bits & 0o600 == 0o600);
        if !valid {
            let args = [("value", mode.as_str())];
            self.report_key(Code::FileModeInvalid, &table.key_path("file_mode"), &args);
        }
        Some(mode)
    }

    /// The name of one folder inside a chosen one.
    fn subfolder(&mut self, table: &Table) -> Option<String> {
        let name = self.string(table, "subfolder")?;
        if !is_folder_name(&name) || name.chars().any(breaks_line) {
            let args = [("name", name.as_str())];
            self.report_key(Code::SubfolderInvalid, &table.key_path("subfolder"), &args);
        }
        Some(name)
    }

    /// Patterns of names.
    fn patterns(&mut self, table: &Table, key: &'static str) -> Vec<String> {
        let path = table.key_path(key);
        let items = match self.value(table, key).map(Spanned::get_ref) {
            None => return Vec::new(),
            Some(DeValue::Array(items)) => items,
            Some(_) => {
                self.wrong_type(&path, key, "strings");
                return Vec::new();
            }
        };
        let mut patterns = Vec::new();
        for (index, item) in items.iter().enumerate() {
            let path = format!("{path}[{index}]");
            let line = self.index.line(item.span().start);
            let DeValue::String(pattern) = item.get_ref() else {
                let args = [("key", key), ("expected", "strings")];
                self.report(Code::ValueType, &path, line, &args);
                continue;
            };
            if pattern.is_empty() {
                self.report(Code::TextEmpty, &path, line, &[("key", key)]);
            } else if pattern.chars().count() > LONGEST_PATTERN {
                let args = [("key", key), ("max", &LONGEST_PATTERN.to_string())];
                self.report(Code::TextTooLong, &path, line, &args);
            } else if let Err(error) = Glob::new(pattern) {
                let detail = error.kind().to_string();
                let args = [("pattern", pattern.as_ref()), ("detail", &detail)];
                self.report(Code::GlobInvalid, &path, line, &args);
            }
            patterns.push(pattern.clone().into_owned());
        }
        patterns
    }

    fn route(&mut self, table: &Table, key: &str) -> Option<Vec<Action>> {
        let path = table.key_path(key);
        let DeValue::Array(items) = self.value(table, key)?.get_ref() else {
            self.wrong_type(&path, key, "tables");
            return None;
        };
        let mut actions = Vec::new();
        let mut copies = 0;
        let mut releases = 0;
        let mut copied = HashSet::new();
        for (index, item) in items.iter().enumerate() {
            let step = format!("{path}[{index}]");
            let line = self.index.line(item.span().start);
            let DeValue::Table(values) = item.get_ref() else {
                self.report(Code::RouteAction, &step, line, &[]);
                continue;
            };
            let action = Table {
                values,
                path: step,
                line,
            };
            self.known_keys(&action, &["copy", "release"]);
            let has_copy = values.contains_key("copy");
            let has_release = values.contains_key("release");
            if has_copy == has_release {
                self.report(Code::RouteAction, &action.path, line, &[]);
            }
            if has_copy {
                copies += 1;
                let id = self.filled_string(&action, "copy").unwrap_or_default();
                let path = action.key_path("copy");
                if !id.is_empty() && !copied.insert(id.clone()) {
                    self.report_key(Code::RouteCopyRepeated, &path, &[("id", &id)]);
                }
                self.copies.push((path, id.clone()));
                actions.push(Action::Copy(id));
            }
            if has_release {
                releases += 1;
                let path = action.key_path("release");
                if !self.boolean(&action, "release", true) {
                    self.report_key(Code::ReleaseValue, &path, &[]);
                }
                if releases > 1 || index + 1 != items.len() {
                    self.report_key(Code::RouteReleasePosition, &path, &[]);
                }
                actions.push(Action::Release);
            }
        }
        if copies == 0 {
            self.report_key(Code::RouteNoCopy, &path, &[]);
        }
        if releases == 0 {
            self.report_key(Code::RouteReleaseMissing, &path, &[]);
        }
        Some(actions)
    }

    // ---- rules between objects ----

    fn references(&mut self, config: &Config) {
        self.unique_ids("destination", config.destinations.iter().map(|d| &d.id));
        self.unique_ids("queue", config.queues.iter().map(|queue| &queue.id));
        self.unique_ids("input", config.inputs.iter().map(|input| &input.id));
        self.unique_ids("entry", config.entries.iter().map(|entry| &entry.id));

        let queues: HashSet<&str> = config.queues.iter().map(|q| q.id.as_str()).collect();
        let destinations: HashSet<&str> =
            config.destinations.iter().map(|d| d.id.as_str()).collect();

        for (index, input) in config.inputs.iter().enumerate() {
            self.queue_exists(&format!("input[{index}].queue"), &input.queue, &queues);
        }
        let mut labels = HashSet::new();
        for (index, entry) in config.entries.iter().enumerate() {
            self.queue_exists(&format!("entry[{index}].queue"), &entry.queue, &queues);
            if let Some(opens) = &entry.opens {
                self.queue_exists(&format!("entry[{index}].opens"), opens, &queues);
            }
            if !entry.label.is_empty()
                && !entry.queue.is_empty()
                && !labels.insert((&entry.queue, &entry.label))
            {
                let args = [
                    ("queue", entry.queue.as_str()),
                    ("label", entry.label.as_str()),
                ];
                self.report_key(
                    Code::LabelDuplicate,
                    &format!("entry[{index}].label"),
                    &args,
                );
            }
        }
        for (path, id) in std::mem::take(&mut self.copies) {
            if !id.is_empty() && !destinations.contains(id.as_str()) {
                self.report_key(Code::RefDestination, &path, &[("id", &id)]);
            }
        }
        self.one_chosen_folder(config);
    }

    /// A person chooses one folder with an entry, so only one destination can ask for it.
    fn one_chosen_folder(&mut self, config: &Config) {
        let choosing: HashSet<&str> = config
            .destinations
            .iter()
            .filter(|destination| destination.choose_folder)
            .map(|destination| destination.id.as_str())
            .collect();
        for (index, entry) in config.entries.iter().enumerate() {
            let mut first = None;
            for (step, action) in entry.route.iter().enumerate() {
                let Action::Copy(id) = action else {
                    continue;
                };
                // The same destination twice is another error.
                if !choosing.contains(id.as_str()) || first == Some(id) {
                    continue;
                }
                if let Some(first) = first {
                    let path = format!("entry[{index}].route[{step}].copy");
                    let args = [("id", id.as_str()), ("other", first.as_str())];
                    self.report_key(Code::RouteChooseFolderRepeated, &path, &args);
                } else {
                    first = Some(id);
                }
            }
        }
    }

    fn unique_ids<'c>(&mut self, kind: &str, ids: impl Iterator<Item = &'c String>) {
        let mut seen = HashSet::new();
        for (index, id) in ids.enumerate() {
            if !id.is_empty() && !seen.insert(id) {
                let path = format!("{kind}[{index}].id");
                self.report_key(Code::IdDuplicate, &path, &[("kind", kind), ("id", id)]);
            }
        }
    }

    fn queue_exists(&mut self, path: &str, id: &str, queues: &HashSet<&str>) {
        if !id.is_empty() && !queues.contains(id) {
            self.report_key(Code::RefQueue, path, &[("id", id)]);
        }
    }

    fn folders(&mut self, config: &Config) {
        let inputs: Vec<(&str, &str)> = config
            .inputs
            .iter()
            .map(|input| (input.id.as_str(), input.path.as_str()))
            .collect();
        let destinations: Vec<(&str, &str)> = config
            .destinations
            .iter()
            .map(|destination| (destination.id.as_str(), destination.path.as_str()))
            .collect();
        self.unique_folders("destination", &destinations);
        self.unique_folders("input", &inputs);
        self.separate_inputs(&inputs);
        self.separate_chosen(&config.destinations);

        for (index, destination) in config.destinations.iter().enumerate() {
            let path = format!("destination[{index}].path");
            self.no_loop(&path, &destination.path, &inputs);
            let Some(staging) = &destination.staging else {
                continue;
            };
            let path = format!("destination[{index}].staging");
            self.no_loop(&path, staging, &inputs);
            if !destination.path.is_empty() && is_inside(staging, &destination.path) {
                if destination.watches_subfolders {
                    let args = [("path", staging.as_str())];
                    self.report_key(Code::StagingInsideWatchedDestination, &path, &args);
                } else {
                    self.report_key(Code::StagingInsideDestination, &path, &[]);
                }
            }
        }
    }

    fn unique_folders(&mut self, kind: &str, objects: &[(&str, &str)]) {
        let mut first: HashMap<&str, &str> = HashMap::new();
        for (index, (id, path)) in objects.iter().enumerate() {
            if path.is_empty() {
                continue;
            }
            if let Some(other) = first.get(path) {
                let args = [("path", *path), ("kind", kind), ("other", *other)];
                self.report_key(Code::PathDuplicate, &format!("{kind}[{index}].path"), &args);
            } else {
                first.insert(path, id);
            }
        }
    }

    /// Reports the inner input of each pair, or the later one when both are equal.
    fn separate_inputs(&mut self, inputs: &[(&str, &str)]) {
        for (index, (_, path)) in inputs.iter().enumerate() {
            if self.errors > MOST_ERRORS {
                return;
            }
            for (other_index, (other, outer)) in inputs.iter().enumerate() {
                let overlaps = !path.is_empty()
                    && !outer.is_empty()
                    && index != other_index
                    && is_inside(path, outer)
                    && (path != outer || index > other_index);
                if overlaps {
                    let args = [("path", *path), ("other", *other)];
                    self.report_key(
                        Code::PathInputOverlap,
                        &format!("input[{index}].path"),
                        &args,
                    );
                }
            }
        }
    }

    /// Where a person chooses a folder, no other destination may put or prepare its files: one
    /// file would be the copy of two places. Its own staging folder may be there, next to what
    /// it prepares, and is never offered. Reports the inner folder of two.
    fn separate_chosen(&mut self, destinations: &[Destination]) {
        let choosing: Vec<_> = destinations
            .iter()
            .enumerate()
            .filter(|(_, one)| one.choose_folder && !one.path.is_empty())
            .collect();
        if choosing.is_empty() {
            return;
        }
        for (index, one) in destinations.iter().enumerate() {
            for &(other_index, other) in choosing.iter().filter(|(other, _)| *other != index) {
                if self.errors > MOST_ERRORS {
                    return;
                }
                // Two equal paths are another error.
                if !one.path.is_empty() && one.path != other.path {
                    if is_inside(&one.path, &other.path) {
                        let path = format!("destination[{index}].path");
                        self.chosen_overlap(&path, &one.path, &other.id);
                    } else if !one.choose_folder && is_inside(&other.path, &one.path) {
                        let path = format!("destination[{other_index}].path");
                        self.chosen_overlap(&path, &other.path, &one.id);
                    }
                }
                let staging = one.staging.as_ref().filter(|path| !path.is_empty());
                let Some(staging) = staging else {
                    continue;
                };
                if is_inside(staging, &other.path) || is_inside(&other.path, staging) {
                    let path = format!("destination[{index}].staging");
                    self.chosen_overlap(&path, staging, &other.id);
                }
            }
        }
    }

    fn chosen_overlap(&mut self, key_path: &str, path: &str, other: &str) {
        let args = [("path", path), ("other", other)];
        self.report_key(Code::PathChooseFolderOverlap, key_path, &args);
    }

    /// No copy may land where an input finds it, nor hold an input.
    fn no_loop(&mut self, key_path: &str, path: &str, inputs: &[(&str, &str)]) {
        if self.errors > MOST_ERRORS {
            return;
        }
        for (input, folder) in inputs {
            if !path.is_empty()
                && !folder.is_empty()
                && (is_inside(path, folder) || is_inside(folder, path))
            {
                let args = [("path", path), ("input", *input)];
                self.report_key(Code::PathLoop, key_path, &args);
            }
        }
    }
}

fn parse_integer(integer: &de::DeInteger) -> Option<i64> {
    i64::from_str_radix(integer.as_str(), integer.radix()).ok()
}

fn is_special_component(component: &str) -> bool {
    matches!(component, "" | "." | "..")
}

fn is_id(id: &str) -> bool {
    id.len() <= LONGEST_ID
        && id.split('-').all(|word| {
            !word.is_empty()
                && word
                    .bytes()
                    .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit())
        })
}

fn is_time_of_day(text: &str) -> bool {
    let two_digits = |part: &str, limit: u8| {
        part.len() == 2
            && part.bytes().all(|byte| byte.is_ascii_digit())
            && part.parse::<u8>().is_ok_and(|number| number < limit)
    };
    text.split_once(':')
        .is_some_and(|(hours, minutes)| two_digits(hours, 24) && two_digits(minutes, 60))
}

fn breaks_line(c: char) -> bool {
    c.is_control() || matches!(c, '\u{2028}' | '\u{2029}')
}
