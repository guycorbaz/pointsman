//! The configuration: its types, its one validator and its one written form.

mod canonical;
mod draft;
mod finding;
mod folders;
mod form;
mod validate;

use std::collections::BTreeMap;
use std::path::PathBuf;

use toml::de::DeTable;

pub use canonical::to_canonical_toml;
pub use draft::{Draft, Kind, locate};
pub use finding::{Code, Finding, Severity, quote};
pub use folders::{check_folders, mount_id};
pub use form::Fields;

/// The schema this version reads and writes.
pub const SCHEMA: i64 = 1;

/// Largest file an import accepts, in bytes.
pub const IMPORT_LIMIT: usize = 1024 * 1024;

/// The default is the empty configuration, which a file holding only `schema` gives.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Config {
    pub store: StoreSettings,
    pub snapshot: SnapshotSettings,
    pub destinations: Vec<Destination>,
    pub queues: Vec<Queue>,
    pub inputs: Vec<Input>,
    pub entries: Vec<Entry>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StoreSettings {
    pub min_free_mb: i64,
}

impl Default for StoreSettings {
    fn default() -> Self {
        Self { min_free_mb: 1024 }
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
}

impl Destination {
    pub const COPY_TIMEOUT: i64 = 300;

    /// The name shown.
    pub fn name(&self) -> &str {
        self.label.as_ref().unwrap_or(&self.id)
    }

    /// In how many minutes a copy must be taken. Only where files are taken at all, and
    /// where a marker tells the folder of a share from the empty one below it.
    pub fn taken_within(&self) -> Option<i64> {
        self.expect_taken_within
            .filter(|_| self.consumer == Consumer::Takes && self.marker.is_some())
    }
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
    pub route: Vec<Action>,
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
