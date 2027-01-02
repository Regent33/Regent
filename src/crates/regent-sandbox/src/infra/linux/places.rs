//! Whether each guarded mount shows what lies at its own place. bwrap looks up
//! a path first and mounts later, and another command that still runs in the
//! project can put a link to the keys there in between: they then lay open in
//! the next sandbox (found by trying, 2027-01-02). Nothing can be held still
//! from outside, so the bridge looks at the result before the command starts.

use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};

/// The first of `guarded` that isn't right, in `table`, the kernel's
/// `/proc/self/mountinfo`. One that `is_there` no more needs no mount.
pub fn misplaced<'a>(
    table: &str,
    guarded: &'a [PathBuf],
    is_there: impl Fn(&Path) -> bool,
) -> Option<&'a PathBuf> {
    let mounts: Vec<Shown> = table.lines().filter_map(Shown::read).collect();
    guarded.iter().find(|path| {
        // The last one there lies on top.
        let Some(own) = mounts.iter().rposition(|m| m.at == **path) else {
            return is_there(path);
        };
        // What it was mounted on.
        let under = mounts
            .iter()
            .enumerate()
            .filter(|(i, m)| match m.at == **path {
                true => *i < own,
                false => path.starts_with(&m.at),
            });
        let under = under.max_by_key(|(i, m)| (m.at.components().count(), *i));
        under.is_none_or(|(_, under)| {
            let inside = path.strip_prefix(&under.at).unwrap_or(path);
            // A Windows disk may write the same name in another way.
            let plain = |path: &Path| -> Vec<OsString> {
                path.iter().map(OsStr::to_ascii_lowercase).collect()
            };
            let own = &mounts[own];
            let right = inside
                .iter()
                .fold(under.root.clone(), |at, name| at.join(name));
            own.disk != under.disk || plain(&own.root) != plain(&right)
        })
    })
}

/// One line: which disk, what of it, and where.
struct Shown<'a> {
    disk: &'a str,
    root: PathBuf,
    at: PathBuf,
}

impl<'a> Shown<'a> {
    fn read(line: &'a str) -> Option<Self> {
        let mut words = line.split(' ').skip(2);
        Some(Self {
            disk: words.next()?,
            root: plain(words.next()?),
            at: plain(words.next()?),
        })
    }
}

/// The kernel writes a space in a name as `\040`.
fn plain(word: &str) -> PathBuf {
    let mut parts = word.split('\\');
    let mut out = parts.next().unwrap_or_default().to_owned();
    for part in parts {
        let code = part
            .get(..3)
            .and_then(|code| u8::from_str_radix(code, 8).ok());
        out.push(code.map_or('\\', char::from));
        out.push_str(part.get(3..).unwrap_or_default());
    }
    out.into()
}

#[cfg(test)]
mod tests {
    use super::*;

    const TABLE: &str = "\
21 1 8:1 / / ro,nodev - ext4 /dev/sda1 rw
22 21 0:5 / /proc rw - proc proc rw
23 21 0:40 / /h/.regent ro - tmpfs tmpfs rw
24 23 8:1 /h/.regent/my\\040app /h/.regent/my\\040app rw - ext4 /dev/sda1 rw
25 24 8:1 /h/.regent/my\\040app/.git /h/.regent/my\\040app/.git rw - ext4 /dev/sda1 rw
26 25 8:1 /h/.regent/my\\040app/.git/config /h/.regent/my\\040app/.git/config ro - ext4 x rw
27 24 8:1 /h/.ssh /h/.regent/my\\040app/.idea ro - ext4 /dev/sda1 rw
28 24 8:17 / /h/.regent/my\\040app/disk rw - ext4 /dev/sdb1 rw
29 28 8:17 / /h/.regent/my\\040app/disk ro - ext4 /dev/sdb1 rw
30 24 8:17 /.vscode /h/.regent/my\\040app/.vscode ro - ext4 /dev/sdb1 rw
";

    fn first_wrong(names: &[&str], is_there: bool) -> Option<PathBuf> {
        let app = Path::new("/h/.regent/my app");
        let guarded: Vec<PathBuf> = names.iter().map(|name| app.join(name)).collect();
        let wrong = misplaced(TABLE, &guarded, |_| is_there);
        wrong.map(|path| path.strip_prefix(app).unwrap().to_path_buf())
    }

    #[test]
    fn a_mount_that_shows_another_place_is_found() {
        // Its own place, one inside of it, and a disk of the owner's.
        assert_eq!(first_wrong(&[".git", ".git/config", "disk"], true), None);
        for other in [".idea", ".vscode"] {
            assert_eq!(first_wrong(&[".git", other], true), Some(other.into()));
        }
    }

    #[test]
    fn one_without_a_mount_is_wrong_only_while_it_is_there() {
        assert_eq!(first_wrong(&[".git/gc.pid"], false), None);
        assert!(first_wrong(&[".git/gc.pid"], true).is_some());
    }
}
