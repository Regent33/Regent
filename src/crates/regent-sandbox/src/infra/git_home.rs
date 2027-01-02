//! Where a project's repository lies when it isn't in the project: a linked
//! worktree and a submodule have a `.git` file that says so, and a folder of a
//! larger repository has nothing. A commit writes there, so the macOS and
//! Linux tiers open git's data in it, as in a `.git` of the project's own
//! (critics, 2027-01-02: every commit failed). The caller leaves out what the
//! policy denies.

use std::fs;
use std::path::{Path, PathBuf};

/// The git folder and the common folder of `root`, when they lie outside of it.
/// A `.git` file is only text, and a command may have written it: a folder
/// counts when it names `root` itself. So does the `.git` of a folder above,
/// but not that of the home, which is somebody's settings.
pub(super) fn git_folders(root: &Path) -> Vec<PathBuf> {
    let Ok(root) = root.canonicalize() else {
        return Vec::new();
    };
    let home = std::env::home_dir().and_then(|home| home.canonicalize().ok());
    let above = root
        .ancestors()
        .take_while(|dir| Some(*dir) != home.as_deref());
    for dir in above {
        let git = dir.join(".git");
        let Ok(meta) = fs::symlink_metadata(&git) else {
            continue;
        };
        let mut found = match meta.is_dir() {
            true => vec![git],
            false if meta.is_file() => named_by(dir, &git),
            false => Vec::new(),
        };
        found.retain(|git| !git.starts_with(&root));
        return found;
    }
    Vec::new()
}

/// What the `.git` file of `dir` leads to, if that leads back.
fn named_by(dir: &Path, file: &Path) -> Vec<PathBuf> {
    let text = |path: PathBuf| fs::read_to_string(path).unwrap_or_default();
    let leads = |from: &Path, to: &str| from.join(to.trim()).canonicalize().ok();
    let said = text(file.to_path_buf());
    let git = (said.strip_prefix("gitdir:")).and_then(|to| leads(dir, to));
    let Some(git) = git else {
        return Vec::new();
    };
    // A worktree: `<repository>/.git/worktrees/<name>`, with the way back in
    // its `gitdir`.
    let back = text(git.join("gitdir"));
    if !back.is_empty() && leads(&git, &back).as_deref() == Some(file) {
        let common = leads(&git, &text(git.join("commondir")));
        let common = common.filter(|common| git.parent() == Some(&*common.join("worktrees")));
        return common.map_or_else(Vec::new, |common| vec![git, common]);
    }
    // A submodule: `<repository>/.git/modules/<name>`, with it in its settings.
    let settings = text(git.join("config"));
    let back = settings.lines().find_map(|line| {
        let (name, value) = line.split_once('=')?;
        (name.trim() == "worktree").then(|| value.trim().trim_matches('"'))
    });
    match back.and_then(|back| leads(&git, back)).as_deref() == Some(dir) {
        true => vec![git],
        false => Vec::new(),
    }
}

#[cfg(test)]
#[path = "tests/git_home.rs"]
mod tests;
