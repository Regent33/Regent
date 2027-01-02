//! What one command's mounts are, read from the disk just before it starts
//! (a denied path made since the last command is hidden too), and what it
//! must not leave behind (`watch.rs`). Plain `std::fs`, so every OS tests it.

use super::argv::Mount;
use super::watch::{Git, Link, Watch, id_of, is_link, repositories};
use crate::domain::defaults::git_data;
use crate::domain::paths::{resolve_root, within};
use crate::infra::own_git::links;
use std::ffi::{OsStr, OsString};
use std::fs;
use std::path::{Path, PathBuf};

/// A protected name may be a link to a link; longer ways are nobody's.
const HOPS: u8 = 5;
/// So many submodules, and second worktrees, get a git folder they can write.
const INNER: usize = 20;

/// The folders and paths a command's mounts are made of.
pub struct Ground<'a> {
    pub writable: &'a [PathBuf],
    pub denied: &'a [PathBuf],
    /// Not the sandbox's to change, in the writable folders.
    pub protected: &'a [PathBuf],
    /// Git folders that lie elsewhere (`git_home.rs`), each with the writable
    /// folder they belong to.
    pub git_homes: &'a [(PathBuf, PathBuf)],
    /// The owner's Unix sockets.
    pub sockets: &'a [PathBuf],
}

/// The mounts for the policy's paths as they are on disk now.
/// - A writable root that exists is bound read-write.
/// - A denied folder is hidden by a tmpfs, a denied file by `/dev/null`.
///   One that doesn't exist needs nothing: the root is read-only, so no
///   command can make it.
/// - A protected path is bound read-only over itself (a mount point can't be
///   renamed or deleted either). A `.git` folder is bound read-write over
///   itself (so it can't be moved aside and replaced) with every entry but
///   git's data read-only in it ([`git_data`]): git still commits.
/// - Nothing is mounted through a link: `.idea -> ../.ssh` laid the keys over
///   their own cover (critic, 2027-01-02). See [`Plan::guard`].
pub fn plan(ground: &Ground<'_>) -> (Vec<Mount>, Watch) {
    let mut plan = Plan {
        ground,
        mounts: Vec::new(),
        watch: Watch::default(),
    };
    for root in ground.writable.iter().filter(|w| w.is_dir()) {
        plan.mounts.push(Mount::Writable(root.clone()));
        plan.watch.roots.push(root.clone());
        let there = repositories(root).into_iter();
        let known = there.filter_map(|git| id_of(&git).map(|id| (git, id)));
        plan.watch.known.extend(known);
    }
    for d in ground.denied {
        match fs::metadata(d) {
            Ok(m) if m.is_dir() => plan.mounts.push(Mount::HideDir(d.clone())),
            Ok(_) => plan.mounts.push(Mount::HideFile(d.clone())),
            Err(_) => {}
        }
    }
    for path in ground.protected {
        plan.guard(path, HOPS);
    }
    // A command talks only to sockets in a place it can write (`connects.rs`).
    for socket in ground.sockets {
        if plan.root_of(socket).is_some() {
            plan.add(Mount::ReadOnly(socket.clone()));
        }
    }
    for (root, git) in ground.git_homes {
        if !ground.denied.iter().any(|d| within(git, d)) {
            plan.git(root, git);
        }
    }
    (plan.mounts, plan.watch)
}

struct Plan<'a> {
    ground: &'a Ground<'a>,
    mounts: Vec<Mount>,
    watch: Watch,
}

impl Plan<'_> {
    /// The writable folder `path` lies in, unless what is denied lies deeper.
    fn root_of(&self, path: &Path) -> Option<PathBuf> {
        let deepest = |roots: &[PathBuf]| {
            let holding = roots.iter().filter(|r| within(path, r));
            holding.max_by_key(|r| r.components().count()).cloned()
        };
        let depth = |p: &PathBuf| p.components().count();
        let root = deepest(self.ground.writable)?;
        let denied = deepest(self.ground.denied).is_some_and(|d| depth(&d) >= depth(&root));
        (!denied).then_some(root)
    }

    /// Keeps `path` as it is. A link on the way to it can't hold a mount: it is
    /// remembered and put back (`watch.rs`), and what it leads to is guarded
    /// where that really is. Outside of the writable folders that is nowhere:
    /// nothing there can be written.
    fn guard(&mut self, path: &Path, hops: u8) {
        let Some(root) = self.root_of(path) else {
            return;
        };
        let way = path.ancestors().take_while(|a| *a != root);
        if let Some(link) = way.filter(|a| is_link(a)).last() {
            let Ok(target) = fs::read_link(link) else {
                return;
            };
            let to = link.parent().unwrap_or(&root).join(&target);
            let to = match (to.parent(), to.file_name()) {
                (Some(parent), Some(name)) => resolve_root(parent).join(name),
                _ => resolve_root(&to),
            };
            let rest = path.strip_prefix(link).unwrap_or(Path::new(""));
            // Joined with nothing, a path gets a `/` at its end.
            let next = rest.iter().fold(to, |to, name| to.join(name));
            self.watch.keep(Link {
                root,
                at: link.to_path_buf(),
                target,
            });
            if hops > 0 {
                self.guard(&next, hops - 1);
            }
            return;
        }
        // `.claude`, whose own names are guarded: with it moved aside, they
        // are another folder's. A repository may be renamed.
        let holder = path
            .parent()
            .filter(|dir| *dir != root && !path.ends_with(".git"));
        if let Some(holder) = holder.filter(|dir| dir.is_dir()) {
            self.add(Mount::Fixed(holder.to_path_buf()));
        }
        match fs::symlink_metadata(path) {
            Ok(m) if m.is_dir() && path.file_name() == Some(OsStr::new(".git")) => {
                self.git(&root, path);
                for inner in self.inner(path) {
                    self.git(&root, &inner);
                }
            }
            Ok(_) => self.add(Mount::ReadOnly(path.to_path_buf())),
            Err(_) => self.watch.missing.push((root, path.to_path_buf())),
        }
    }

    fn add(&mut self, mount: Mount) {
        if !self.mounts.contains(&mount) {
            self.mounts.push(mount);
        }
    }

    /// A git folder: open, but for what isn't git's data.
    fn git(&mut self, root: &Path, git: &Path) {
        let (Some(names), Some(id)) = (names(git), id_of(git)) else {
            return self.add(Mount::ReadOnly(git.to_path_buf()));
        };
        if self.watch.gits.iter().any(|known| known.id == id) {
            return;
        }
        self.add(Mount::Fixed(git.to_path_buf()));
        for name in names.iter().filter(|n| !passes(n)) {
            let at = git.join(name);
            match is_link(&at) {
                true => self.guard(&at, HOPS),
                false => self.add(Mount::ReadOnly(at)),
            }
        }
        self.watch.gits.push(Git {
            root: root.to_path_buf(),
            links: links(git).unwrap_or_default(),
            git: git.to_path_buf(),
            id,
            names,
        });
    }

    /// The git folders of its submodules, and of its second worktrees that lie
    /// in a writable folder: a commit there writes here.
    fn inner(&self, git: &Path) -> Vec<PathBuf> {
        let mut found = Vec::new();
        // A submodule's name may have `/` in it.
        let mut todo = vec![(git.join("modules"), 3u8)];
        while let Some((dir, deeper)) = todo.pop() {
            for at in folders(&dir) {
                match at.join("HEAD").is_file() {
                    true => found.push(at),
                    false if deeper > 0 => todo.push((at, deeper - 1)),
                    false => {}
                }
            }
        }
        let here = |at: &PathBuf| {
            let back = fs::read_to_string(at.join("gitdir")).unwrap_or_default();
            self.root_of(Path::new(back.trim())).is_some()
        };
        found.extend(folders(&git.join("worktrees")).into_iter().filter(here));
        found.truncate(INNER);
        found
    }
}

/// So many projects side by side are guarded: each costs a look per command.
const SIDE_BY_SIDE: usize = 20;

/// The repositories to guard in `root`. The policy knows those that were there
/// when it was made; an earlier command may have made one since.
pub(super) fn guarded_gits(root: &Path) -> Vec<PathBuf> {
    let mut all = repositories(root);
    all.truncate(SIDE_BY_SIDE);
    all
}

/// The sockets with a path in `table`, the kernel's `/proc/net/unix`. A command
/// has a table of its own, so these are the owner's.
pub(super) fn sockets(table: &str) -> Vec<PathBuf> {
    let path = |line: &str| line.find(" /").map(|at| PathBuf::from(&line[at + 1..]));
    table.lines().filter_map(path).collect()
}

/// What in a git folder a command may make and change: git's data, and the
/// locks git takes. One may be the owner's own git at work, and nothing starts
/// what is in it.
pub(super) fn passes(name: &OsStr) -> bool {
    let name = Path::new(name);
    git_data(name) || name.extension() == Some(OsStr::new("lock"))
}

pub(super) fn names(dir: &Path) -> Option<Vec<OsString>> {
    let entries = fs::read_dir(dir).ok()?;
    Some(entries.flatten().map(|e| e.file_name()).collect())
}

/// The real folders in `dir`.
fn folders(dir: &Path) -> Vec<PathBuf> {
    let entries = fs::read_dir(dir).into_iter().flatten().flatten();
    let real = entries.filter(|e| e.file_type().is_ok_and(|kind| kind.is_dir()));
    real.map(|e| e.path()).collect()
}

#[cfg(test)]
#[path = "tests/mounts.rs"]
mod tests;
