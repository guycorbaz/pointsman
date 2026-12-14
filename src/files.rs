//! File operations that intake and routing share. Nothing here logs: errors go up
//! without a path.

use std::fs::{File, OpenOptions};
use std::io::{self, Read};
use std::os::fd::AsRawFd;
use std::os::unix::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};

use rustix::fs::{Advice, OFlags, fadvise};
use sha2::{Digest, Sha256};

const BUFFER: usize = 256 * 1024;

/// Opens a file in a folder where another program may put a link or a pipe under the
/// name at any moment: the first is refused, the second does not block.
pub fn open_regular(path: &Path) -> io::Result<File> {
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

/// Opens a folder, so that what is done through it stays in this folder, whatever takes its
/// name meanwhile. Unless `follows`, a link is refused.
pub fn open_folder(path: &Path, follows: bool) -> io::Result<File> {
    let mut flags = OFlags::DIRECTORY;
    if !follows {
        flags |= OFlags::NOFOLLOW;
    }
    OpenOptions::new()
        .read(true)
        .custom_flags(flags.bits().cast_signed())
        .open(path)
}

/// The address of a name in an open folder.
pub fn within(folder: &File, name: impl AsRef<Path>) -> PathBuf {
    let open = format!("/proc/self/fd/{}", folder.as_raw_fd());
    PathBuf::from(open).join(name)
}

/// Passes a file on in pieces. The outer error comes from the file, the inner one
/// from `sink`.
pub fn pump<E>(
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
pub fn sync_folder(path: &Path) -> io::Result<()> {
    let folder = path.parent().ok_or(io::ErrorKind::InvalidInput)?;
    File::open(folder)?.sync_all()
}

pub fn hex(hash: &Sha256) -> String {
    hash.clone()
        .finalize()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

/// The fingerprint of a file, read from the disk as far as the system allows:
/// dropping its cached pages is a request, not an order.
pub fn read_back(path: &Path) -> io::Result<String> {
    let mut file = open_regular(path)?;
    let _ = fadvise(&file, 0, None, Advice::DontNeed);
    let mut hash = Sha256::new();
    pump(&mut file, |bytes| {
        hash.update(bytes);
        Ok::<_, io::Error>(())
    })??;
    Ok(hex(&hash))
}
