//! What intake does with files. Nothing here logs: errors go up without a path.

use std::ffi::OsString;
use std::fs::{self, File, Metadata, OpenOptions};
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::os::unix::fs::{MetadataExt, OpenOptionsExt};
use std::path::Path;

use rustix::fs::{Advice, OFlags, fadvise, statvfs};
use sha2::{Digest, Sha256};

use crate::store::SourceVersion;

const BUFFER: usize = 256 * 1024;

/// A complete PDF file has its end mark within its last bytes, this many.
const PDF_TAIL: u64 = 1024;

/// What tells a source file from another one under the same name.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Identity {
    pub version: SourceVersion,
    inode: u64,
}

/// One name in an input folder.
pub struct Found {
    pub name: OsString,
    pub kind: Kind,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    File(Identity),
    Folder,
    /// A link, a special file, or a file whose attributes cannot be read.
    Other,
}

/// Which side of a copy failed.
#[derive(Debug)]
pub enum CopyError {
    Source(io::Error),
    Store(io::Error),
}

/// The file operations of intake. The tests replace some to make them fail.
pub trait Files: Send + Sync {
    /// What a folder holds at its top level.
    fn list(&self, folder: &Path) -> io::Result<Vec<Found>> {
        let mut found = Vec::new();
        for entry in fs::read_dir(folder)? {
            let entry = entry?;
            // Neither call follows a link.
            let kind = match entry.file_type() {
                Ok(kind) if kind.is_dir() => Kind::Folder,
                Ok(kind) if kind.is_file() => match entry.metadata() {
                    Ok(metadata) => Kind::File(identity(&metadata)),
                    Err(error) if error.kind() == io::ErrorKind::NotFound => continue,
                    Err(_) => Kind::Other,
                },
                _ => Kind::Other,
            };
            found.push(Found {
                name: entry.file_name(),
                kind,
            });
        }
        Ok(found)
    }

    /// Bytes that Pointsman may still write in this folder.
    fn free_space(&self, folder: &Path) -> io::Result<u64> {
        let space = statvfs(folder)?;
        Ok(space.f_bavail.saturating_mul(space.f_frsize))
    }

    /// Whether the source is still the same file.
    fn is_unchanged(&self, source: &Path, expected: Identity) -> io::Result<bool> {
        let metadata = fs::symlink_metadata(source)?;
        Ok(metadata.is_file() && identity(&metadata) == expected)
    }

    /// Whether a source ends as its type requires; true for a type without such a rule.
    fn is_complete(&self, source: &Path) -> io::Result<bool> {
        let mut file = open_source(source)?;
        let mut start = Vec::new();
        Read::by_ref(&mut file).take(5).read_to_end(&mut start)?;
        let size = file.seek(SeekFrom::End(0))?;
        file.seek(SeekFrom::Start(size.saturating_sub(PDF_TAIL)))?;
        let mut end = Vec::new();
        file.take(PDF_TAIL).read_to_end(&mut end)?;
        Ok(ends_complete(&start, &end))
    }

    /// The fingerprint of a source, or `None` when it is no longer the expected file.
    fn source_fingerprint(&self, source: &Path, expected: Identity) -> io::Result<Option<String>> {
        let mut file = open_source(source)?;
        if identity(&file.metadata()?) != expected {
            return Ok(None);
        }
        let mut hash = Sha256::new();
        pump(&mut file, |bytes| {
            hash.update(bytes);
            Ok::<_, io::Error>(())
        })??;
        let unchanged = self.is_unchanged(source, expected)?;
        Ok(unchanged.then(|| hex(&hash)))
    }

    /// Copies a source to a new file, on disk when this returns; gives the
    /// fingerprint of the bytes written, or `None` when the source is no longer the
    /// expected file.
    fn copy(
        &self,
        source: &Path,
        expected: Identity,
        target: &Path,
    ) -> Result<Option<String>, CopyError> {
        let mut source = open_source(source).map_err(CopyError::Source)?;
        let metadata = source.metadata().map_err(CopyError::Source)?;
        if identity(&metadata) != expected {
            return Ok(None);
        }
        let mut copy = File::create_new(target).map_err(CopyError::Store)?;
        let mut hash = Sha256::new();
        let mut size = 0;
        pump(&mut source, |bytes| {
            hash.update(bytes);
            size += bytes.len() as u64;
            copy.write_all(bytes)
        })
        .map_err(CopyError::Source)?
        .map_err(CopyError::Store)?;
        copy.sync_all().map_err(CopyError::Store)?;
        Ok((size == expected.version.size).then(|| hex(&hash)))
    }

    /// The fingerprint of a stored file, read from the disk as far as the system
    /// allows: dropping its cached pages is a request, not an order.
    fn read_back(&self, stored: &Path) -> io::Result<String> {
        let mut file = File::open(stored)?;
        let _ = fadvise(&file, 0, None, Advice::DontNeed);
        let mut hash = Sha256::new();
        pump(&mut file, |bytes| {
            hash.update(bytes);
            Ok::<_, io::Error>(())
        })??;
        Ok(hex(&hash))
    }

    /// Moves a verified copy to its final place, for good when this returns.
    fn place(&self, copy: &Path, target: &Path) -> io::Result<()> {
        fs::rename(copy, target)?;
        sync_folder(target)
    }

    /// Deletes a source.
    fn delete_source(&self, source: &Path) -> io::Result<()> {
        fs::remove_file(source)?;
        // Otherwise a power cut could bring back a file recorded as deleted. Not all
        // network file systems offer it, and the file is gone either way.
        let _ = sync_folder(source);
        Ok(())
    }
}

/// The real file operations.
pub struct System;

impl Files for System {}

fn identity(metadata: &Metadata) -> Identity {
    let modified_ns =
        i128::from(metadata.mtime()) * 1_000_000_000 + i128::from(metadata.mtime_nsec());
    Identity {
        version: SourceVersion {
            size: metadata.size(),
            modified_ns: i64::try_from(modified_ns).unwrap_or(i64::MAX),
        },
        inode: metadata.ino(),
    }
}

/// Opens a file of an input, where another program may put a link or a pipe under
/// the name at any moment: the first is refused, the second does not block.
fn open_source(path: &Path) -> io::Result<File> {
    let flags = OFlags::NOFOLLOW | OFlags::NONBLOCK;
    let file = OpenOptions::new()
        .read(true)
        .custom_flags(flags.bits().cast_signed())
        .open(path)?;
    if !file.metadata()?.is_file() {
        return Err(io::ErrorKind::InvalidInput.into());
    }
    Ok(file)
}

/// Passes a file on in pieces. The outer error comes from the file, the inner one
/// from `sink`.
fn pump<E>(
    file: &mut File,
    mut sink: impl FnMut(&[u8]) -> Result<(), E>,
) -> io::Result<Result<(), E>> {
    let mut buffer = vec![0; BUFFER];
    loop {
        let count = match file.read(&mut buffer) {
            Ok(0) => return Ok(Ok(())),
            Ok(count) => count,
            Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
            Err(error) => return Err(error),
        };
        if let Err(error) = sink(&buffer[..count]) {
            return Ok(Err(error));
        }
    }
}

/// Makes the names in the folder of `path` durable.
fn sync_folder(path: &Path) -> io::Result<()> {
    let folder = path.parent().ok_or(io::ErrorKind::InvalidInput)?;
    File::open(folder)?.sync_all()
}

fn hex(hash: &Sha256) -> String {
    hash.clone()
        .finalize()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

/// Judges a file by its first bytes and its last ones.
fn ends_complete(start: &[u8], end: &[u8]) -> bool {
    const PDF_END: &[u8] = b"%%EOF";
    const WHITE_SPACE: &[u8] = b"\0\t\n\x0c\r ";

    if start.starts_with(b"%PDF-") {
        let last = end
            .iter()
            .rposition(|byte| !WHITE_SPACE.contains(byte))
            .map_or(0, |index| index + 1);
        end[..last].ends_with(PDF_END)
    } else if start.starts_with(&[0xff, 0xd8, 0xff]) {
        end.ends_with(&[0xff, 0xd9])
    } else {
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pdf_and_jpeg_files_must_end_as_complete_ones() {
        let jpeg = [0xff, 0xd8, 0xff, 0xe0, 1, 2, 0xff, 0xd9];
        let trailing = [b"%PDF-1.7\n%%EOF".as_slice(), &[b' '; 1019]].concat();
        let too_much = [b"%PDF-1.7\n%%EOF".as_slice(), &[b' '; 1020]].concat();
        for (content, complete) in [
            (b"%PDF-1.7\n1 0 obj\n%%EOF".as_slice(), true),
            (b"%PDF-1.7\n%%EOF\r\n\0\0 \t", true),
            (&trailing, true),
            (&too_much, false),
            (b"%PDF-1.7\n1 0 obj\n", false),
            (b"%PDF-1.7\n%%EOF\n2 0 obj", false),
            (b"%PDF-", false),
            (&jpeg, true),
            (&jpeg[..7], false),
            (&[0xff, 0xd8, 0xff], false),
            (b"any other type", true),
            (b"%PD", true),
        ] {
            let folder = tempfile::tempdir().unwrap();
            let path = folder.path().join("file");
            fs::write(&path, content).unwrap();
            assert_eq!(System.is_complete(&path).unwrap(), complete, "{content:?}");
        }
    }

    #[test]
    fn a_link_or_a_pipe_is_not_opened_as_a_source() {
        let folder = tempfile::tempdir().unwrap();
        let (file, link, pipe) = (
            folder.path().join("file"),
            folder.path().join("link"),
            folder.path().join("pipe"),
        );
        fs::write(&file, "x").unwrap();
        std::os::unix::fs::symlink(&file, &link).unwrap();
        let made = std::process::Command::new("mkfifo").arg(&pipe).status();
        assert!(made.unwrap().success());
        assert!(open_source(&file).is_ok());
        assert!(open_source(&link).is_err());
        assert!(open_source(&pipe).is_err());
    }
}
