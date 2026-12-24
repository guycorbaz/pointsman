//! The configuration: its types, its one validator and its one written form.

mod canonical;
mod draft;
mod finding;
mod folders;
mod form;
mod validate;

use std::collections::BTreeMap;
use std::path::PathBuf;

use globset::{Glob, GlobSet, GlobSetBuilder};
use jiff::Timestamp;
use jiff::civil::{Time, Weekday};
use jiff::tz::TimeZone;
use sha2::{Digest, Sha256};
use toml::de::DeTable;

use crate::files::hex;
use crate::i18n::Language;

pub use canonical::to_canonical_toml;
pub use draft::{DAYS, Draft, KINDS, Kind, locate};
pub use finding::{Code, Finding, Severity, quote};
pub use folders::{check_folders, mount_id};
pub use form::{DOES, Fields, OPENS, ROUTES};

/// The schema this version reads and writes.
pub const SCHEMA: i64 = 1;

/// Largest file an import accepts, in bytes.
pub const IMPORT_LIMIT: usize = 1024 * 1024;

/// The default is the empty configuration, which a file holding only `schema` gives.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Config {
    /// The address under which people open Pointsman, for the links of the emails.
    pub address: Option<String>,
    pub store: StoreSettings,
    pub snapshot: SnapshotSettings,
    pub journal: JournalSettings,
    /// The mail server; without one, Pointsman sends no email.
    pub smtp: Option<SmtpSettings>,
    pub alerts: AlertSettings,
    pub destinations: Vec<Destination>,
    pub queues: Vec<Queue>,
    pub inputs: Vec<Input>,
    pub entries: Vec<Entry>,
}

impl Config {
    /// How long each thing is kept; `None` while the purges are off.
    pub fn retention(&self) -> Option<Retention> {
        self.store.purge.then_some(Retention {
            originals: self.store.retention_days,
            fingerprints: self.store.fingerprint_days,
            journal: self.journal.retention_days,
        })
    }
}

/// The periods of the purges, in days.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Retention {
    pub originals: i64,
    pub fingerprints: i64,
    pub journal: i64,
}

impl Retention {
    /// Whether something is deleted earlier than by `former`, which keeps everything when
    /// there is none.
    pub fn is_shorter(self, former: Option<Self>) -> bool {
        former.is_none_or(|former| {
            self.originals < former.originals
                || self.fingerprints < former.fingerprints
                || self.journal < former.journal
        })
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StoreSettings {
    pub min_free_mb: i64,
    /// Whether Pointsman deletes what is older than the periods.
    pub purge: bool,
    /// How long an original is kept.
    pub retention_days: i64,
    pub fingerprint_days: i64,
}

impl Default for StoreSettings {
    fn default() -> Self {
        Self {
            min_free_mb: 1024,
            purge: false,
            retention_days: 90,
            fingerprint_days: 365,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SnapshotSettings {
    pub enabled: bool,
    /// `HH:MM`, local time.
    pub at: String,
}

impl Default for SnapshotSettings {
    fn default() -> Self {
        Self {
            enabled: true,
            at: "02:30".to_owned(),
        }
    }
}

impl SnapshotSettings {
    /// The last moment, up to `now`, when the clocks showed the time of the night, which is
    /// also the one of the purges. A time that they skip counts as much later as they skip;
    /// of a time that they repeat, the first counts.
    pub fn last_night(&self, now: Timestamp, zone: &TimeZone) -> Option<Timestamp> {
        // The validation refused every text that would fail here.
        let at = Time::strptime("%H:%M", &self.at).ok()?;
        let today = zone.to_datetime(now).date();
        [Some(today), today.yesterday().ok()]
            .into_iter()
            .flatten()
            .filter_map(|day| zone.to_timestamp(day.to_datetime(at)).ok())
            .find(|time| *time <= now)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct JournalSettings {
    pub retention_days: i64,
}

impl Default for JournalSettings {
    fn default() -> Self {
        Self {
            retention_days: 365,
        }
    }
}

/// How the connection to the mail server is encrypted: it always is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Security {
    /// The connection starts in clear and is encrypted before anything else is said.
    Starttls,
    /// The connection is encrypted from its first byte.
    Tls,
}

impl Security {
    const ALL: [(&str, Self); 2] = [("starttls", Self::Starttls), ("tls", Self::Tls)];

    pub fn as_str(self) -> &'static str {
        name(&Self::ALL, self)
    }
}

/// The mail server and the two addresses of every email. The password is not here: no
/// configuration holds it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SmtpSettings {
    pub host: String,
    pub port: i64,
    pub security: Security,
    pub user: Option<String>,
    pub sender: String,
    pub recipient: String,
}

impl SmtpSettings {
    pub const PORT: i64 = 587;
}

/// The kinds of incident, as the store names them, in the order in which they are written.
pub const INCIDENT_KINDS: [&str; 7] = [
    "route_not_completed",
    "undo_incomplete",
    "snapshot_failed",
    "copy_not_taken",
    "correction_needed",
    "routing_overdue",
    "purge_failed",
];

/// How many of them send an email unless the administrator chooses otherwise: the first ones.
const DEFAULT_KINDS: usize = 4;

/// The languages of the emails, by their codes.
const LANGUAGES: [(&str, Language); 2] = [("en", Language::English), ("fr", Language::French)];

/// The days of the week, by their codes, in the order in which they are written.
pub const WEEKDAYS: [(&str, Weekday); 7] = [
    ("mon", Weekday::Monday),
    ("tue", Weekday::Tuesday),
    ("wed", Weekday::Wednesday),
    ("thu", Weekday::Thursday),
    ("fri", Weekday::Friday),
    ("sat", Weekday::Saturday),
    ("sun", Weekday::Sunday),
];

/// The code of a day of the week.
pub fn weekday_code(day: Weekday) -> &'static str {
    name(&WEEKDAYS, day)
}

/// What Pointsman sends an email about, and in which language.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AlertSettings {
    /// The kinds of incident that send an email, in the order of [`INCIDENT_KINDS`], each once.
    pub kinds: Vec<&'static str>,
    pub language: Language,
    /// Whether an email tells that new documents wait.
    pub arrival: bool,
    /// The least time between two such emails, in minutes.
    pub arrival_pause: i64,
    /// The days on which the digest leaves, in the order of [`WEEKDAYS`], each once; none
    /// means no digest.
    pub digest_days: Vec<Weekday>,
    /// `HH:MM`, local time.
    pub digest_at: String,
}

impl Default for AlertSettings {
    fn default() -> Self {
        Self {
            kinds: INCIDENT_KINDS[..DEFAULT_KINDS].to_vec(),
            language: Language::English,
            arrival: true,
            arrival_pause: Self::ARRIVAL_PAUSE,
            digest_days: vec![Weekday::Monday, Weekday::Thursday],
            digest_at: Self::DIGEST_AT.to_owned(),
        }
    }
}

impl AlertSettings {
    pub const ARRIVAL_PAUSE: i64 = 60;

    pub const DIGEST_AT: &str = "07:00";

    /// Whether an incident of this kind sends an email.
    pub fn sends(&self, kind: &str) -> bool {
        self.kinds.contains(&kind)
    }

    /// The last moment, up to `now`, when the clocks of a chosen day showed the time of the
    /// digest; `None` when no day is chosen. A time that the clocks skip or repeat counts
    /// as it does for the night of the snapshot.
    pub fn last_digest(&self, now: Timestamp, zone: &TimeZone) -> Option<Timestamp> {
        // The validation refused every text that would fail here.
        let at = Time::strptime("%H:%M", &self.digest_at).ok()?;
        let today = zone.to_datetime(now).date();
        // Today, then back to the same day of the week before.
        std::iter::successors(Some(today), |day| day.yesterday().ok())
            .take(8)
            .filter(|day| self.digest_days.contains(&day.weekday()))
            .filter_map(|day| zone.to_timestamp(day.to_datetime(at)).ok())
            .find(|time| *time <= now)
    }
}

/// What the application behind a destination does with the files it finds there.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Consumer {
    Takes,
    Keeps,
    Unknown,
}

impl Consumer {
    const ALL: [(&str, Self); 3] = [
        ("takes", Self::Takes),
        ("keeps", Self::Keeps),
        ("unknown", Self::Unknown),
    ];

    pub fn as_str(self) -> &'static str {
        name(&Self::ALL, self)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OnNameTaken {
    Suffix,
    Refuse,
}

impl OnNameTaken {
    const ALL: [(&str, Self); 2] = [("suffix", Self::Suffix), ("refuse", Self::Refuse)];

    pub fn as_str(self) -> &'static str {
        name(&Self::ALL, self)
    }
}

fn name<T: PartialEq>(names: &[(&'static str, T)], value: T) -> &'static str {
    names
        .iter()
        .find(|(_, known)| *known == value)
        .map_or("", |(name, _)| name)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Destination {
    pub id: String,
    pub label: Option<String>,
    pub path: String,
    pub consumer: Consumer,
    pub allow_delete: bool,
    pub on_name_taken: OnNameTaken,
    pub marker: Option<String>,
    pub marker_in_parent: bool,
    pub staging: Option<String>,
    pub watches_subfolders: bool,
    /// Octal digits, as written.
    pub file_mode: Option<String>,
    pub file_group: Option<i64>,
    /// Seconds.
    pub copy_timeout: i64,
    /// Minutes.
    pub expect_taken_within: Option<i64>,
    /// A person chooses one of the folders that this one holds, for each document.
    pub choose_folder: bool,
    /// The folder inside the chosen one that receives the copy.
    pub subfolder: Option<String>,
    /// Patterns of the names of folders that cannot be chosen.
    pub exclude: Vec<String>,
}

impl Destination {
    pub const COPY_TIMEOUT: i64 = 300;

    /// The name shown.
    pub fn name(&self) -> &str {
        self.label.as_ref().unwrap_or(&self.id)
    }

    /// Where a chosen folder and its subfolder are, in short: another text means another
    /// place. It goes to the pages and back, and holds no path.
    pub fn place(&self) -> String {
        let subfolder = self.subfolder.as_deref().unwrap_or_default();
        let mut hash = Sha256::new();
        for part in [&self.id, &self.path, subfolder] {
            hash.update(part);
            hash.update([0]);
        }
        hex(&hash)
    }

    /// In how many minutes a copy must be taken. Only where files are taken at all, and
    /// where a marker tells the folder of a share from the empty one below it.
    pub fn taken_within(&self) -> Option<i64> {
        self.expect_taken_within
            .filter(|_| self.consumer == Consumer::Takes && self.marker.is_some())
    }
}

/// Longest name of a folder, in bytes: no file system takes more.
const LONGEST_NAME: usize = 255;

/// Whether a text is the name of one folder, and never a way out of the folder that should
/// hold it. A name that starts with a dot is hidden, and not one of them.
pub fn is_folder_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= LONGEST_NAME
        && !name.starts_with('.')
        && !name.contains(['/', '\0'])
}

/// The names that patterns stand for. The validator refused every pattern that fails here.
pub fn names_matching(patterns: &[String]) -> GlobSet {
    let mut set = GlobSetBuilder::new();
    let globs = patterns
        .iter()
        .filter_map(|pattern| Glob::new(pattern).ok());
    for glob in globs {
        set.add(glob);
    }
    set.build().unwrap_or_default()
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Queue {
    pub id: String,
    pub label: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Input {
    pub id: String,
    pub label: Option<String>,
    pub path: String,
    pub queue: String,
    /// Seconds.
    pub scan_interval: i64,
    /// Seconds.
    pub quiet_period: i64,
    pub check_complete: bool,
    pub reappear_days: i64,
    pub ignore: Vec<String>,
}

impl Input {
    pub const SCAN_INTERVAL: i64 = 10;
    pub const QUIET_PERIOD: i64 = 60;
    pub const REAPPEAR_DAYS: i64 = 7;

    /// The name shown.
    pub fn name(&self) -> &str {
        self.label.as_ref().unwrap_or(&self.id)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    pub id: String,
    pub queue: String,
    pub label: String,
    pub description: String,
    /// What happens to the document; empty when the entry opens a queue.
    pub route: Vec<Action>,
    /// The id of the queue where the document goes instead of following a route.
    pub opens: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Action {
    /// Copies the document to the destination of this id.
    Copy(String),
    /// Releases the original: the document is routed.
    Release,
}

/// Line of each configuration path found in a text.
pub type Lines = BTreeMap<String, usize>;

/// A configuration without error.
#[derive(Clone, Debug)]
pub struct Checked {
    pub config: Config,
    pub warnings: Vec<Finding>,
    pub lines: Lines,
}

/// Reads the bytes of a submitted file as text.
pub fn decode(bytes: &[u8]) -> Result<&str, Finding> {
    std::str::from_utf8(bytes).map_err(|error| {
        let before = &bytes[..error.valid_up_to()];
        let line = before.iter().filter(|byte| **byte == b'\n').count() + 1;
        Finding::new(Code::TomlNotUtf8, "", Some(line), &[])
    })
}

/// Reads a configuration text; on failure, returns every error with its line.
///
/// `data_folders` names the data folder, where no configured path may lie. This
/// function never reads the file system: see [`check_folders`].
pub fn parse_toml(text: &str, data_folders: &[PathBuf]) -> Result<Checked, Vec<Finding>> {
    let (tree, errors) = DeTable::parse_recoverable(text);
    if !errors.is_empty() {
        return Err(validate::syntax_findings(text, &errors));
    }
    validate::validate(tree.get_ref(), text, data_folders)
}

/// Whether `path` is `folder` or lies inside it. Both are absolute and normal.
fn is_inside(path: &str, folder: &str) -> bool {
    path.strip_prefix(folder)
        .is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
}

#[cfg(test)]
mod tests;
