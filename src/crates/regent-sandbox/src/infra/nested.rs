//! Repositories inside the workspace's own (blind review, 2026-12-28).
//!
//! `git status` goes into every folder the index notes as a submodule, and
//! starts what that repository's settings name. A command could leave both
//! for the owner's next plain `git status`. So:
//! - a repository noted before a command starts has its `.git` guarded like
//!   the workspace's own ([`Nested::units`]);
//! - one that a command notes itself is taken out of the index when it ends.
//!   The repository stays as it is: it may be the owner's.
//!
//! ponytail: the index only. One that a command also commits comes back into
//! it with the owner's `git reset` or `git checkout`.

use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

#[path = "nested/index.rs"]
mod index;
#[cfg(any(windows, test))]
pub(super) use index::git;
use index::{index_of, noted, put_aside, take_out};

/// What the indexes noted before a command.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(super) struct Nested {
    /// The workspace's own repositories.
    tops: Vec<PathBuf>,
    /// Each noted folder, and where it really was.
    known: BTreeMap<PathBuf, PathBuf>,
    /// Those whose index the owner keeps in a way that isn't read here, a split
    /// one for example. ponytail: they are left alone.
    #[serde(default)]
    unread: BTreeSet<PathBuf>,
}

impl Nested {
    /// What is noted now under the `.git` folders among `protected`.
    pub fn now(protected: &[PathBuf]) -> Self {
        let tops: Vec<PathBuf> = (protected.iter())
            .filter(|p| p.file_name().is_some_and(|n| n == ".git"))
            .filter_map(|p| p.parent().map(Path::to_path_buf))
            .collect();
        let (mut known, mut seen, mut unread) = (BTreeMap::new(), BTreeSet::new(), BTreeSet::new());
        let mut todo = tops.clone();
        while let Some(repo) = todo.pop() {
            let Some(folders) = noted(&repo) else {
                unread.insert(repo);
                continue;
            };
            for folder in folders.into_iter().filter_map(|(_, folder)| folder) {
                let Ok(real) = folder.canonicalize() else {
                    continue;
                };
                if seen.insert(real.clone()) {
                    todo.push(folder.clone());
                }
                known.insert(folder, real);
            }
        }
        Self {
            tops,
            known,
            unread,
        }
    }

    /// Their `.git`, to be guarded with the rest.
    pub fn units(&self) -> Vec<PathBuf> {
        self.known.keys().map(|f| f.join(".git")).collect()
    }

    /// Takes the repositories noted since out of the index again. Call it when
    /// the command's tree is dead and the guarded paths are back. An index that
    /// can't be cleaned, or that a command left unreadable, is put aside whole:
    /// one entry with a broken name kept all of them in (blind test,
    /// 2026-12-29). Returns a notice for the model, empty when there were none.
    pub fn put_back(&self) -> String {
        let (mut taken, mut aside) = (Vec::new(), Vec::new());
        let (mut todo, mut seen) = (self.tops.clone(), BTreeSet::new());
        while let Some(repo) = todo.pop() {
            if self.unread.contains(&repo) {
                continue;
            }
            let Some(found) = self.new_in(&repo, &mut |known, real| {
                if seen.insert(real) {
                    todo.push(known);
                }
            }) else {
                aside.push(put_aside(&repo));
                continue;
            };
            if found.is_empty() {
                continue;
            }
            take_out(&repo, &found);
            match self.new_in(&repo, &mut |_, _| {}) {
                Some(left) if left.is_empty() => taken.extend(found.into_iter().map(|(_, at)| at)),
                _ => {
                    aside.push(put_aside(&repo));
                    // The last commit may hold it as well.
                    match self.new_in(&repo, &mut |_, _| {}) {
                        Some(left) if left.is_empty() => {}
                        Some(left) => take_out(&repo, &left),
                        None => {}
                    }
                    let clean = self.new_in(&repo, &mut |_, _| {});
                    if !clean.is_some_and(|left| left.is_empty()) {
                        let _ = index_of(&repo).map(fs::remove_file);
                    }
                }
            }
        }
        notice(&taken, &aside)
    }

    /// What `repo`'s index notes that it didn't before, each with a name for
    /// the notice. `known` gets the folders it did.
    fn new_in(
        &self,
        repo: &Path,
        known: &mut dyn FnMut(PathBuf, PathBuf),
    ) -> Option<Vec<(Vec<u8>, String)>> {
        let mut new = Vec::new();
        for (name, folder) in noted(repo)? {
            let Some(folder) = folder else {
                let shown = String::from_utf8_lossy(&name).into_owned();
                new.push((name, shown));
                continue;
            };
            if fs::symlink_metadata(folder.join(".git")).is_err() {
                continue; // Nothing there to go into.
            }
            match folder.canonicalize() {
                Ok(real) if self.known.get(&folder) == Some(&real) => known(folder, real),
                _ => new.push((name, folder.display().to_string())),
            }
        }
        Some(new)
    }
}

fn notice(taken: &[String], aside: &[String]) -> String {
    let mut out = String::new();
    if !taken.is_empty() {
        tracing::warn!(paths = ?taken, "sandbox: nested repositories taken out of the index");
        out += &format!(
            "\n[regent sandbox] a repository inside this one was added to git's index: {}. The \
             owner's git would start what its settings name, so the entry was taken out again. \
             The folder is as it was; only the owner can add it.\n",
            taken.join(", ")
        );
    }
    if !aside.is_empty() {
        tracing::error!(paths = ?aside, "sandbox: git's index was put aside");
        out += &format!(
            "\n[regent sandbox] git's index held something that couldn't be taken out, or could \
             not be read any more. It was put aside ({}), and the index is that of the last commit \
             now. All files are as they were: add them again.\n",
            aside.join("; ")
        );
    }
    out
}

#[cfg(test)]
#[path = "tests/nested.rs"]
mod tests;
