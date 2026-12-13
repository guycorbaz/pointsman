//! The check of a configuration against the folders that exist now.

use std::fs;
use std::path::{Path, PathBuf};

use super::{Checked, Code, Finding};

/// Adds the warnings about the folders of a checked configuration.
///
/// Reads the file system, so it may block on a network share.
pub fn check_folders(checked: &mut Checked) {
    let mounts = fs::read_to_string("/proc/self/mountinfo").unwrap_or_else(|error| {
        tracing::warn!(kind = %error.kind(), "mount table not readable: staging mounts not compared");
        String::new()
    });
    check_folders_with(checked, &mounts);
}

fn check_folders_with(checked: &mut Checked, mounts: &str) {
    let Checked {
        config,
        warnings,
        lines,
    } = checked;
    let mut warn = |code, path: String| {
        let line = lines.get(&path).copied();
        warnings.push(Finding::new(code, &path, line, &[]));
    };
    for (index, input) in config.inputs.iter().enumerate() {
        if !Path::new(&input.path).is_dir() {
            warn(Code::PathMissingNow, format!("input[{index}].path"));
        }
    }
    for (index, destination) in config.destinations.iter().enumerate() {
        let folder = existing(&destination.path);
        if folder.is_none() {
            warn(Code::PathMissingNow, format!("destination[{index}].path"));
        }
        let Some(staging) = &destination.staging else {
            continue;
        };
        let staging = existing(staging);
        let key = format!("destination[{index}].staging");
        match (folder, staging) {
            (_, None) => warn(Code::PathMissingNow, key),
            (Some(folder), Some(staging))
                if mount_id(mounts, &folder) != mount_id(mounts, &staging) =>
            {
                warn(Code::StagingOtherMount, key);
            }
            _ => {}
        }
    }
    super::validate::sort(warnings);
}

/// The path without symbolic link, when it names a folder that exists.
fn existing(path: &str) -> Option<PathBuf> {
    let path = fs::canonicalize(path).ok()?;
    path.is_dir().then_some(path)
}

/// Id of the mount a path lies under, from the text of `/proc/self/mountinfo`.
///
/// Device numbers would not do: two bind mounts of one file system share theirs,
/// and a rename from one to the other fails all the same.
pub fn mount_id<'m>(mounts: &'m str, path: &Path) -> Option<&'m str> {
    let mut best: Option<(usize, &str)> = None;
    for line in mounts.lines() {
        let mut fields = line.split(' ');
        let (Some(id), Some(point)) = (fields.next(), fields.nth(3)) else {
            continue;
        };
        let point = unescape(point);
        let point = Path::new(&point);
        if !path.starts_with(point) {
            continue;
        }
        let depth = point.components().count();
        // On a tie the later line wins: it is mounted over the earlier one.
        if best.is_none_or(|(deepest, _)| depth >= deepest) {
            best = Some((depth, id));
        }
    }
    best.map(|(_, id)| id)
}

/// Undoes the octal escapes the kernel writes for spaces, tabs, line feeds and backslashes.
fn unescape(field: &str) -> String {
    field
        .replace("\\040", " ")
        .replace("\\011", "\t")
        .replace("\\012", "\n")
        .replace("\\134", "\\")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::parse_toml;

    const MOUNTS: &str = "\
21 1 8:1 / / rw,relatime - ext4 /dev/sda1 rw
30 21 8:1 /a /nas/a rw,relatime shared:1 - ext4 /dev/sda1 rw
31 21 8:1 /b /nas/b\\040c rw,relatime shared:1 - ext4 /dev/sda1 rw
32 21 8:1 /b /nas/b\\040c rw,relatime shared:1 - ext4 /dev/sda1 rw
";

    #[test]
    fn mount_is_the_deepest_one_holding_the_path() {
        for (path, id) in [
            ("/", "21"),
            ("/nas", "21"),
            ("/nas/a", "30"),
            ("/nas/a/deep/er", "30"),
            ("/nas/ab", "21"),
            ("/nas/b c/x", "32"),
        ] {
            assert_eq!(mount_id(MOUNTS, Path::new(path)), Some(id), "{path}");
        }
    }

    #[test]
    fn missing_folders_and_other_mounts_are_warned_about_with_their_line() {
        let root = tempfile::tempdir().unwrap();
        let root = root.path().canonicalize().unwrap();
        for folder in ["out", "staging"] {
            fs::create_dir(root.join(folder)).unwrap();
        }
        fs::write(root.join("file"), "").unwrap();
        let root = root.to_str().unwrap();
        let text = format!(
            "schema = 1
[[destination]]
id = \"a\"
path = \"{root}/out\"
staging = \"{root}/staging\"
[[destination]]
id = \"b\"
path = \"{root}/missing\"
staging = \"{root}/missing-staging\"
[[queue]]
id = \"q\"
label = \"Q\"
[[input]]
id = \"i\"
path = \"{root}/file\"
queue = \"q\"
"
        );
        let found = |mounts: &str| -> Vec<(Code, usize)> {
            let mut checked = parse_toml(&text, &[]).unwrap();
            check_folders_with(&mut checked, mounts);
            checked
                .warnings
                .iter()
                .map(|warning| (warning.code, warning.line.unwrap()))
                .collect()
        };
        let missing = [
            (Code::PathMissingNow, 8),
            (Code::PathMissingNow, 9),
            (Code::PathMissingNow, 15),
        ];
        assert_eq!(found("1 0 8:1 / / rw - ext4 x rw\n"), missing);
        assert_eq!(found(""), missing, "no mount table, no comparison");

        let separate =
            format!("1 0 8:1 / / rw - ext4 x rw\n2 1 8:1 / {root}/staging rw - ext4 x rw\n");
        let mut expected = vec![(Code::StagingOtherMount, 5)];
        expected.extend(missing);
        assert_eq!(found(&separate), expected);
    }
}
