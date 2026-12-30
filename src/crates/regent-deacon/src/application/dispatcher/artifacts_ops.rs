//! Artifacts viewer (M10): listing, fetch, and delete of files under
//! `$REGENT_HOME/artifacts/<slug>/…` for the desktop Artifacts window. The
//! webview has no filesystem access, so `artifacts.get` inlines small text and
//! images (base64 data URI) and otherwise returns an absolute path the UI opens
//! externally. `artifacts.delete` removes either one file, one whole
//! top-level run (slug folder) or one whole Create project the user picked —
//! never a traversal target, never the root, never a folder inside a run. All
//! three are gated by the same canonicalized within-root check as
//! `attachment.put`.

use super::Dispatcher;
pub(super) use super::artifacts_mime::{classify_kind, guess_mime};
use super::attachment_ops::attachment_within_root;
use crate::domain::entities::{RpcRequest, err_response, ok_response};
use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

/// Inline text only up to this size (256 KB); larger files are opened externally.
const MAX_TEXT_BYTES: u64 = 256 * 1024;
/// Inline image bytes only up to this size (5 MB) as a base64 data URI.
const MAX_IMAGE_BYTES: u64 = 5 * 1024 * 1024;

impl Dispatcher {
    /// `artifacts.list {}` → one object per slug dir under the artifacts root,
    /// newest first, each carrying its files' name/rel/bytes/kind. A missing or
    /// empty root is `[]`, never an error.
    pub(super) fn artifacts_list(&self, req: RpcRequest) {
        self.send(ok_response(req.id, list_artifacts(&artifacts_root())));
    }

    /// `artifacts.get { path }` — resolve `<slug>/<file>` (a `rel` from list)
    /// under the artifacts root and return its mime/kind plus inlined text or
    /// image bytes when small enough. Anything escaping the root is -32602.
    pub(super) fn artifacts_get(&self, req: RpcRequest) {
        let Some(rel) = req.params.get("path").and_then(|v| v.as_str()) else {
            self.send(err_response(req.id, -32602, "missing path"));
            return;
        };
        match get_artifact(&artifacts_root(), rel) {
            Ok(value) => self.send(ok_response(req.id, value)),
            Err(message) => self.send(err_response(req.id, -32602, message)),
        }
    }

    /// `artifacts.delete { path }` — permanently remove one file (a `rel`
    /// from list) or one whole top-level run (a `slug` from list) under the
    /// artifacts root. A path that escapes the root, doesn't exist, or names
    /// a directory nested inside a slug is -32602.
    pub(super) fn artifacts_delete(&self, req: RpcRequest) {
        let Some(rel) = req.params.get("path").and_then(|v| v.as_str()) else {
            self.send(err_response(req.id, -32602, "missing path"));
            return;
        };
        match delete_artifact(&artifacts_root(), rel) {
            Ok(()) => self.send(ok_response(req.id, json!({"deleted": rel}))),
            Err(message) => self.send(err_response(req.id, -32602, message)),
        }
    }
}

/// `$REGENT_HOME/artifacts` — the only root artifacts are read from.
pub(super) fn artifacts_root() -> PathBuf {
    crate::application::http_serve::regent_home().join("artifacts")
}

/// Build the `artifacts.list` array: one entry per slug directory, newest
/// first (by mtime). Dotfiles are skipped; an unreadable root yields `[]`.
///
/// A file sitting loose at the root gets an entry of its own. They used to be
/// skipped outright, so anything not in a folder was invisible in the app and
/// could only be found in Explorer — which is exactly what happened to every
/// PDF written before documents were grouped per session.
pub(super) fn list_artifacts(root: &Path) -> Value {
    let mut slugs = groups(root, "");
    slugs.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));
    Value::Array(slugs.into_iter().map(|(_, value)| value).collect())
}

/// One group per folder (or loose file) in `dir`, named `<prefix><name>`.
/// The Create store lists one group per project, and the chat platforms'
/// area (`chat/`, critic I1) lists its own runs and projects the same way.
fn groups(dir: &Path, prefix: &str) -> Vec<(f64, Value)> {
    use super::artifacts_create::{CREATE_DIR, create_groups};
    let Ok(entries) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut slugs: Vec<(f64, Value)> = Vec::new();
    for entry in entries.flatten() {
        let path = entry.path();
        let Some(name) = file_name_str(&path) else {
            continue;
        };
        if name.starts_with('.') {
            continue;
        }
        let (rel, created_at) = (format!("{prefix}{name}"), dir_mtime(&path));
        if path.is_file() {
            // Its own entry, named after the file — no invented group label,
            // and `rel` is the plain path, which `artifacts.get`/`delete`
            // already resolve.
            let bytes = std::fs::metadata(&path).map(|m| m.len()).unwrap_or(0);
            let file = json!({"name": name, "rel": rel, "bytes": bytes, "kind": classify_kind(&name), "changed_at": created_at});
            slugs.push((
                created_at,
                json!({"name": rel, "created_at": created_at, "files": [file]}),
            ));
        } else if path.is_dir() && name == CREATE_DIR {
            slugs.extend(create_groups(&path, &rel));
        } else if path.is_dir() && prefix.is_empty() && name == regent_tools::CHAT_ARTIFACTS {
            slugs.extend(groups(&path, &format!("{rel}/")));
        } else if path.is_dir() {
            let files = list_files(&path, &rel);
            slugs.push((
                created_at,
                json!({"name": rel, "created_at": created_at, "files": files}),
            ));
        }
    }
    slugs
}

/// Files directly inside one slug dir (dotfiles and subdirs skipped), each as
/// `{name, rel, bytes, kind, changed_at}`, sorted by name for a stable order.
pub(super) fn list_files(dir: &Path, slug: &str) -> Value {
    let mut files: Vec<Value> = Vec::new();
    let Ok(entries) = std::fs::read_dir(dir) else {
        return Value::Array(files);
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let Some(name) = file_name_str(&path) else {
            continue;
        };
        if name.starts_with('.') || !path.is_file() {
            continue;
        }
        let bytes = std::fs::metadata(&path).map(|m| m.len()).unwrap_or(0);
        files.push(json!({
            "name": name,
            "rel": format!("{slug}/{name}"),
            "bytes": bytes,
            "kind": classify_kind(&name),
            "changed_at": dir_mtime(&path),
        }));
    }
    files.sort_by(|a, b| a["name"].as_str().cmp(&b["name"].as_str()));
    Value::Array(files)
}

/// Resolve `rel` under `root` (traversal-safe) and build the `artifacts.get`
/// result, inlining small text (`text`) or images (`data_base64`). Returns an
/// error message (mapped to -32602) for a path that escapes the root or is gone.
pub(super) fn get_artifact(root: &Path, rel: &str) -> Result<Value, String> {
    let candidate = root.join(rel);
    if !attachment_within_root(root, &candidate) {
        return Err("path escapes the artifacts root".to_owned());
    }
    let abs = candidate
        .canonicalize()
        .map_err(|error| error.to_string())?;
    let mut kind = classify_kind(rel);
    let mut out = json!({
        "path": rel,
        "abs": abs.display().to_string(),
        "mime": guess_mime(rel),
        "kind": kind,
    });
    let len = std::fs::metadata(&abs).map(|m| m.len()).unwrap_or(u64::MAX);
    // Any other small file is text when its bytes say so (no NUL, valid
    // UTF-8): .php, .java, .sql, Dockerfile… An extension list missed them.
    if kind == "other"
        && len <= MAX_TEXT_BYTES
        && let Ok(bytes) = std::fs::read(&abs)
        && !bytes.contains(&0)
        && let Ok(text) = String::from_utf8(bytes)
    {
        kind = "text";
        out["kind"] = json!(kind);
        out["mime"] = json!("text/plain");
        out["text"] = Value::String(text);
    } else if kind == "text" && len <= MAX_TEXT_BYTES {
        if let Ok(bytes) = std::fs::read(&abs) {
            out["text"] = Value::String(String::from_utf8_lossy(&bytes).into_owned());
        }
    } else if kind == "image"
        && len <= MAX_IMAGE_BYTES
        && let Ok(bytes) = std::fs::read(&abs)
    {
        out["data_base64"] = Value::String(STANDARD.encode(bytes));
    }
    Ok(out)
}

/// Resolve `rel` under `root` (traversal-safe) and remove it: a file is
/// removed on its own, and a folder only when it is one whole run (a direct
/// child of the root or of `chat/`) or one whole Create project (a direct
/// child of `create/` or `chat/create/`). The caller never gets to widen this
/// into an arbitrary recursive delete, only "one file" or "one whole run".
pub(super) fn delete_artifact(root: &Path, rel: &str) -> Result<(), String> {
    let candidate = root.join(rel);
    if !attachment_within_root(root, &candidate) {
        return Err("path escapes the artifacts root".to_owned());
    }
    let abs = candidate
        .canonicalize()
        .map_err(|error| error.to_string())?;
    if abs.is_dir() {
        return super::artifacts_create::delete_folder(root, &abs);
    }
    if !abs.is_file() {
        return Err("not a file".to_owned());
    }
    std::fs::remove_file(&abs).map_err(|error| error.to_string())
}

/// The final path component as an owned `String`, or `None` if not valid UTF-8.
fn file_name_str(path: &Path) -> Option<String> {
    path.file_name().and_then(|n| n.to_str()).map(str::to_owned)
}

/// Mtime of a folder or file as f64 epoch seconds (0.0 when unavailable).
pub(super) fn dir_mtime(path: &Path) -> f64 {
    std::fs::metadata(path)
        .and_then(|m| m.modified())
        .ok()
        .and_then(|time| time.duration_since(UNIX_EPOCH).ok())
        .map(|d| d.as_secs_f64())
        .unwrap_or(0.0)
}

#[cfg(test)]
#[path = "artifacts_ops_tests.rs"]
mod tests;
