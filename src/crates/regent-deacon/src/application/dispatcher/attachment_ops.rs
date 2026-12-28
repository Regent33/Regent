//! Attachment staging: `attachment.put` writes a client-supplied file under
//! `$REGENT_HOME/attachments/<session_id>/<name>` so the next `prompt.submit`
//! can reference it by path (the agent's file tools then read it). Names are
//! sanitized against traversal and the decoded payload is capped, so a client
//! can never write outside the attachments root.

use super::Dispatcher;
use crate::domain::entities::{RpcRequest, err_response, ok_response};
use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use serde_json::json;
use std::path::{Path, PathBuf};

/// Hard cap on a single decoded attachment (20 MB).
pub(super) const MAX_ATTACHMENT_BYTES: usize = 20 * 1024 * 1024;

impl Dispatcher {
    /// `attachment.put` — stage `data_base64` as a file the next prompt can cite.
    /// Params: `{session_id, name, mime?, data_base64}` → `{path, bytes}`.
    pub(super) fn attachment_put(&self, req: RpcRequest) {
        let (Some(session_id), Some(name), Some(data_b64)) = (
            req.params.get("session_id").and_then(|v| v.as_str()),
            req.params.get("name").and_then(|v| v.as_str()),
            req.params.get("data_base64").and_then(|v| v.as_str()),
        ) else {
            self.send(err_response(
                req.id,
                -32602,
                "missing session_id, name, or data_base64",
            ));
            return;
        };
        // Only the folder MIME changes how the bytes are staged.
        // `name` and `session_id` both become path
        // components, so both are sanitized against traversal.
        let (Some(safe_session), Some(safe_name)) =
            (sanitize_component(session_id), sanitize_component(name))
        else {
            self.send(err_response(req.id, -32602, "invalid session_id or name"));
            return;
        };
        if data_b64.len() > MAX_ATTACHMENT_BYTES.div_ceil(3) * 4 {
            self.send(err_response(req.id, -32602, "attachment exceeds 20 MB"));
            return;
        }
        let bytes = match STANDARD.decode(data_b64) {
            Ok(b) => b,
            Err(_) => {
                self.send(err_response(
                    req.id,
                    -32602,
                    "data_base64 is not valid base64",
                ));
                return;
            }
        };
        if bytes.len() > MAX_ATTACHMENT_BYTES {
            self.send(err_response(
                req.id,
                -32602,
                format!("attachment exceeds {MAX_ATTACHMENT_BYTES}-byte limit"),
            ));
            return;
        }
        let dir = attachments_root().join(&safe_session);
        if let Err(error) = std::fs::create_dir_all(&dir) {
            self.send(err_response(req.id, -32000, error.to_string()));
            return;
        }
        if !attachment_within_root(&attachments_root(), &dir) {
            self.send(err_response(req.id, -32602, "invalid attachment directory"));
            return;
        }
        let folder = req.params.get("mime").and_then(|v| v.as_str()) == Some(FOLDER_MIME);
        let path = match stage(&dir, &safe_name, folder, &bytes) {
            Ok(path) => path,
            Err(error) => {
                self.send(err_response(req.id, -32000, error));
                return;
            }
        };
        self.send(ok_response(
            req.id,
            json!({ "path": path.display().to_string(), "bytes": bytes.len() }),
        ));
    }
}

/// Keep both copies and the original basename on a retry.
fn stage(dir: &Path, name: &str, folder: bool, bytes: &[u8]) -> Result<PathBuf, String> {
    use std::io::Write;
    let mut path = dir.join(name);
    let mut retry = None;
    if path.symlink_metadata().is_ok() {
        let fresh = dir.join(uuid::Uuid::new_v4().to_string());
        std::fs::create_dir(&fresh).map_err(|e| e.to_string())?;
        path = fresh.join(name);
        retry = Some(fresh);
    }
    let written = if folder {
        unpack_folder(&path, bytes).map(|_| ())
    } else {
        std::fs::File::create_new(&path)
            .and_then(|mut f| {
                let result = f.write_all(bytes);
                drop(f);
                if result.is_err() {
                    let _ = std::fs::remove_file(&path);
                }
                result
            })
            .map_err(|e| e.to_string())
    };
    if let Err(error) = written {
        if let Some(fresh) = retry {
            let _ = std::fs::remove_dir(fresh);
        }
        return Err(error);
    }
    Ok(path)
}

/// The `mime` the App sends for a folder: `data_base64` is then a bundle,
/// `{"files": [{"path": "src/a.php", "data_base64": "…"}]}`.
pub(super) const FOLDER_MIME: &str = "inode/directory";

#[path = "attachment_bundle.rs"]
mod bundle;
use bundle::unpack_folder;

/// The line a staged path adds to the turn. A folder says so, so the agent
/// lists it instead of trying to read it as one file.
pub(super) fn attachment_line(path: &str) -> String {
    let kind = if Path::new(path).is_dir() {
        "folder"
    } else {
        "file"
    };
    format!("\n\n[attached {kind}: {path}]")
}

/// `$REGENT_HOME/attachments` — the only root a staged file may live under.
pub(super) fn attachments_root() -> PathBuf {
    crate::application::http_serve::regent_home().join("attachments")
}

/// Clean one path component (an attachment name or session id) or reject it.
/// Refuses anything that could escape a single directory level: empty, `.`/`..`,
/// a path separator, a parent ref, a NUL, or a drive/ADS `:` — so the result is
/// always a plain file/dir name that stays inside its parent.
pub(super) fn sanitize_component(raw: &str) -> Option<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty()
        || trimmed == "."
        || trimmed == ".."
        || trimmed.contains('/')
        || trimmed.contains('\\')
        || trimmed.contains("..")
        || trimmed.contains(':')
        || trimmed.chars().any(char::is_control)
        || trimmed.ends_with('.')
    {
        return None;
    }
    Some(trimmed.to_owned())
}

/// True when `candidate` resolves to a real path inside `root`. Both are
/// canonicalized, so `..` segments and symlinks can't smuggle a path out of the
/// attachments area; a candidate that doesn't exist (never staged) is rejected.
pub(super) fn attachment_within_root(root: &Path, candidate: &Path) -> bool {
    match (root.canonicalize(), candidate.canonicalize()) {
        (Ok(root), Ok(cand)) => cand.starts_with(&root),
        _ => false,
    }
}

#[cfg(test)]
#[path = "tests/attachment_folder.rs"]
mod folder_tests;

#[cfg(test)]
mod tests {
    use super::{attachment_within_root, sanitize_component};

    #[test]
    fn sanitize_rejects_traversal_and_separators() {
        // Rejected: traversal, nesting, absolute/drive, dot names, empties.
        for bad in [
            "",
            "   ",
            ".",
            "..",
            "../x",
            "a/b",
            "a\\b",
            "..\\evil",
            "C:\\x",
            "x:stream",
            "foo/../bar",
            "a\0b",
        ] {
            assert!(sanitize_component(bad).is_none(), "should reject {bad:?}");
        }
        // Accepted: plain names (trimmed).
        assert_eq!(
            sanitize_component("report.pdf").as_deref(),
            Some("report.pdf")
        );
        assert_eq!(sanitize_component("  a.txt ").as_deref(), Some("a.txt"));
        assert_eq!(
            sanitize_component("photo 2026.png").as_deref(),
            Some("photo 2026.png")
        );
    }

    #[test]
    fn within_root_gates_by_real_location() {
        let root = tempfile::tempdir().unwrap();
        let inside = root.path().join("s1");
        std::fs::create_dir_all(&inside).unwrap();
        let file = inside.join("a.txt");
        std::fs::write(&file, b"hi").unwrap();
        assert!(attachment_within_root(root.path(), &file));

        // A sibling directory outside the root is rejected.
        let outside = tempfile::tempdir().unwrap();
        let other = outside.path().join("b.txt");
        std::fs::write(&other, b"no").unwrap();
        assert!(!attachment_within_root(root.path(), &other));

        // A non-existent path can't be proven inside → rejected.
        assert!(!attachment_within_root(
            root.path(),
            &inside.join("ghost.txt")
        ));
    }
}
