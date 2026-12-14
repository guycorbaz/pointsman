//! What routing does with files at the destinations. Nothing here logs: errors go up
//! without a path. Every function here may block on a share that stopped answering, and
//! runs under a deadline.

use std::fs::{self, File};
use std::io::{self, Write};
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

use rustix::fs::{Access, CWD, RenameFlags, access, renameat_with};
use rustix::io::Errno;
use sha2::{Digest, Sha256};

use crate::config::{Destination, mount_id};
use crate::files::{hex, pump, read_back, sync_folder};
use crate::store::{CopyState, Failure, Refusal, Settled, Step};

/// The file operations of routing. The tests replace some to make them fail.
pub trait DestFs: Send + Sync {
    /// The text of `/proc/self/mountinfo`.
    fn mounts(&self) -> io::Result<String> {
        fs::read_to_string("/proc/self/mountinfo")
    }

    fn is_folder(&self, path: &Path) -> io::Result<bool> {
        Ok(fs::metadata(path)?.is_dir())
    }

    fn exists(&self, path: &Path) -> io::Result<bool> {
        fs::exists(path)
    }

    /// The size of a regular file, `None` for anything else. Follows no link.
    fn size(&self, path: &Path) -> io::Result<Option<u64>> {
        let found = fs::symlink_metadata(path)?;
        Ok(found.is_file().then_some(found.len()))
    }

    /// Whether Pointsman may add a file to this folder. Creates nothing.
    fn may_write(&self, folder: &Path) -> bool {
        access(folder, Access::WRITE_OK | Access::EXEC_OK).is_ok()
    }

    fn create(&self, part: &Path) -> io::Result<File> {
        File::create_new(part)
    }

    fn write(&self, part: &mut File, bytes: &[u8]) -> io::Result<()> {
        part.write_all(bytes)
    }

    fn set_group(&self, part: &File, group: u32) -> io::Result<()> {
        std::os::unix::fs::fchown(part, None, Some(group))
    }

    fn set_mode(&self, part: &File, mode: u32) -> io::Result<()> {
        part.set_permissions(fs::Permissions::from_mode(mode))
    }

    fn sync(&self, part: &File) -> io::Result<()> {
        part.sync_all()
    }

    /// The fingerprint of a file, read from the disk.
    fn read_back(&self, path: &Path) -> io::Result<String> {
        read_back(path)
    }

    /// Gives a file its final name in one step. Never replaces a file.
    fn publish(&self, part: &Path, target: &Path) -> io::Result<()> {
        Ok(renameat_with(
            CWD,
            part,
            CWD,
            target,
            RenameFlags::NOREPLACE,
        )?)
    }

    /// Makes the names in the folder of `path` durable.
    fn sync_folder(&self, path: &Path) -> io::Result<()> {
        sync_folder(path)
    }

    /// Renames a file of Pointsman to a temporary name that nothing else uses.
    fn set_aside(&self, path: &Path, aside: &Path) -> io::Result<()> {
        fs::rename(path, aside)
    }

    /// Deletes a temporary file.
    fn remove(&self, path: &Path) -> io::Result<()> {
        fs::remove_file(path)
    }
}

/// The real file operations.
pub struct System;

impl DestFs for System {}

/// A destination folder, and the file that shows that its share is mounted.
#[derive(Clone, Debug)]
pub struct Place {
    folder: PathBuf,
    marker: Option<PathBuf>,
    /// Where temporary files go, when not in the folder. Only for the folder that the
    /// destination has now: another one may be on another mount.
    staging: Option<PathBuf>,
}

impl Place {
    /// The folder that a document used at this destination, which the configuration may
    /// have moved since.
    pub fn new(folder: &str, destination: &Destination) -> Self {
        let staging = destination.staging.as_ref();
        let staging = staging.filter(|_| folder == destination.path);
        let staging = staging.map(PathBuf::from);
        let folder = PathBuf::from(folder);
        let marker = destination.marker.as_ref().map(|marker| {
            let parent = folder.parent().filter(|_| destination.marker_in_parent);
            parent.unwrap_or(&folder).join(marker)
        });
        Self {
            folder,
            marker,
            staging,
        }
    }

    /// The folder of the temporary files, when it is not the destination itself.
    pub fn own_staging(&self) -> Option<&Path> {
        self.staging.as_deref()
    }

    /// The folder of the temporary files.
    pub fn staging_folder(&self) -> &Path {
        self.staging.as_ref().unwrap_or(&self.folder)
    }

    /// Whether what is missing in this folder is really missing: a share that is not
    /// mounted shows an empty folder, or none.
    fn is_available(&self, files: &dyn DestFs) -> bool {
        files.is_folder(&self.folder).unwrap_or(false)
            && self
                .marker
                .as_ref()
                .is_none_or(|marker| files.exists(marker).unwrap_or(false))
    }
}

/// Why this destination cannot receive a copy now. Creates no file.
pub fn check(files: &dyn DestFs, place: &Place, staging: Option<&Path>) -> Result<(), Refusal> {
    match files.is_folder(&place.folder) {
        Ok(true) => {}
        Ok(false) => return Err(Refusal::NotADirectory),
        Err(error) => {
            return Err(match error.kind() {
                io::ErrorKind::NotADirectory => Refusal::NotADirectory,
                io::ErrorKind::PermissionDenied => Refusal::NotWritable,
                _ => Refusal::Missing,
            });
        }
    }
    if !place.is_available(files) {
        return Err(Refusal::MarkerMissing);
    }
    if !files.may_write(&place.folder) {
        return Err(Refusal::NotWritable);
    }
    let Some(staging) = staging else {
        return Ok(());
    };
    let is_usable = files.is_folder(staging).unwrap_or(false)
        && files.may_write(staging)
        && is_same_mount(files, &place.folder, staging);
    if is_usable {
        Ok(())
    } else {
        Err(Refusal::StagingUnusable)
    }
}

/// Whether a rename from one folder to the other can work. Without a mount table the
/// rename itself tells.
fn is_same_mount(files: &dyn DestFs, one: &Path, other: &Path) -> bool {
    let Ok(mounts) = files.mounts() else {
        return true;
    };
    match (fs::canonicalize(one), fs::canonicalize(other)) {
        (Ok(one), Ok(other)) => mount_id(&mounts, &one) == mount_id(&mounts, &other),
        _ => false,
    }
}

/// How the files of a destination must look.
#[derive(Clone, Copy, Debug, Default)]
pub struct Rights {
    pub mode: Option<u32>,
    pub group: Option<u32>,
}

impl Rights {
    pub fn of(destination: &Destination) -> Self {
        let octal = |digits: &String| u32::from_str_radix(digits, 8).ok();
        Self {
            mode: destination.file_mode.as_ref().and_then(octal),
            group: destination
                .file_group
                .and_then(|group| u32::try_from(group).ok()),
        }
    }
}

/// Writes a document under its temporary name, on disk and read back when this returns.
/// An abandoned call stops between two pieces.
pub fn stage(
    files: &dyn DestFs,
    source: &Path,
    part: &Path,
    rights: Rights,
    fingerprint: &str,
    abandoned: &AtomicBool,
) -> Result<(), Failure> {
    let io_error = |_: io::Error| Failure::IoError;
    let unreadable = |_: io::Error| Failure::SourceUnreadable;
    let mut source = File::open(source).map_err(unreadable)?;
    let mut file = files.create(part).map_err(io_error)?;
    let mut hash = Sha256::new();
    pump(&mut source, |bytes| {
        if abandoned.load(Ordering::SeqCst) {
            return Err(io::ErrorKind::TimedOut.into());
        }
        hash.update(bytes);
        files.write(&mut file, bytes)
    })
    .map_err(unreadable)?
    .map_err(io_error)?;
    if hex(&hash) != fingerprint {
        return Err(Failure::SourceUnreadable);
    }
    // The group first: the system may drop bits of the mode with it.
    if let Some(group) = rights.group {
        files.set_group(&file, group).map_err(io_error)?;
    }
    if let Some(mode) = rights.mode {
        files.set_mode(&file, mode).map_err(io_error)?;
    }
    files.sync(&file).map_err(io_error)?;
    drop(file);
    match files.read_back(part) {
        Ok(found) if found == fingerprint => Ok(()),
        Ok(_) => Err(Failure::VerifyMismatch),
        Err(_) => Err(Failure::IoError),
    }
}

/// What an attempt to give a final name came to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Published {
    /// The file has its name; `durable` once its folder is on disk.
    Yes { durable: bool },
    /// Another file has the name.
    NameTaken,
    /// This folder offers no rename that never replaces a file.
    Unsupported,
    /// The source or the folder is not there: nothing was renamed.
    NotThere,
    /// An error that does not tell whether the file has its name.
    Unclear,
}

pub fn publish(files: &dyn DestFs, part: &Path, target: &Path) -> Published {
    let error = match files.publish(part, target) {
        Ok(()) => {
            let synced = files.sync_folder(target);
            // Some network file systems have no such call, and keep their own promise.
            let durable = synced.map_or_else(
                |error| {
                    let kind = Errno::from_io_error(&error);
                    kind == Some(Errno::INVAL) || kind == Some(Errno::NOTSUP)
                },
                |()| true,
            );
            return Published::Yes { durable };
        }
        Err(error) => error,
    };
    match Errno::from_io_error(&error) {
        Some(Errno::EXIST) => Published::NameTaken,
        Some(Errno::INVAL | Errno::NOSYS | Errno::PERM | Errno::XDEV | Errno::NOTSUP) => {
            Published::Unsupported
        }
        Some(Errno::NOENT) => Published::NotThere,
        _ => Published::Unclear,
    }
}

/// What is under a name at a destination.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Look {
    Same,
    Other,
    Absent,
    /// The destination does not tell.
    Unknown,
}

/// Compares the file under a name with a fingerprint. An absent file tells something
/// only at a place that is available.
pub fn look(files: &dyn DestFs, place: &Place, path: &Path, fingerprint: &str) -> Look {
    let found = match files.read_back(path) {
        Ok(found) if found == fingerprint => Look::Same,
        Ok(_) => Look::Other,
        Err(error) => match (error.kind(), Errno::from_io_error(&error)) {
            (io::ErrorKind::NotFound, _) => Look::Absent,
            // A link, a folder or a special file.
            (io::ErrorKind::InvalidInput, None) | (_, Some(Errno::LOOP | Errno::ISDIR)) => {
                Look::Other
            }
            _ => Look::Unknown,
        },
    };
    // After the look: the share may have gone meanwhile.
    match found {
        Look::Same => Look::Same,
        _ if !place.is_available(files) => Look::Unknown,
        found => found,
    }
}

/// Looks whether a file of this size is under a name, without reading it. Unlike `look`,
/// it tells nothing at all at a place that is not available.
pub fn glance(files: &dyn DestFs, place: &Place, path: &Path, size: u64) -> Look {
    let found = match files.size(path) {
        Ok(found) if found == Some(size) => Look::Same,
        Ok(_) => Look::Other,
        Err(error) if error.kind() == io::ErrorKind::NotFound => Look::Absent,
        Err(_) => Look::Unknown,
    };
    if place.is_available(files) {
        found
    } else {
        Look::Unknown
    }
}

/// Tells what became of a publish that did not answer. Setting the unfinished file
/// aside decides: when it works, the publish did not happen and cannot happen any more.
pub fn settle_publish(
    files: &dyn DestFs,
    place: &Place,
    step: &Step,
    fingerprint: &str,
) -> Settled {
    let staging = step.staging_folder();
    if !place.is_available(files) || !files.is_folder(staging).unwrap_or(false) {
        return Settled::Unknown;
    }
    match files.exists(&step.void()) {
        Ok(true) => return Settled::NotPublished,
        Ok(false) => {}
        Err(_) => return Settled::Unknown,
    }
    match files.set_aside(&step.part(), &step.void()) {
        Ok(()) => return Settled::NotPublished,
        Err(error) if error.kind() == io::ErrorKind::NotFound => {}
        Err(_) => return Settled::Unknown,
    }
    let Some(target) = step.final_path() else {
        return Settled::NotPublished;
    };
    match look(files, place, &target, fingerprint) {
        Look::Same => Settled::Published(CopyState::Present),
        Look::Other => Settled::Published(CopyState::Changed),
        Look::Absent => Settled::Published(CopyState::Gone),
        Look::Unknown => Settled::Unknown,
    }
}

/// Takes a copy of Pointsman away from its name, to `aside`, and tells what became of
/// it. The file is checked again there, and goes back when it changed.
pub fn withdraw(
    files: &dyn DestFs,
    place: &Place,
    target: &Path,
    aside: &Path,
    fingerprint: &str,
) -> Settled {
    let is_refused = files.set_aside(target, aside).is_err();
    match settle_removal(files, place, target, aside, fingerprint) {
        // The folder for temporary files may be missing: nothing moved.
        Settled::Unknown if is_refused && look(files, place, target, fingerprint) == Look::Same => {
            Settled::Kept
        }
        settled => settled,
    }
}

/// Tells what became of a removal that was cut short.
pub fn settle_removal(
    files: &dyn DestFs,
    place: &Place,
    target: &Path,
    aside: &Path,
    fingerprint: &str,
) -> Settled {
    match look(files, place, aside, fingerprint) {
        Look::Same => return Settled::Removed,
        Look::Unknown => return Settled::Unknown,
        Look::Other => {
            return match files.publish(aside, target) {
                Ok(()) => Settled::Published(CopyState::Changed),
                Err(_) => Settled::Unknown,
            };
        }
        Look::Absent => {}
    }
    let staging = aside.parent().unwrap_or(aside);
    if !files.is_folder(staging).unwrap_or(false) {
        return Settled::Unknown;
    }
    match look(files, place, target, fingerprint) {
        Look::Same => Settled::Kept,
        Look::Other => Settled::Published(CopyState::Changed),
        Look::Absent => Settled::Published(CopyState::Gone),
        Look::Unknown => Settled::Unknown,
    }
}

/// What became of the temporary files of a step.
#[derive(Clone, Copy, Debug)]
pub struct Discarded {
    pub removed: u64,
    /// Whether none is left.
    pub all_gone: bool,
}

/// Deletes the temporary files of a step.
pub fn discard(files: &dyn DestFs, place: &Place, step: &Step) -> Discarded {
    let mut discarded = Discarded {
        removed: 0,
        all_gone: true,
    };
    for path in step.leftovers() {
        match files.remove(&path) {
            Ok(()) => discarded.removed += 1,
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            Err(_) => discarded.all_gone = false,
        }
    }
    // Where no share is mounted, nothing is found and nothing is told.
    discarded.all_gone &=
        place.is_available(files) && files.is_folder(step.staging_folder()).unwrap_or(false);
    discarded
}

/// The n-th name to try for a file: ` (2)` goes before the extension.
pub fn candidate(name: &str, number: u32) -> String {
    if number < 2 {
        return name.to_owned();
    }
    match name.rsplit_once('.') {
        Some((stem, extension)) if !stem.is_empty() => format!("{stem} ({number}).{extension}"),
        _ => format!("{name} ({number})"),
    }
}
