//! Moving away what a command must not leave, without ever going through a
//! link: with `.claude -> ~/.claude` left behind, the owner's own hooks were
//! moved out of their home (critic, 2027-01-02).

use super::mounts::names;
use super::watch::Link;
use crate::infra::own_git::{harmless_repository, tame};
use std::fs::{self, File};
use std::io;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// Where things go: `$REGENT_HOME/sandbox/displaced/<stamp>`, or
/// `.regent-displaced/<stamp>` in the writable folder when they can't (another
/// filesystem).
pub(super) struct Away {
    home: PathBuf,
    stamp: String,
    moved: Vec<String>,
    /// The same, of repositories.
    git: Vec<String>,
    /// What a new repository stays without.
    tamed: Vec<String>,
    failed: Vec<String>,
}

impl Away {
    pub fn new(regent_home: &Path) -> Self {
        let now = SystemTime::now().duration_since(UNIX_EPOCH);
        Self {
            home: regent_home.join("sandbox").join("displaced"),
            stamp: now.map_or(0, |d| d.as_nanos()).to_string(),
            moved: Vec::new(),
            git: Vec::new(),
            tamed: Vec::new(),
            failed: Vec::new(),
        }
    }

    /// Moves `path`, which lies in the writable folder `root`. `why` is for the
    /// notice.
    pub fn take(&mut self, root: &Path, path: &Path, why: &str) {
        let n = self.moved.len() + self.git.len() + self.failed.len();
        let (dir, name) = (path.parent().unwrap_or(path), path.file_name());
        let name = name.unwrap_or_default();
        let gone = Way::to(root, dir, false).and_then(|from| {
            let to = format!("{n}-{}", name.display());
            self.somewhere(root, |place| {
                fs::rename(from.path.join(name), place.join(&to))
            })
        });
        let list = match gone {
            Ok(()) if path.iter().any(|part| part == ".git") => &mut self.git,
            Ok(()) => &mut self.moved,
            Err(_) => &mut self.failed,
        };
        list.push(format!("{}{why}", path.display()));
    }

    /// Takes what could start a program out of the new repository `git`, which
    /// stays. `Err`: it can't.
    pub fn tame(&mut self, root: &Path, git: &Path) -> Result<(), String> {
        if settled(git).is_ok() {
            return Ok(());
        }
        let n = self.tamed.len();
        let gone = Way::to(root, git.parent().unwrap_or(git), false).and_then(|from| {
            let at = from.path.join(".git");
            self.somewhere(root, |place| {
                tame(&at, &place.join(format!("git-{n}"))).map_err(io::Error::other)
            })
        });
        let gone = gone.map_err(|e| e.to_string())?.join(", ");
        self.tamed.push(format!("{}: {gone}", git.display()));
        Ok(())
    }

    /// Does `act` with each place things can go to, until one will do.
    fn somewhere<T>(&self, root: &Path, act: impl Fn(&Path) -> io::Result<T>) -> io::Result<T> {
        let home = self.home.join(&self.stamp);
        let first = fs::create_dir_all(&home).and_then(|()| act(&home));
        // The second name, where a command has made the first one a link.
        let beside = [String::new(), format!("-{}", self.stamp)];
        beside.iter().fold(first, |done, more| {
            let dir = root
                .join(format!(".regent-displaced{more}"))
                .join(&self.stamp);
            done.or_else(|_| act(&Way::to(root, &dir, true)?.path))
        })
    }

    /// What the model has to know; empty when there is nothing.
    pub fn notice(&self) -> String {
        let stamp = &self.stamp;
        let place = format!(
            "in $REGENT_HOME/sandbox/displaced/{stamp} (or .regent-displaced in the workspace)"
        );
        let all = [
            (
                &self.tamed,
                "a new repository stays, without what the owner's own git would start: ",
                format!(". That is {place}; hooks and such settings are theirs to add."),
            ),
            (
                &self.git,
                "this command left something in a repository that the owner's own git could start \
                 or write through. It was moved away: ",
                format!(". It is {place}."),
            ),
            (
                &self.moved,
                "this command made paths that are not the sandbox's to make; they were moved \
                 away: ",
                format!(
                    ". They are {place}. If the task needs one of them, make it with write_file."
                ),
            ),
            (
                &self.failed,
                "these protected paths could NOT be moved away: ",
                ". Don't run git or open the workspace in an editor until the owner has checked \
                 them."
                    .to_owned(),
            ),
        ];
        let said = all.iter().filter(|(paths, ..)| !paths.is_empty());
        said.map(|(paths, before, after)| {
            tracing::warn!(?paths, "sandbox: {before}");
            format!("\n[regent sandbox] {before}{}{after}\n", paths.join(", "))
        })
        .collect()
    }
}

/// Whether a new repository starts nothing. The owner's git may be at work in it,
/// or that of another command in the same project: its locks, which no finished
/// repository has, are gone in a moment.
pub(super) fn settled(git: &Path) -> Result<(), String> {
    let lock = |name: &std::ffi::OsString| Path::new(name).extension() == Some("lock".as_ref());
    for _ in 0..50 {
        let found = harmless_repository(git);
        if found.is_ok() || !names(git).unwrap_or_default().iter().any(lock) {
            return found;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    harmless_repository(git)
}

/// A folder, reached without a link, by a path that stays the same folder's
/// whatever another command does to the names on the way.
struct Way {
    path: PathBuf,
    _held: Option<File>,
}

impl Way {
    /// From `root`, which no command can move, to `dir` in it. `make`: what is
    /// missing of it.
    #[cfg(target_os = "linux")]
    fn to(root: &Path, dir: &Path, make: bool) -> io::Result<Self> {
        use std::os::fd::AsRawFd;
        let held = |path: &Path, flags| {
            let file = super::handle(path, flags | libc::O_DIRECTORY)?;
            let path = PathBuf::from(format!("/proc/self/fd/{}", file.as_raw_fd()));
            Ok::<_, io::Error>(Self {
                path,
                _held: Some(file),
            })
        };
        // A git folder that lies elsewhere isn't in `root`, and the way to it
        // isn't the command's to write.
        let Ok(rest) = dir.strip_prefix(root) else {
            return held(dir, 0);
        };
        rest.iter().try_fold(held(root, 0)?, |at, part| {
            let next = at.path.join(part);
            if make {
                let _ = fs::create_dir(&next);
            }
            held(&next, libc::O_NOFOLLOW)
        })
    }

    /// For the tests on the other systems.
    #[cfg(not(target_os = "linux"))]
    fn to(root: &Path, dir: &Path, make: bool) -> io::Result<Self> {
        let mut path = root.to_path_buf();
        for part in dir.strip_prefix(root).unwrap_or(Path::new("")) {
            path.push(part);
            if make {
                let _ = fs::create_dir(&path);
            }
            if !fs::symlink_metadata(&path)?.is_dir() {
                return Err(io::ErrorKind::NotADirectory.into());
            }
        }
        Ok(Self { path, _held: None })
    }
}

/// Makes a link again that a command took away or changed.
pub(super) fn put_link(link: &Link) {
    #[cfg(unix)]
    if let (Some(dir), Some(name)) = (link.at.parent(), link.at.file_name()) {
        let made = Way::to(&link.root, dir, false)
            .and_then(|way| std::os::unix::fs::symlink(&link.target, way.path.join(name)));
        if let Err(e) = made {
            tracing::error!(path = ?link.at, error = %e, "sandbox: a link was NOT put back");
        }
    }
    #[cfg(not(unix))]
    let _ = link;
}
