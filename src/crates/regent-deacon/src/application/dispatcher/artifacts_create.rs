//! Regent Create projects in the Artifacts window. They live in
//! `artifacts/create/<slug>/` (a chat platform's in `artifacts/chat/create/`),
//! one level deeper than every other artifact, so each is listed as its own
//! group named `create/<slug>` instead of one "create" folder that would look
//! empty.

use super::artifacts_ops::{dir_mtime, list_files};
use serde_json::{Value, json};
use std::path::Path;

/// The folder under an artifacts area that holds the projects.
pub(super) const CREATE_DIR: &str = "create";

/// Removes the folder `abs` (resolved) under the artifacts root `given` only
/// when it is one whole run (a direct child of the root or of `chat/`) or one
/// whole Create project. Judged by where it resolves, never by its words:
/// `create/..`, `.` and "" all resolve to the root itself. A project goes
/// under its hold, its store spelled as every writer spells it, so it never
/// races a write that would make the folder again (critic M4).
pub(super) fn delete_folder(given: &Path, abs: &Path) -> Result<(), String> {
    let root = given.canonicalize().map_err(|error| error.to_string())?;
    let chat_name = regent_tools::CHAT_ARTIFACTS;
    let chat = root.join(chat_name);
    let (store, chat_store) = (root.join(CREATE_DIR), chat.join(CREATE_DIR));
    let parent = abs.parent();
    let run = match parent {
        Some(p) if p == root => abs != store && abs != chat,
        Some(p) if p == chat => abs != chat_store,
        _ => false,
    };
    if run {
        return std::fs::remove_dir_all(abs).map_err(|error| error.to_string());
    }
    let held_store = match parent {
        Some(p) if p == store => given.join(CREATE_DIR),
        Some(p) if p == chat_store => given.join(chat_name).join(CREATE_DIR),
        _ => return Err("only one whole artifact folder or project can be removed".to_owned()),
    };
    let name = abs
        .file_name()
        .and_then(|n| n.to_str())
        .ok_or("not a project folder")?;
    regent_media::application::project::delete(&held_store, name).map_err(|e| e.to_string())
}

/// The files directly in `dir`, each named `<prefix><file>`.
fn files_in(dir: &Path, rel: &str, prefix: &str) -> Vec<Value> {
    let mut files = list_files(dir, rel).as_array().cloned().unwrap_or_default();
    for file in &mut files {
        file["name"] = json!(format!("{prefix}{}", file["name"].as_str().unwrap_or("")));
    }
    files
}

/// One `(created_at, group)` per project in `base` (a store), named
/// `<store_rel>/<slug>`, each with its page, poster and exports (exports are
/// named `exports/<file>`, a PNG export's screens `exports/<folder>/<file>`).
/// A folder with no `composition.json` is not a project (critic M9).
pub(super) fn create_groups(base: &Path, store_rel: &str) -> Vec<(f64, Value)> {
    let Ok(entries) = std::fs::read_dir(base) else {
        return Vec::new();
    };
    entries
        .flatten()
        .filter(|e| e.path().join("composition.json").is_file())
        .filter_map(|e| {
            let slug = e.file_name().to_str()?.to_owned();
            if slug.starts_with('.') {
                return None;
            }
            let dir = e.path();
            let rel = format!("{store_rel}/{slug}");
            let mut files = files_in(&dir, &rel, "");
            let exports = dir.join("exports");
            files.extend(files_in(&exports, &format!("{rel}/exports"), "exports/"));
            for folder in std::fs::read_dir(&exports).into_iter().flatten().flatten() {
                let Some(name) = folder.file_name().to_str().map(str::to_owned) else {
                    continue;
                };
                if folder.path().is_dir() && !name.starts_with('.') {
                    let inner = format!("{rel}/exports/{name}");
                    files.extend(files_in(
                        &folder.path(),
                        &inner,
                        &format!("exports/{name}/"),
                    ));
                }
            }
            let created_at = dir_mtime(&dir.join("composition.json")).max(dir_mtime(&dir));
            Some((
                created_at,
                json!({"name": rel, "created_at": created_at, "files": files}),
            ))
        })
        .collect()
}

#[cfg(test)]
#[path = "artifacts_create_tests.rs"]
mod tests;
