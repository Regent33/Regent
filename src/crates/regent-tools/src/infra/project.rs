//! What a project says to whoever works in it: its rules. `AGENTS.md` is the
//! name most agents know, `CLAUDE.md` stands in for it where there is none, and
//! `REGENT.md` is for Regent alone and has the last word. It may lie in the
//! project's `.regent` folder too.

use crate::domain::entities::ToolContext;
use crate::infra::search::Here;
use std::path::{Path, PathBuf};

pub mod commands;

/// For every agent, the first that is there: a second one mostly says the same.
const SHARED: [&str; 2] = ["AGENTS.md", "CLAUDE.md"];
/// For Regent.
const OWN: [&str; 2] = ["REGENT.md", ".regent/REGENT.md"];
/// So many at once at most, the nearest ones.
const MOST: usize = 6;

/// The rules that lie in `dir` itself, the one with the last word last.
fn in_folder(dir: &Path) -> impl Iterator<Item = PathBuf> {
    let first = |names: [&str; 2]| {
        names
            .map(|name| dir.join(name))
            .into_iter()
            .find(|at| at.is_file())
    };
    [first(SHARED), first(OWN)].into_iter().flatten()
}

/// The top folder of the project `dir` lies in: the repository's, or `dir`.
#[must_use]
pub fn top_of(dir: &Path) -> &Path {
    let repository = |at: &&Path| at.join(".git").exists();
    dir.ancestors().find(repository).unwrap_or(dir)
}

/// How the project `dir` lies in is named in the memory: its top folder, always
/// spelled the same. A second worktree of a repository is the same project.
#[must_use]
pub fn name_of(dir: &Path) -> String {
    let dir = dir.canonicalize().unwrap_or_else(|_| dir.to_path_buf());
    let top = top_of(&dir);
    // `gitdir: <repository>/.git/worktrees/<name>`
    let link = std::fs::read_to_string(top.join(".git")).unwrap_or_default();
    let home = link
        .trim()
        .strip_prefix("gitdir:")
        .map(|at| PathBuf::from(at.trim()));
    let home = home.filter(|at| {
        at.parent()
            .is_some_and(|dir| dir.ends_with(".git/worktrees"))
    });
    let top = home
        .as_deref()
        .and_then(|at| at.ancestors().nth(3))
        .unwrap_or(top);
    let name = top.to_string_lossy().replace('\\', "/");
    let name = name.trim_start_matches("//?/");
    // Windows doesn't tell `C:/Shop` from `c:/shop`.
    if cfg!(windows) {
        name.to_lowercase()
    } else {
        name.to_owned()
    }
}

/// The rules for work in `dir`, from the project's top folder down.
#[must_use]
pub fn rules_for(dir: &Path) -> Vec<PathBuf> {
    let top = top_of(dir);
    let mut way: Vec<&Path> = dir
        .ancestors()
        .take_while(|at| at.starts_with(top))
        .collect();
    way.reverse();
    let mut all: Vec<PathBuf> = way.into_iter().flat_map(in_folder).collect();
    all.drain(..all.len().saturating_sub(MOST));
    all
}

/// The rules of the folders between the session's own and `file` that it hasn't
/// been told of yet, as words for the answer about `file`. Once each: what was
/// said stays in the conversation.
pub(crate) fn rules_on_the_way(file: &Path, ctx: &ToolContext) -> Option<String> {
    let here = Here::of(ctx);
    let folders = file.ancestors().skip(1);
    let below = folders.take_while(|dir| dir.starts_with(&ctx.cwd) && **dir != *ctx.cwd);
    let found = below.flat_map(in_folder).filter(|at| at != file);
    let new: Vec<String> = found
        .filter(|at| ctx.first_time(at))
        .map(|at| here.shown(&at))
        .collect();
    (!new.is_empty()).then(|| {
        let names = new.join(", ");
        format!("This folder has rules of its own: read {names} before you change anything in it.")
    })
}

#[cfg(test)]
#[path = "tests/project.rs"]
mod tests;
