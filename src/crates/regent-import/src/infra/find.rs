//! Finds the chat files. Folders are only listed; no file is opened here.

use super::places::Places;
use crate::domain::tool::Tool;
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

/// `sessions/2026/12/01/`, and one to spare.
const DEEPEST: usize = 4;

#[derive(Debug, Clone, PartialEq)]
pub struct Found {
    /// The tool's own id for the chat, from the file's name.
    pub id: String,
    pub path: PathBuf,
    pub bytes: u64,
    pub changed_at: f64,
}

/// Every chat file of `tool`, newest first. A folder that isn't there holds
/// none; one that can't be read hides only itself.
#[must_use]
pub fn find(places: &Places, tool: Tool) -> Vec<Found> {
    let mut found = Vec::new();
    for folder in places.of(tool) {
        let Ok(root) = folder.canonicalize() else {
            continue;
        };
        // Claude Code keeps a helper's own runs one folder further down.
        let deep = if tool == Tool::Codex { DEEPEST } else { 1 };
        walk(&root, &root, deep, &mut |path| {
            found.extend(id_of(tool, path).and_then(|id| describe(path, id)));
        });
    }
    found.sort_by(|a, b| b.changed_at.total_cmp(&a.changed_at));
    // A chat moved to the archive while we looked is still one chat.
    let mut seen = HashSet::new();
    found.retain(|f| seen.insert(f.id.clone()));
    found
}

fn walk(root: &Path, folder: &Path, deep: usize, visit: &mut dyn FnMut(&Path)) {
    for entry in fs::read_dir(folder).into_iter().flatten().flatten() {
        let Ok(kind) = entry.file_type() else {
            continue;
        };
        let mut path = entry.path();
        let mut is_dir = kind.is_dir();
        // A link (on Windows also a junction) may only lead to another place in
        // the same folder.
        if kind.is_symlink() {
            match path.canonicalize() {
                Ok(real) if real.starts_with(root) => path = real,
                _ => continue,
            }
            is_dir = path.is_dir();
        }
        if !is_dir {
            visit(&path);
        } else if deep > 0 {
            walk(root, &path, deep - 1, visit);
        }
    }
}

fn describe(path: &Path, id: String) -> Option<Found> {
    let meta = fs::metadata(path).ok().filter(fs::Metadata::is_file)?;
    let changed = meta.modified().ok()?.duration_since(UNIX_EPOCH).ok()?;
    Some(Found {
        id,
        path: path.to_path_buf(),
        bytes: meta.len(),
        changed_at: changed.as_secs_f64(),
    })
}

/// `None` for a file that isn't a chat by its name.
fn id_of(tool: Tool, path: &Path) -> Option<String> {
    let name = path.file_name()?.to_str()?.strip_suffix(".jsonl")?;
    match tool {
        Tool::ClaudeCode => (!name.starts_with("agent-")).then(|| name.to_owned()),
        // `rollout-2026-12-01T10-00-00-<id>`; the id is a UUID.
        Tool::Codex => {
            let rest = name.strip_prefix("rollout-")?;
            let id = rest.len().checked_sub(36).and_then(|at| rest.get(at..));
            Some(id.unwrap_or(rest).to_owned())
        }
    }
}

#[cfg(test)]
#[path = "tests/find.rs"]
mod tests;
