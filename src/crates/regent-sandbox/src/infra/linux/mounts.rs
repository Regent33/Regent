//! What one command's mounts are, read from the disk just before it starts
//! (a denied path made since the last command is hidden too), and what it
//! must not leave behind. Plain `std::fs`, so every OS tests it.

use super::argv::Mount;
use crate::domain::defaults::git_data;
use std::ffi::{OsStr, OsString};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

/// Protected paths a mount can't hold because nothing is there yet: a
/// command could make one (a `.vscode/tasks.json`, a hook folder,
/// `AGENTS.md`), so what appears there is moved away when it ends.
#[derive(Debug, Default)]
pub struct Watch {
    /// (writable root, a protected path missing at the start)
    missing: Vec<(PathBuf, PathBuf)>,
    /// (writable root, its `.git` folder, the names in it at the start)
    git: Vec<(PathBuf, PathBuf, Vec<OsString>)>,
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
pub fn plan(
    writable: &[PathBuf],
    denied: &[PathBuf],
    protected: &[PathBuf],
) -> (Vec<Mount>, Watch) {
    let mut mounts: Vec<Mount> = (writable.iter().filter(|w| w.is_dir()))
        .map(|w| Mount::Writable(w.clone()))
        .collect();
    for d in denied {
        match fs::metadata(d) {
            Ok(m) if m.is_dir() => mounts.push(Mount::HideDir(d.clone())),
            Ok(_) => mounts.push(Mount::HideFile(d.clone())),
            Err(_) => {}
        }
    }
    let mut watch = Watch::default();
    for p in protected {
        let root = p.parent().unwrap_or(p).to_path_buf();
        let Ok(meta) = fs::metadata(p) else {
            watch.missing.push((root, p.clone()));
            continue;
        };
        let names = (meta.is_dir() && p.file_name() == Some(OsStr::new(".git")))
            .then(|| names(p))
            .flatten();
        let Some(names) = names else {
            mounts.push(Mount::ReadOnly(p.clone()));
            continue;
        };
        mounts.push(Mount::Writable(p.clone()));
        let guarded = names.iter().filter(|n| !git_data(Path::new(n)));
        mounts.extend(guarded.map(|n| Mount::ReadOnly(p.join(n))));
        watch.git.push((root, p.clone(), names));
    }
    (mounts, watch)
}

fn names(dir: &Path) -> Option<Vec<OsString>> {
    let entries = fs::read_dir(dir).ok()?;
    Some(entries.flatten().map(|e| e.file_name()).collect())
}

impl Watch {
    /// Moves away what appeared at a protected path while the command ran
    /// (its tree is dead by now): anything at a path that was missing, and
    /// a new name in `.git` that isn't git's data. It goes to
    /// `$REGENT_HOME/sandbox/displaced/<stamp>`, or `.regent-displaced/<stamp>`
    /// in its writable root when it can't (another filesystem), never
    /// deleted: it may be the owner's own, made while the command ran.
    /// Returns the notice for the model, empty when nothing appeared.
    pub fn sweep(&self, regent_home: &Path) -> String {
        let missing = (self.missing.iter())
            .filter(|(_, p)| fs::symlink_metadata(p).is_ok())
            .cloned();
        let planted_git = self.git.iter().flat_map(|(root, git, before)| {
            let now = names(git).unwrap_or_default().into_iter();
            now.filter(|n| !before.contains(n) && !git_data(Path::new(n)))
                .map(|n| (root.clone(), git.join(n)))
        });
        let appeared: Vec<(PathBuf, PathBuf)> = missing.chain(planted_git).collect();
        if appeared.is_empty() {
            return String::new();
        }
        let stamp = (SystemTime::now().duration_since(UNIX_EPOCH))
            .map_or(0, |d| d.as_millis())
            .to_string();
        let (mut moved, mut failed) = (Vec::new(), Vec::new());
        for (i, (root, path)) in appeared.iter().enumerate() {
            let name = format!("{i}-{}", path.file_name().unwrap_or_default().display());
            let dirs = [
                regent_home.join("sandbox").join("displaced").join(&stamp),
                root.join(".regent-displaced").join(&stamp),
            ];
            let to = |dir: &PathBuf| {
                fs::create_dir_all(dir).and_then(|()| fs::rename(path, dir.join(&name)))
            };
            let list = if dirs.iter().any(|d| to(d).is_ok()) {
                &mut moved
            } else {
                &mut failed
            };
            list.push(path.display().to_string());
        }
        notice(&moved, &failed, &stamp)
    }
}

fn notice(moved: &[String], failed: &[String], stamp: &str) -> String {
    let said = |text: String| format!("\n[regent sandbox] {text}\n");
    let mut out = String::new();
    if !moved.is_empty() {
        tracing::warn!(paths = ?moved, "sandbox: planted protected paths moved away");
        out += &said(format!(
            "this command made paths that are not the sandbox's to make; they were moved \
             away: {}. They are in $REGENT_HOME/sandbox/displaced/{stamp} (or \
             .regent-displaced in the workspace).",
            moved.join(", ")
        ));
    }
    if !failed.is_empty() {
        tracing::error!(paths = ?failed, "sandbox: planted protected paths NOT moved away");
        out += &said(format!(
            "these protected paths could NOT be moved away: {}. Don't run git or open the \
             workspace in an editor until the owner has checked them.",
            failed.join("; ")
        ));
    }
    out
}

#[cfg(test)]
#[path = "tests/mounts.rs"]
mod tests;
