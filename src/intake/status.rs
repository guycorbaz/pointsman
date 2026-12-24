//! What intake shows of itself: counts and reasons, never the name of a file.

use std::collections::BTreeMap;
use std::io;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use super::files::Files;
use crate::config::{Config, StoreSettings};

pub const MIB: u64 = 1024 * 1024;

/// Why a file that is present was not taken.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Reason {
    /// It may still change.
    Waiting,
    LowSpace,
    PossiblyIncomplete,
    Empty,
    Subfolder,
    Ignored,
    UnreadableName,
    /// No access, or not a regular file.
    Unreadable,
}

impl Reason {
    /// As the journal writes it.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Waiting => "waiting",
            Self::LowSpace => "low_space",
            Self::PossiblyIncomplete => "possibly_incomplete",
            Self::Empty => "zero_byte",
            Self::Subfolder => "subfolder",
            Self::Ignored => "ignored",
            Self::UnreadableName => "unreadable_name",
            Self::Unreadable => "unreadable",
        }
    }
}

/// Why an input cannot be listed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unavailable {
    NotFound,
    PermissionDenied,
    NotADirectory,
    Other,
}

impl Unavailable {
    /// As the journal writes it.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::NotFound => "not_found",
            Self::PermissionDenied => "permission_denied",
            Self::NotADirectory => "not_a_directory",
            Self::Other => "other",
        }
    }
}

impl From<io::ErrorKind> for Unavailable {
    fn from(kind: io::ErrorKind) -> Self {
        match kind {
            io::ErrorKind::NotFound => Self::NotFound,
            io::ErrorKind::PermissionDenied => Self::PermissionDenied,
            io::ErrorKind::NotADirectory => Self::NotADirectory,
            _ => Self::Other,
        }
    }
}

/// Why the source of a document is still there.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SourceKept {
    PermissionDenied,
    ReadOnly,
    /// The stored copy could not be read back any more.
    Unverified,
    Other,
}

impl SourceKept {
    /// As the journal writes it.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::PermissionDenied => "permission_denied",
            Self::ReadOnly => "read_only_filesystem",
            Self::Unverified => "copy_unverified",
            Self::Other => "other",
        }
    }
}

impl From<io::ErrorKind> for SourceKept {
    fn from(kind: io::ErrorKind) -> Self {
        match kind {
            io::ErrorKind::PermissionDenied => Self::PermissionDenied,
            io::ErrorKind::ReadOnlyFilesystem => Self::ReadOnly,
            _ => Self::Other,
        }
    }
}

/// What the last scan of an input found.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct InputStatus {
    pub unavailable: Option<Unavailable>,
    /// Why sources of taken documents are still there.
    pub source_kept: Option<SourceKept>,
    /// Pointsman itself failed, not the input; the log tells more.
    pub failed: bool,
    /// Files present but not taken.
    pub not_taken: BTreeMap<Reason, u64>,
}

impl InputStatus {
    pub fn count(&mut self, reason: Reason, files: u64) {
        if files > 0 {
            *self.not_taken.entry(reason).or_default() += files;
        }
    }

    /// Whether a person should look: a file that only waits, or that the administrator
    /// chose to ignore, needs nobody.
    pub fn needs_attention(&self) -> bool {
        self.unavailable.is_some()
            || self.source_kept.is_some()
            || self.failed
            || self
                .not_taken
                .keys()
                .any(|reason| !matches!(reason, Reason::Waiting | Reason::Ignored))
    }
}

/// The space left for the documents.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Space {
    Enough,
    /// Less than twice the floor, in bytes.
    Low {
        free: u64,
        floor: u64,
    },
    /// Intake takes nothing.
    Paused {
        free: u64,
    },
}

#[derive(Default)]
pub(super) struct State {
    pub inputs: BTreeMap<String, InputStatus>,
    /// Intake found too little space at its last look.
    pub low_space: bool,
}

/// The view of intake that the web pages share with it.
#[derive(Clone)]
pub struct Monitor {
    pub(super) state: Arc<Mutex<State>>,
    pub(super) files: Arc<dyn Files>,
    pub(super) data_folder: PathBuf,
}

impl Monitor {
    pub fn new(data_folder: PathBuf, files: impl Files + 'static) -> Self {
        Self {
            state: Arc::default(),
            files: Arc::new(files),
            data_folder,
        }
    }

    /// What the last scan of each input found, by input id.
    pub fn status(&self) -> BTreeMap<String, InputStatus> {
        self.lock().inputs.clone()
    }

    /// Reads the free space, so it may block.
    pub fn space(&self, config: &Config) -> Space {
        let floor = floor(&config.store);
        let Ok(free) = self.free_space() else {
            return Space::Enough;
        };
        // The files that wait may need more than the floor.
        if free < floor || self.lock().low_space {
            Space::Paused { free }
        } else if free < floor.saturating_mul(2) {
            Space::Low { free, floor }
        } else {
            Space::Enough
        }
    }

    /// Bytes that Pointsman may still write in the data folder.
    pub fn free_space(&self) -> io::Result<u64> {
        self.files.free_space(&self.data_folder)
    }

    #[cfg(test)]
    pub fn set_status(&self, input_id: &str, status: InputStatus) {
        self.lock().inputs.insert(input_id.to_owned(), status);
    }

    pub(super) fn lock(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// The free space to keep, in bytes.
pub fn floor(settings: &StoreSettings) -> u64 {
    settings.min_free_mb.unsigned_abs().saturating_mul(MIB)
}
