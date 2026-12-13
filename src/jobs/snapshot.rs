//! The folders of the snapshots. A new one is built under a name of its own and takes
//! its place by renames, so that at any moment a complete one is there under `snapshot`
//! or `snapshot.previous`. The document files in it are hard links: they never change,
//! so a link is a copy that takes no space.

use std::fs::{self, File};
use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

use jiff::Timestamp;
use rusqlite::ErrorCode;

use crate::intake::Monitor;
use crate::store::{DATABASE_FILE, DOCUMENTS_FOLDER, Error, SnapshotFailure, Store, check_copy};

/// The steps of a snapshot, in their order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    CreateFolder,
    CopyDatabase,
    /// Before each document.
    LinkDocument,
    Check,
    Sync,
    RemovePrevious,
    MoveFormer,
    MoveNew,
    SyncNames,
}

/// Why a snapshot was not written. Holds no path: it ends up in the log.
#[derive(Debug, thiserror::Error)]
pub enum Problem {
    #[error("the process stops")]
    Stopped,
    #[error("the free space is below the limit")]
    LowSpace,
    #[error("the file of document {0} is missing or has another size")]
    DocumentMissing(String),
    #[error("a file operation failed: {}", .0.kind())]
    Io(#[from] io::Error),
    #[error(transparent)]
    Store(#[from] Error),
}

impl Problem {
    pub fn failure(&self) -> SnapshotFailure {
        match self {
            Self::LowSpace => SnapshotFailure::LowSpace,
            Self::DocumentMissing(_) => SnapshotFailure::DocumentMissing,
            Self::Io(error) => match error.kind() {
                io::ErrorKind::StorageFull | io::ErrorKind::QuotaExceeded => {
                    SnapshotFailure::LowSpace
                }
                _ => SnapshotFailure::IoError,
            },
            Self::Store(Error::Folder(_)) => SnapshotFailure::IoError,
            Self::Store(Error::Database(error)) => match error.sqlite_error_code() {
                Some(ErrorCode::DiskFull) => SnapshotFailure::LowSpace,
                Some(
                    ErrorCode::SystemIoFailure
                    | ErrorCode::CannotOpen
                    | ErrorCode::ReadOnly
                    | ErrorCode::PermissionDenied,
                ) => SnapshotFailure::IoError,
                _ => SnapshotFailure::Other,
            },
            Self::Store(_) | Self::Stopped => SnapshotFailure::Other,
        }
    }
}

/// Where the snapshots are in the data folder.
pub struct Folders {
    data: PathBuf,
    current: PathBuf,
    previous: PathBuf,
    /// Being built.
    new: PathBuf,
}

impl Folders {
    pub fn new(data: &Path) -> Self {
        Self {
            data: data.to_owned(),
            current: data.join("snapshot"),
            previous: data.join("snapshot.previous"),
            new: data.join("snapshot.new"),
        }
    }

    pub fn has_snapshot(&self) -> io::Result<bool> {
        is_complete(&self.current)
    }

    /// Removes an unfinished snapshot, and puts the previous one back when a stop left
    /// none in its place. Afterwards `snapshot` is a complete snapshot or absent.
    pub fn tidy(&self) -> io::Result<()> {
        discard(&self.new)?;
        if !self.has_snapshot()? {
            discard(&self.current)?;
            if is_complete(&self.previous)? {
                fs::rename(&self.previous, &self.current)?;
                sync(&self.data)?;
            }
        }
        Ok(())
    }

    /// Puts the new snapshot in place, and keeps the former one as the previous one.
    fn rotate(&self, before: &dyn Fn(Step) -> io::Result<()>) -> io::Result<()> {
        before(Step::RemovePrevious)?;
        discard(&self.previous)?;
        before(Step::MoveFormer)?;
        if self.has_snapshot()? {
            fs::rename(&self.current, &self.previous)?;
        }
        before(Step::MoveNew)?;
        fs::rename(&self.new, &self.current)?;
        before(Step::SyncNames)?;
        sync(&self.data)
    }
}

/// Writes a snapshot of this moment, and returns how many documents it holds. On an
/// error, the last good one is in its place.
pub fn write(
    store: &Store,
    monitor: &Monitor,
    floor: u64,
    at: Timestamp,
    before: &dyn Fn(Step) -> io::Result<()>,
    stopping: &AtomicBool,
) -> Result<u64, Problem> {
    let folders = Folders::new(store.data_folder());
    folders.tidy()?;
    if monitor.free_space()? < floor {
        return Err(Problem::LowSpace);
    }
    let result = build(store, &folders.new, at, before, stopping).and_then(|documents| {
        folders.rotate(before)?;
        Ok(documents)
    });
    if result.is_err()
        && let Err(error) = folders.tidy()
    {
        tracing::error!(kind = %error.kind(), "an unfinished snapshot cannot be removed");
    }
    result
}

/// Builds a whole snapshot in `folder`, checked and on disk when this returns.
fn build(
    store: &Store,
    folder: &Path,
    at: Timestamp,
    before: &dyn Fn(Step) -> io::Result<()>,
    stopping: &AtomicBool,
) -> Result<u64, Problem> {
    before(Step::CreateFolder)?;
    let (database, documents) = (folder.join(DATABASE_FILE), folder.join(DOCUMENTS_FOLDER));
    fs::create_dir(folder)?;
    fs::create_dir(&documents)?;

    // First: the file of a document is in place before its row, and never goes away.
    before(Step::CopyDatabase)?;
    let files = store.copy_database(&database, at)?;
    for file in &files {
        if stopping.load(Ordering::Relaxed) {
            return Err(Problem::Stopped);
        }
        before(Step::LinkDocument)?;
        let source = store.documents_folder().join(&file.name);
        let is_whole = match fs::symlink_metadata(&source) {
            Ok(found) => found.is_file() && found.len() == file.size,
            Err(error) if error.kind() == io::ErrorKind::NotFound => false,
            Err(error) => return Err(error.into()),
        };
        if !is_whole {
            return Err(Problem::DocumentMissing(file.name.clone()));
        }
        fs::hard_link(source, documents.join(&file.name))?;
    }

    before(Step::Check)?;
    check_copy(&database)?;
    before(Step::Sync)?;
    for path in [&database, &documents, folder] {
        sync(path)?;
    }
    if stopping.load(Ordering::Relaxed) {
        return Err(Problem::Stopped);
    }
    Ok(files.len() as u64)
}

/// A folder without database is no snapshot, whatever else it holds.
fn is_complete(folder: &Path) -> io::Result<bool> {
    folder.join(DATABASE_FILE).try_exists()
}

/// Deletes a snapshot folder: the database first, so that a stop on the way leaves
/// nothing that looks complete. The files of the documents have their other name.
fn discard(folder: &Path) -> io::Result<()> {
    match fs::remove_file(folder.join(DATABASE_FILE)) {
        Ok(()) => sync(folder)?,
        Err(error) if error.kind() == io::ErrorKind::NotFound => {}
        Err(error) => return Err(error),
    }
    match fs::remove_dir_all(folder) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        result => result,
    }
}

fn sync(path: &Path) -> io::Result<()> {
    File::open(path)?.sync_all()
}
