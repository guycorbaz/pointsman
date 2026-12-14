//! The check of a configuration against the folders that exist now.

use std::fs;
use std::path::{Path, PathBuf};

use super::{Checked, Code, Destination, Finding};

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
    let mut warn_of = |code, path: String, args: &[(&'static str, &str)]| {
        let line = lines.get(&path).copied();
        warnings.push(Finding::new(code, &path, line, args));
    };
    for (path, other) in chosen_overlaps(&config.destinations, mounts) {
        warn_of(Code::PathChooseFolderOverlapNow, path, &[("other", other)]);
    }
    let mut warn = |code, path: String| warn_of(code, path, &[]);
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

/// Where links or mounts lead the folder of a destination, or its staging folder, into the
/// one of a destination where a person chooses a folder, or the reverse: the key of the
/// first one, and the id of the second one. The paths alone are checked before.
fn chosen_overlaps<'c>(destinations: &'c [Destination], mounts: &str) -> Vec<(String, &'c str)> {
    let mut overlaps = Vec::new();
    if destinations.iter().all(|one| !one.choose_folder) {
        return overlaps;
    }
    let mounts = read_mounts(mounts);
    let places = |path: &str| existing(path).map(|path| Located::new(path, &mounts));
    let found: Vec<_> = destinations
        .iter()
        .map(|one| {
            let staging = one.staging.as_deref();
            (one, places(&one.path), staging.and_then(places))
        })
        .collect();
    let choosing: Vec<_> = found
        .iter()
        .enumerate()
        .filter_map(|(index, (other, path, _))| {
            let path = path.as_ref().filter(|_| other.choose_folder)?;
            Some((index, *other, path))
        })
        .collect();
    for (index, (one, path, staging)) in found.iter().enumerate() {
        for &(other_index, other, other_path) in &choosing {
            if index == other_index {
                continue;
            }
            let meets = |place: &Option<Located>| {
                let place = place.as_ref();
                place.is_some_and(|place| place.overlaps(other_path))
            };
            // Each pair of folders once, at the later one.
            if (other_index < index || !one.choose_folder) && meets(path) {
                let (later, earlier) = if other_index < index {
                    (index, other)
                } else {
                    (other_index, *one)
                };
                overlaps.push((format!("destination[{later}].path"), earlier.id.as_str()));
            }
            if meets(staging) {
                overlaps.push((format!("destination[{index}].staging"), other.id.as_str()));
            }
        }
    }
    overlaps
}

/// A folder that exists, under its real path, and under its path in its file system.
struct Located {
    path: PathBuf,
    /// With the number of the device. Two mounts of one folder have it in common.
    inner: Option<(String, PathBuf)>,
}

impl Located {
    fn new(path: PathBuf, mounts: &[Mount]) -> Self {
        let inner = deepest(mounts, &path).and_then(|mount| {
            let rest = path.strip_prefix(&mount.point).ok()?;
            let inner = Path::new(&mount.root).join(rest);
            Some((mount.device.to_owned(), inner))
        });
        Self { path, inner }
    }

    fn overlaps(&self, other: &Self) -> bool {
        let meet = |one: &Path, other: &Path| one.starts_with(other) || other.starts_with(one);
        let is_inner = match (&self.inner, &other.inner) {
            (Some((device, one)), Some((other_device, other))) => {
                device == other_device && meet(one, other)
            }
            _ => false,
        };
        is_inner || meet(&self.path, &other.path)
    }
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
    deepest(&read_mounts(mounts), path).map(|mount| mount.id)
}

struct Mount<'m> {
    id: &'m str,
    device: &'m str,
    /// The folder of its file system that is mounted.
    root: String,
    point: PathBuf,
}

/// The mounts, in the order of the text.
fn read_mounts(mounts: &str) -> Vec<Mount<'_>> {
    let mounts = mounts.lines().filter_map(|line| {
        let fields: Vec<_> = line.splitn(6, ' ').collect();
        let [id, _, device, root, point, ..] = fields[..] else {
            return None;
        };
        Some(Mount {
            id,
            device,
            root: unescape(root),
            point: PathBuf::from(unescape(point)),
        })
    });
    mounts.collect()
}

/// The mount that a path lies under. On a tie the later one wins: it is mounted over the
/// earlier one.
fn deepest<'l, 'm>(mounts: &'l [Mount<'m>], path: &Path) -> Option<&'l Mount<'m>> {
    let around = mounts.iter().filter(|mount| path.starts_with(&mount.point));
    around.max_by_key(|mount| mount.point.components().count())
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
    fn links_and_mounts_into_the_place_of_chosen_folders_are_warned_about() {
        let root = tempfile::tempdir().unwrap();
        let root = root.path().canonicalize().unwrap();
        for folder in ["projects/a", "projects/work", "bound", "apart", "other"] {
            fs::create_dir_all(root.join(folder)).unwrap();
        }
        std::os::unix::fs::symlink(root.join("projects/a"), root.join("link")).unwrap();
        let root = root.to_str().unwrap();
        // `bound` is a second mount of `projects/a`, and `other` of a folder beside.
        let mounts = format!(
            "1 0 8:1 / / rw - ext4 x rw\n\
             2 1 8:1 {root}/projects/a {root}/bound rw - ext4 x rw\n\
             3 1 8:1 {root}/projects-2 {root}/other rw - ext4 x rw\n\
             4 1 8:2 {root}/projects {root}/apart rw - ext4 y rw\n"
        );
        let found = |choose: bool, second: &str| -> Vec<(String, String)> {
            let text = format!(
                "schema = 1\n[[destination]]\nid = \"first\"\npath = \"{root}/projects\"\n\
                 choose_folder = {choose}\n[[destination]]\nid = \"second\"\n{second}\n"
            )
            .replace('$', root);
            let mut checked = parse_toml(&text, &[]).unwrap();
            check_folders_with(&mut checked, &mounts);
            let warnings = checked.warnings.into_iter();
            warnings
                .filter(|warning| warning.code == Code::PathChooseFolderOverlapNow)
                .map(|warning| (warning.path, warning.args[0].1.clone()))
                .collect()
        };
        let at = |key: &str| vec![(format!("destination[1].{key}"), "first".to_owned())];
        for (second, expected) in [
            ("path = \"$/link\"", at("path")),
            ("path = \"$/bound\"", at("path")),
            ("path = \"$/apart\"", vec![]),
            ("path = \"$/other\"", vec![]),
            ("path = \"$/other\"\nstaging = \"$/link\"", at("staging")),
            ("path = \"$/other\"\nstaging = \"$/bound\"", at("staging")),
        ] {
            assert_eq!(found(true, second), expected, "{second}");
            assert_eq!(found(false, second), [], "{second}");
        }
        // Each pair is told once, at the later one, whichever of the two has the choice.
        let chosen = "path = \"$/link\"\nchoose_folder = true";
        for first in [false, true] {
            assert_eq!(found(first, chosen), at("path"), "{first}");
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
