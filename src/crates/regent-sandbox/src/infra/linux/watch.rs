//! What a command must not leave behind, and putting that right once its tree
//! is dead. Mounts hold what is there when it starts; this is about the rest:
//! a protected path that was missing (`.vscode/tasks.json`, `AGENTS.md`), one
//! that is a link, and repositories that are new or stand where another was.
//! What goes is moved away and never deleted: it may be the owner's own, made
//! while the command ran.

use super::away::{Away, put_link, settled};
use super::mounts::{names, passes};
use crate::infra::own_git::{links as links_in, without_links};
use serde::{Deserialize, Serialize};
use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

/// Which one it is, whatever its name: its file system, its number there, and
/// when it was made, because a number is given out again.
pub(super) type Id = (u64, u64, u64);

/// What is remembered of one command; written down too, for a Regent that is
/// killed (`leftovers.rs`).
#[derive(Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Watch {
    /// The writable folders.
    pub(super) roots: Vec<PathBuf>,
    /// The `.git` in each of them and right below.
    pub(super) known: Vec<(PathBuf, Id)>,
    /// (writable folder, a protected path that is missing in it)
    pub(super) missing: Vec<(PathBuf, PathBuf)>,
    pub(super) links: Vec<Link>,
    pub(super) gits: Vec<Git>,
}

/// A protected path that is a link, and where it leads.
#[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(super) struct Link {
    pub root: PathBuf,
    pub at: PathBuf,
    pub target: PathBuf,
}

/// A git folder a command writes in.
#[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(super) struct Git {
    pub root: PathBuf,
    pub git: PathBuf,
    pub id: Id,
    pub names: Vec<OsString>,
    pub links: Vec<PathBuf>,
}

impl Watch {
    pub(super) fn keep(&mut self, link: Link) {
        if !self.links.contains(&link) {
            self.links.push(link);
        }
    }

    /// Looks after a command whose tree is dead. `ended`: when it died, if that
    /// was long ago; what was made later isn't its work. Returns the notice
    /// for the model, empty when nothing was wrong.
    pub fn finish(&self, regent_home: &Path, ended: Option<SystemTime>) -> String {
        let ours = |at: &Path| ended.is_none_or(|ended| !made_after(at, ended));
        let mut away = Away::new(regent_home);
        let mut wrong: Vec<(&Path, PathBuf, String)> = Vec::new();
        let now: Vec<(&PathBuf, PathBuf)> = (self.roots.iter())
            .flat_map(|root| repositories(root).into_iter().map(move |git| (root, git)))
            .collect();
        let missing = self.missing.iter().filter(|(_, p)| there(p));
        let (new, planted): (Vec<_>, Vec<_>) = missing.partition(|(_, p)| p.ends_with(".git"));
        // The same one under another name is the owner's own.
        let known = |git: &Path| id_of(git).is_some_and(|id| self.known.iter().any(|k| k.1 == id));
        let deeper = new.iter().map(|(root, git)| (root, git));
        let strange = now.iter().map(|(root, git)| (*root, git)).chain(deeper);
        for (root, git) in strange.filter(|(_, git)| !known(git) && ours(git)) {
            let swapped = self.known.iter().any(|(at, _)| at == git);
            if wrong.iter().any(|(_, at, _)| at == git) {
                continue;
            }
            // A new one stays, without what could start a program. One that
            // stands where another was goes whole.
            let done = match swapped {
                true => settled(git),
                false => away.tame(root, git),
            };
            if let Err(why) = done {
                wrong.push((root, git.clone(), format!(" ({why})")));
            }
        }
        wrong.extend((planted.into_iter()).map(|(root, p)| (&**root, p.clone(), String::new())));
        let mut said = String::new();
        for known in &self.gits {
            let Some(at) = known.place(&now) else {
                continue;
            };
            let new = names(&at).unwrap_or_default().into_iter();
            let new = new.filter(|n| !known.names.contains(n) && !passes(n));
            wrong.extend(new.map(|n| (&*known.root, at.join(n), String::new())));
            let links = known
                .links
                .iter()
                .filter_map(|l| l.strip_prefix(&known.git).ok());
            let mut links: Vec<PathBuf> = links.map(|l| at.join(l)).collect();
            if let Some(ended) = ended {
                let later = links_in(&at).unwrap_or_default();
                links.extend(later.into_iter().filter(|l| made_after(l, ended)));
            }
            said += &without_links(&at, &links);
        }
        let changed = |l: &&Link| fs::read_link(&l.at).ok().as_ref() != Some(&l.target);
        let (other, gone): (Vec<&Link>, Vec<&Link>) = self
            .links
            .iter()
            .filter(changed)
            .partition(|l| there(&l.at));
        wrong.extend((other.iter()).map(|l| (&*l.root, l.at.clone(), String::new())));
        wrong.retain(|(_, at, _)| ours(at));
        for (root, at, why) in &wrong {
            away.take(root, at, why);
        }
        // Long ago, the owner may have taken it away since.
        let gone = gone.into_iter().filter(|_| ended.is_none());
        for link in other.into_iter().filter(|l| !there(&l.at)).chain(gone) {
            put_link(link);
        }
        said + &away.notice()
    }
}

impl Git {
    /// Where it is now: a command may have renamed the folder around it.
    fn place(&self, now: &[(&PathBuf, PathBuf)]) -> Option<PathBuf> {
        let here = |git: &PathBuf| id_of(git) == Some(self.id);
        let mut all = std::iter::once(&self.git).chain(now.iter().map(|(_, git)| git));
        all.find(|git| here(git)).cloned()
    }
}

/// The `.git` of `root`, and of every folder right below it: an editor that is
/// open there runs git in each.
pub(super) fn repositories(root: &Path) -> Vec<PathBuf> {
    let entries = fs::read_dir(root).into_iter().flatten().flatten();
    let below = entries.filter(|e| e.file_type().is_ok_and(|kind| kind.is_dir()));
    let all = std::iter::once(root.to_path_buf()).chain(below.map(|e| e.path()));
    all.map(|dir| dir.join(".git"))
        .filter(|git| there(git))
        .collect()
}

fn there(path: &Path) -> bool {
    fs::symlink_metadata(path).is_ok()
}

pub(super) fn is_link(path: &Path) -> bool {
    fs::symlink_metadata(path).is_ok_and(|m| m.is_symlink())
}

/// A link's own, not that of what it leads to.
pub(super) fn id_of(path: &Path) -> Option<Id> {
    let meta = fs::symlink_metadata(path).ok()?;
    let made = (meta.created().ok()).and_then(|at| at.duration_since(SystemTime::UNIX_EPOCH).ok());
    let made = made.map_or(0, |at| at.as_nanos() as u64);
    #[cfg(unix)]
    let (disk, number) = {
        use std::os::unix::fs::MetadataExt;
        (meta.dev(), meta.ino())
    };
    // Only for the tests: no command of this tier runs here.
    #[cfg(not(unix))]
    let (disk, number) = (0, 0);
    Some((disk, number, made))
}

/// Whether the owner made it after the command had died. No program can choose
/// the time a file is made at, nor that of its last change, which is asked
/// where the other isn't kept.
fn made_after(path: &Path, ended: SystemTime) -> bool {
    let Ok(meta) = fs::symlink_metadata(path) else {
        return false;
    };
    #[cfg(unix)]
    let changed = {
        use std::os::unix::fs::MetadataExt;
        SystemTime::UNIX_EPOCH + Duration::from_secs(meta.ctime().max(0) as u64)
    };
    #[cfg(not(unix))]
    let changed = SystemTime::UNIX_EPOCH;
    meta.created().unwrap_or(changed) > ended + Duration::from_secs(10)
}

#[cfg(test)]
#[path = "tests/watch.rs"]
mod tests;
