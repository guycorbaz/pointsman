//! What routing does with files at the destinations. Nothing here logs: errors go up
//! without a path. Every function here may block on a share that stopped answering, and
//! runs under a deadline.

use std::fs::{self, File};
use std::io::{self, Write};
use std::ops::Deref;
use std::os::unix::fs::{MetadataExt, PermissionsExt};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

use rustix::fs::{Access, CWD, RenameFlags, access, renameat_with};
use rustix::io::Errno;
use sha2::{Digest, Sha256};

use crate::config::{Destination, is_folder_name, mount_id, names_matching};
use crate::files::{hex, open_folder, pump, read_back, sync_folder, within};
use crate::store::{Chosen, CopyState, Delivered, Failure, Refusal, Settled, Step};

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

    /// The names of the folders directly inside a folder. A link is none of them, nor is a
    /// folder whose name is not UTF-8.
    fn folders(&self, path: &Path) -> io::Result<Vec<String>> {
        let mut names = Vec::new();
        for entry in fs::read_dir(path)? {
            let entry = entry?;
            // One that went away meanwhile is not there.
            if entry.file_type().is_ok_and(|kind| kind.is_dir())
                && let Ok(name) = entry.file_name().into_string()
            {
                names.push(name);
            }
        }
        Ok(names)
    }

    /// Opens a folder. Unless `follows`, a link is refused.
    fn open_folder(&self, path: &Path, follows: bool) -> io::Result<File> {
        open_folder(path, follows)
    }

    /// Creates one folder, in a folder that exists.
    fn make_folder(&self, path: &Path) -> io::Result<()> {
        fs::create_dir(path)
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

    /// Whether Pointsman is a member of a group, or may do as if.
    fn may_give(&self, group: u32) -> bool {
        use rustix::process::{getegid, geteuid, getgroups};
        geteuid().is_root()
            || getegid().as_raw() == group
            || getgroups().is_ok_and(|groups| groups.iter().any(|one| one.as_raw() == group))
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

/// A folder that receives copies, and the file that shows that its share is mounted.
#[derive(Clone, Debug)]
pub struct Place {
    folder: PathBuf,
    /// The folder of the destination: `folder` itself, or the one that holds the chosen
    /// folder.
    base: PathBuf,
    /// The way from `base` to `folder`: the chosen folder, then its subfolder.
    names: Vec<String>,
    marker: Option<PathBuf>,
    /// Where temporary files go, when not in the folder. Only for the folder that the
    /// destination has now: another one may be on another mount.
    staging: Option<PathBuf>,
}

/// The address of a file. In a chosen folder it leads through the open folder, which no
/// link and no other folder can replace meanwhile.
struct Located {
    path: PathBuf,
    _folder: Option<File>,
}

impl Deref for Located {
    type Target = Path;

    fn deref(&self) -> &Path {
        &self.path
    }
}

impl Place {
    /// The folder that a document used at this destination, which the configuration may
    /// have moved since.
    fn new(folder: &str, chosen: Option<&Chosen>, destination: &Destination) -> Self {
        let folder = PathBuf::from(folder);
        let base = chosen.map_or_else(|| folder.clone(), |chosen| PathBuf::from(&chosen.base));
        let staging = destination.staging.as_ref();
        let staging = staging.filter(|_| base == Path::new(&destination.path));
        let staging = staging.map(PathBuf::from);
        let marker = destination.marker.as_ref().map(|marker| {
            let parent = base.parent().filter(|_| destination.marker_in_parent);
            parent.unwrap_or(&base).join(marker)
        });
        let way = folder.strip_prefix(&base).unwrap_or(Path::new(""));
        let names = way.iter().map(|name| name.to_string_lossy().into_owned());
        Self {
            names: names.collect(),
            folder,
            base,
            marker,
            staging,
        }
    }

    pub fn of_step(step: &Step, destination: &Destination) -> Self {
        Self::new(&step.folder, step.chosen.as_ref(), destination)
    }

    pub fn of_copy(copy: &Delivered, destination: &Destination) -> Self {
        Self::new(&copy.folder, copy.chosen.as_ref(), destination)
    }

    /// The folder of the destination itself.
    pub fn of_destination(destination: &Destination) -> Self {
        Self::new(&destination.path, None, destination)
    }

    /// The folder of the temporary files, when it is not the destination itself.
    pub fn own_staging(&self) -> Option<&Path> {
        self.staging.as_deref()
    }

    /// The folder of the temporary files.
    pub fn staging_folder(&self) -> &Path {
        self.staging.as_ref().unwrap_or(&self.folder)
    }

    /// Whether the destination is still the folder that it was.
    pub fn is_of(&self, destination: &Destination) -> bool {
        self.base == Path::new(&destination.path)
    }

    /// Whether what is missing in this folder is really missing: a share that is not
    /// mounted shows an empty folder, or none. Without a marker, only the chosen folder
    /// tells that the destination is there.
    fn is_available(&self, files: &dyn DestFs) -> bool {
        files.is_folder(&self.base).unwrap_or(false)
            && match (&self.marker, self.names.first()) {
                (Some(marker), _) => files.exists(marker).unwrap_or(false),
                (None, Some(name)) => files.open_folder(&self.base.join(name), false).is_ok(),
                (None, None) => true,
            }
    }

    /// Opens the folder of a copy at a destination where folders are chosen, one name after
    /// the other, so that no link leads elsewhere.
    fn open(&self, files: &dyn DestFs) -> io::Result<Option<File>> {
        if self.names.is_empty() {
            return Ok(None);
        }
        let mut folder = files.open_folder(&self.base, true)?;
        for name in &self.names {
            if !is_folder_name(name) {
                return Err(io::ErrorKind::NotFound.into());
            }
            folder = files.open_folder(&within(&folder, name), false)?;
        }
        Ok(Some(folder))
    }

    /// The address of a file in this folder, or in another one, which stays as it is.
    fn locate(&self, files: &dyn DestFs, path: &Path) -> io::Result<Located> {
        let folder = match path.file_name() {
            Some(name) if path.parent() == Some(&self.folder) => self
                .open(files)?
                .map(|folder| (within(&folder, name), folder)),
            _ => None,
        };
        Ok(match folder {
            Some((path, folder)) => Located {
                path,
                _folder: Some(folder),
            },
            None => Located {
                path: path.to_owned(),
                _folder: None,
            },
        })
    }

    /// Whether the chosen folder, or its subfolder, is gone from a destination that is
    /// there. What was in it is gone too.
    fn is_gone(&self, files: &dyn DestFs) -> bool {
        let is_missing = || self.open(files).is_err_and(|error| is_no_folder(&error));
        // Again after the marker: the share may have come back since the first look.
        is_missing() && self.is_available(files) && is_missing()
    }

    /// Whether the folder of the destination is there, with its marker if it has one, and the
    /// chosen folder is not. Without a marker, the share may not be mounted.
    fn has_no_folder(&self, files: &dyn DestFs) -> bool {
        let is_missing = || self.open(files).is_err_and(|error| is_no_folder(&error));
        is_missing() && check_base(files, self).is_ok() && is_missing()
    }

    /// Whether the unfinished files of this step were in the chosen folder itself.
    fn keeps_parts(&self, staging: &Path) -> bool {
        staging == self.folder && !self.names.is_empty()
    }

    /// Whether the folder for temporary files is there.
    fn has_staging(&self, files: &dyn DestFs, staging: &Path) -> bool {
        if self.keeps_parts(staging) {
            return self.open(files).is_ok();
        }
        files.is_folder(staging).unwrap_or(false)
    }
}

/// Whether nothing, a link or a file is where a folder was expected.
fn is_no_folder(error: &io::Error) -> bool {
    matches!(
        Errno::from_io_error(error),
        Some(Errno::NOENT | Errno::NOTDIR | Errno::LOOP)
    ) || error.kind() == io::ErrorKind::NotFound
}

/// Why the destination itself cannot be used now.
fn check_base(files: &dyn DestFs, place: &Place) -> Result<(), Refusal> {
    match files.is_folder(&place.base) {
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
    let is_marked = place.marker.as_ref();
    if is_marked.is_none_or(|marker| files.exists(marker).unwrap_or(false)) {
        Ok(())
    } else {
        Err(Refusal::MarkerMissing)
    }
}

/// Why this folder cannot receive a copy, or give one back, now. Creates no file. A chosen
/// folder that is gone from a destination with its marker is no refusal: what was there is
/// gone, and a look tells so.
pub fn check(files: &dyn DestFs, place: &Place, staging: Option<&Path>) -> Result<(), Refusal> {
    check_base(files, place)?;
    let folder = match place.open(files) {
        Ok(folder) => folder,
        Err(error) if !is_no_folder(&error) => return Err(Refusal::NotWritable),
        Err(_) if place.is_available(files) => return Ok(()),
        Err(_) => return Err(Refusal::FolderMissing),
    };
    let folder = folder.map(|folder| (within(&folder, ""), folder));
    let target = folder.as_ref().map_or(&*place.folder, |(path, _)| path);
    check_target(files, target, staging)
}

/// Whether Pointsman may put a file in this folder, and prepare it in the other one.
fn check_target(files: &dyn DestFs, folder: &Path, staging: Option<&Path>) -> Result<(), Refusal> {
    if !files.may_write(folder) {
        return Err(Refusal::NotWritable);
    }
    let Some(staging) = staging else {
        return Ok(());
    };
    let is_usable = files.is_folder(staging).unwrap_or(false)
        && files.may_write(staging)
        && is_same_mount(files, folder, staging);
    if is_usable {
        Ok(())
    } else {
        Err(Refusal::StagingUnusable)
    }
}

/// The folders of a destination that a person may choose, in no order, as they are now.
pub fn folders(files: &dyn DestFs, destination: &Destination) -> Result<Vec<String>, Refusal> {
    let place = Place::of_destination(destination);
    check_base(files, &place)?;
    let names = files.folders(&place.base).map_err(|error| {
        if error.kind() == io::ErrorKind::NotFound {
            Refusal::Missing
        } else {
            Refusal::NotReadable
        }
    })?;
    // The share may have gone meanwhile, and shown the empty folder below it.
    check_base(files, &place)?;
    let excluded = names_matching(&destination.exclude);
    let own = staging_inside(destination);
    let names = names.into_iter();
    Ok(names
        .filter(|name| is_folder_name(name) && !excluded.is_match(name))
        .filter(|name| own.as_ref() != Some(name))
        .collect())
}

/// The folder of a destination that holds its own staging folder, or is it, also when links
/// lead there.
fn staging_inside(destination: &Destination) -> Option<String> {
    let staging = Path::new(destination.staging.as_ref()?);
    let base = Path::new(&destination.path);
    let name = |staging: &Path, base: &Path| {
        let way = staging.strip_prefix(base).ok()?;
        Some(way.iter().next()?.to_string_lossy().into_owned())
    };
    let real = || {
        name(
            &fs::canonicalize(staging).ok()?,
            &fs::canonicalize(base).ok()?,
        )
    };
    name(staging, base).or_else(real)
}

/// Looks for the folder that a person chose in a new reading of the destination, and tells
/// where the copy goes. Nothing is created: the subfolder may be missing.
pub fn find_chosen(
    files: &dyn DestFs,
    destination: &Destination,
    chosen: &str,
) -> Result<String, Refusal> {
    let mut names = folders(files, destination)?.into_iter();
    // From here on, the name is the one that the disk told.
    let name = names
        .find(|name| name == chosen)
        .ok_or(Refusal::FolderMissing)?;
    let chosen = Chosen {
        name,
        base: destination.path.clone(),
    };
    let holder = format!("{}/{}", chosen.base, chosen.name);
    let place = Place::new(&holder, Some(&chosen), destination);
    let refused = |error: &io::Error, code| {
        if is_no_folder(error) {
            code
        } else {
            Refusal::NotWritable
        }
    };
    let folder = match place.open(files) {
        Ok(Some(folder)) => folder,
        Ok(None) => return Err(Refusal::FolderMissing),
        Err(error) => return Err(refused(&error, Refusal::FolderMissing)),
    };
    let staging = place.own_staging();
    let Some(subfolder) = &destination.subfolder else {
        check_target(files, &within(&folder, ""), staging)?;
        return Ok(holder);
    };
    match files.open_folder(&within(&folder, subfolder), false) {
        Ok(subfolder) => check_target(files, &within(&subfolder, ""), staging)?,
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            check_target(files, &within(&folder, ""), staging)?;
        }
        Err(error) => return Err(refused(&error, Refusal::SubfolderUnusable)),
    }
    Ok(format!("{holder}/{subfolder}"))
}

/// Creates the subfolder of the chosen folder when it is missing, and nothing else: the
/// chosen folder itself must be there.
pub fn make_subfolder(
    files: &dyn DestFs,
    place: &Place,
    rights: Rights,
    abandoned: &AtomicBool,
) -> io::Result<()> {
    let [chosen, subfolder] = &place.names[..] else {
        return Ok(());
    };
    match place.open(files) {
        Ok(_) => return Ok(()),
        Err(error) if error.kind() == io::ErrorKind::NotFound => {}
        Err(error) => return Err(error),
    }
    let holder = Place {
        folder: place.base.join(chosen),
        names: vec![chosen.clone()],
        ..place.clone()
    };
    let path = holder.locate(files, &holder.folder.join(subfolder))?;
    // A folder that was created without its rights would keep wrong ones.
    if rights.group.is_some_and(|group| !files.may_give(group)) {
        return Err(io::ErrorKind::PermissionDenied.into());
    }
    // Nobody waits any more for a thread that hung until now.
    if abandoned.load(Ordering::SeqCst) {
        return Err(io::ErrorKind::TimedOut.into());
    }
    match files.make_folder(&path) {
        Ok(()) => {}
        // Somebody else made it just now: its rights are theirs.
        Err(error) if error.kind() == io::ErrorKind::AlreadyExists => return Ok(()),
        Err(error) => return Err(error),
    }
    let folder = files.open_folder(&path, false)?;
    // The group first: the system may drop bits of the mode with it.
    if let Some(group) = rights.group {
        files.set_group(&folder, group)?;
    }
    if let Some(mode) = rights.mode {
        // What the folder above passes on, such as its group, stays.
        let passed_on = folder.metadata()?.mode() & 0o7000;
        files.set_mode(&folder, folder_mode(mode) | passed_on)?;
    }
    match files.sync_folder(&path) {
        Err(error) if !is_unsupported(&error) => Err(error),
        _ => Ok(()),
    }
}

/// The mode of a folder for files of this mode: who may read may enter.
fn folder_mode(mode: u32) -> u32 {
    mode | ((mode & 0o444) >> 2)
}

/// Some network file systems have no such call, and keep their own promise.
fn is_unsupported(error: &io::Error) -> bool {
    matches!(
        Errno::from_io_error(error),
        Some(Errno::INVAL | Errno::NOTSUP)
    )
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
/// An abandoned call stops between two pieces, and leaves nothing.
pub fn stage(
    files: &dyn DestFs,
    place: &Place,
    source: &Path,
    part: &Path,
    rights: Rights,
    fingerprint: &str,
    abandoned: &AtomicBool,
) -> Result<(), Failure> {
    // Before anything is created.
    let mut source = File::open(source).map_err(|_| Failure::SourceUnreadable)?;
    make_subfolder(files, place, rights, abandoned).map_err(|_| Failure::IoError)?;
    let part = place.locate(files, part).map_err(|_| Failure::IoError)?;
    let staged = write(files, &mut source, &part, rights, fingerprint, abandoned);
    if abandoned.load(Ordering::SeqCst) {
        // Nobody else comes back for it before the next start.
        let _ = files.remove(&part);
        return Err(Failure::Timeout);
    }
    staged
}

fn write(
    files: &dyn DestFs,
    source: &mut File,
    part: &Path,
    rights: Rights,
    fingerprint: &str,
    abandoned: &AtomicBool,
) -> Result<(), Failure> {
    let io_error = |_: io::Error| Failure::IoError;
    let unreadable = |_: io::Error| Failure::SourceUnreadable;
    let mut file = files.create(part).map_err(io_error)?;
    let mut hash = Sha256::new();
    pump(source, |bytes| {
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

pub fn publish(files: &dyn DestFs, place: &Place, part: &Path, target: &Path) -> Published {
    // Without its folder, nothing was renamed, whatever the reason.
    let located = (place.locate(files, part), place.locate(files, target));
    let (Ok(part), Ok(target)) = located else {
        return Published::NotThere;
    };
    let error = match files.publish(&part, &target) {
        Ok(()) => {
            let synced = files.sync_folder(&target);
            let durable = synced.map_or_else(|error| is_unsupported(&error), |()| true);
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
    let path = match place.locate(files, path) {
        Ok(path) => path,
        Err(_) if place.is_gone(files) => return Look::Absent,
        Err(_) => return Look::Unknown,
    };
    let found = match files.read_back(&path) {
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
    let path = match place.locate(files, path) {
        Ok(path) => path,
        Err(_) if place.is_gone(files) => return Look::Absent,
        Err(_) => return Look::Unknown,
    };
    let found = match files.size(&path) {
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
/// aside decides: when it works, the publish did not happen and cannot happen any more. With
/// the unfinished file in a chosen folder, neither the absence of both files nor a file with
/// other content decides anything: the
/// folder may have gone with them, and another one may have its name.
pub fn settle_publish(
    files: &dyn DestFs,
    place: &Place,
    step: &Step,
    fingerprint: &str,
) -> Settled {
    let staging = step.staging_folder();
    if !place.is_available(files) || !place.has_staging(files, staging) {
        return if place.has_no_folder(files) {
            Settled::Lost
        } else {
            Settled::Unknown
        };
    }
    let located = (
        place.locate(files, &step.part()),
        place.locate(files, &step.void()),
    );
    let (Ok(part), Ok(void)) = located else {
        return Settled::Unknown;
    };
    match files.exists(&void) {
        Ok(true) => return Settled::NotPublished,
        Ok(false) => {}
        Err(_) => return Settled::Unknown,
    }
    match files.set_aside(&part, &void) {
        Ok(()) => return Settled::NotPublished,
        Err(error) if error.kind() == io::ErrorKind::NotFound => {}
        Err(_) => return Settled::Unknown,
    }
    let Some(target) = step.final_path() else {
        return Settled::NotPublished;
    };
    match look(files, place, &target, fingerprint) {
        Look::Same => Settled::Published(CopyState::Present),
        // Another folder may have the name, with a file of its own.
        Look::Other | Look::Absent if place.keeps_parts(staging) => Settled::Lost,
        Look::Other => Settled::Published(CopyState::Changed),
        Look::Absent => Settled::Published(CopyState::Gone),
        Look::Unknown => Settled::Unknown,
    }
}

/// Whether a file is the one of another copy.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Same {
    Yes,
    No,
    /// The other folder is not there now. Its share may not be mounted.
    Absent,
    /// A folder does not tell.
    Unknown,
}

/// The place of another copy, for a comparison.
pub struct Other {
    pub folder: PathBuf,
    pub name: String,
    /// When its destination is still in the configuration.
    pub place: Option<Place>,
}

/// Compares a file with those that have these names in these folders: first the folders, as the
/// disk knows them, then the names. Capitals may make two names of one file.
pub fn compare(files: &dyn DestFs, place: &Place, name: &str, others: &[Other]) -> Vec<Same> {
    let identity = |found: fs::Metadata| (found.dev(), found.ino());
    let own = match place.open(files) {
        Ok(Some(folder)) => Ok(folder),
        Ok(None) => files.open_folder(&place.base, true),
        Err(error) => Err(error),
    };
    let own = own.and_then(|folder| Ok((identity(folder.metadata()?), folder)));
    let Ok((own_id, own)) = own else {
        return vec![Same::Unknown; others.len()];
    };
    let others = others.iter().map(|other| {
        let opened = files.open_folder(&other.folder, true);
        match opened.and_then(|folder| Ok(identity(folder.metadata()?))) {
            Ok(id) if id != own_id => Same::No,
            Ok(_) if other.name == name => Same::Yes,
            Ok(_) => {
                let found = |name: &str| fs::symlink_metadata(within(&own, name)).map(identity);
                match (found(name), found(&other.name)) {
                    (Ok(one), Ok(other)) if one == other => Same::Yes,
                    (Ok(_), Ok(_)) => Same::No,
                    (Ok(_), Err(error)) if error.kind() == io::ErrorKind::NotFound => Same::No,
                    (Err(_), Err(error)) if error.kind() == io::ErrorKind::NotFound => Same::Absent,
                    _ => Same::Unknown,
                }
            }
            Err(error) if is_no_folder(&error) => {
                let place = other.place.as_ref();
                if place.is_some_and(|place| place.is_gone(files)) {
                    Same::No
                } else {
                    Same::Absent
                }
            }
            Err(_) => Same::Unknown,
        }
    });
    others.collect()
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
    let located = (place.locate(files, target), place.locate(files, aside));
    let is_refused = match &located {
        (Ok(target), Ok(aside)) => files.set_aside(target, aside).is_err(),
        _ => true,
    };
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
            let located = (place.locate(files, aside), place.locate(files, target));
            let (Ok(aside), Ok(target)) = located else {
                return Settled::Unknown;
            };
            return match files.publish(&aside, &target) {
                Ok(()) => Settled::Published(CopyState::Changed),
                Err(_) => Settled::Unknown,
            };
        }
        Look::Absent => {}
    }
    let staging = aside.parent().unwrap_or(aside);
    if staging == place.folder && place.is_gone(files) {
        return Settled::Published(CopyState::Gone);
    }
    if !place.has_staging(files, staging) {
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

/// Deletes the temporary files of a step. Those in a chosen folder that is gone may come back
/// with it.
pub fn discard(files: &dyn DestFs, place: &Place, step: &Step) -> Discarded {
    let mut discarded = Discarded {
        removed: 0,
        all_gone: true,
    };
    let staging = step.staging_folder();
    for path in step.leftovers() {
        let removed = match place.locate(files, &path) {
            Ok(path) => files.remove(&path),
            Err(error) => Err(error),
        };
        match removed {
            Ok(()) => discarded.removed += 1,
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            Err(_) => discarded.all_gone = false,
        }
    }
    // Where no share is mounted, nothing is found and nothing is told.
    discarded.all_gone &= place.is_available(files) && place.has_staging(files, staging);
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
