//! Chat path links. The webview links a path the model mentioned only after
//! `stat_chat_paths` confirms it exists, and every Ctrl+click goes through
//! `open_chat_path`, which never launches a program: executables and scripts,
//! folders, and Regent's own sealed files (keys, `.env`, state) are revealed
//! in their folder, never opened. The rule lives here, not in the webview, so
//! nothing a page renders can talk the shell into running a file.

use serde::Serialize;
use std::path::{Component, Path, PathBuf};
use tauri::AppHandle;
use tauri_plugin_opener::OpenerExt;

const MAX_PATHS: usize = 64;
const MAX_LEN: usize = 1024;

mod safety;

#[cfg(test)]
use safety::listed;
use safety::{runs, sealed};

#[derive(Debug, Serialize, PartialEq, Eq)]
pub struct PathHit {
    /// Absolute and lexically normalized — what the link shows and opens.
    pub path: String,
    pub dir: bool,
    /// Ctrl+click opens it with its default app; false = reveal only.
    pub opens: bool,
}

/// Which of `paths` exist. `base` (the session's workspace) resolves relative
/// ones; `~` is the user's home. A missing or refused path is `None`.
#[tauri::command]
pub async fn stat_chat_paths(paths: Vec<String>, base: Option<String>) -> Vec<Option<PathHit>> {
    let home = user_home();
    paths
        .iter()
        .take(MAX_PATHS)
        .map(|raw| hit(&resolve(raw, base.as_deref(), home.as_deref())?))
        .collect()
}

/// Open `path` with its default app when that is safe, and reveal it in the
/// OS file manager when `reveal` (the webview passes false when its own
/// explorer shows the file). Returns whether it opened.
#[tauri::command]
pub async fn open_chat_path(app: AppHandle, path: String, reveal: bool) -> Result<bool, String> {
    let resolved = resolve(&path, None, None).ok_or("not a local absolute path")?;
    let found = hit(&resolved).ok_or("that file no longer exists")?;
    let opener = app.opener();
    if found.opens {
        opener
            .open_path(found.path.clone(), None::<&str>)
            .map_err(|e| e.to_string())?;
    }
    if reveal {
        opener
            .reveal_item_in_dir(&resolved)
            .map_err(|e| e.to_string())?;
    }
    Ok(found.opens)
}

/// `raw` as an absolute local path, or `None`. Network and device paths are
/// refused before anything touches them: a stat on `\\host\share` would
/// authenticate to that host and hand it the user's NTLM hash. The finished path
/// is what counts: in `~/\\host\share` the second half replaces the home folder.
pub(crate) fn resolve(raw: &str, base: Option<&str>, home: Option<&Path>) -> Option<PathBuf> {
    let raw = unverbatim(raw.trim());
    if raw.is_empty() || raw.len() > MAX_LEN || raw.contains(['\0', '\n', '\r']) {
        return None;
    }
    let path = if let Some(rest) = raw.strip_prefix("~/").or_else(|| raw.strip_prefix("~\\")) {
        home?.join(rest)
    } else if Path::new(raw).is_absolute() {
        PathBuf::from(raw)
    } else if Path::new(raw).has_root()
        || matches!(
            Path::new(raw).components().next(),
            Some(Component::Prefix(_))
        )
    {
        return None; // `\x` or `C:x`: relative to a drive, not to the workspace
    } else {
        let base = Path::new(unverbatim(base?));
        if !base.is_absolute() {
            return None;
        }
        base.join(raw)
    };
    let finished = normalize(&path);
    let theirs = |p: &Path| on_another_computer(&p.to_string_lossy());
    (!theirs(&path) && !theirs(&finished)).then_some(finished)
}

/// `regent_kernel::paths::on_another_computer`, whose words say why. This crate
/// stands apart from the engine's, so a test holds the two together.
fn on_another_computer(path: &str) -> bool {
    let path = path.replace('/', r"\");
    // `\??\` is how Windows itself writes `\\?\`, and it is taken as it is.
    let bare = path
        .strip_prefix(r"\\?\")
        .or_else(|| path.strip_prefix(r"\??\"));
    match bare.map(str::as_bytes) {
        Some(d) => !(d.len() >= 2 && d[0].is_ascii_alphabetic() && d[1] == b':'),
        None => path.starts_with(r"\\"),
    }
}

/// `\\?\C:\x` → `C:\x`; a verbatim UNC path stays as it is (and is refused).
fn unverbatim(p: &str) -> &str {
    match p.strip_prefix(r"\\?\") {
        Some(rest) if !rest.starts_with("UNC\\") => rest,
        _ => p,
    }
}

fn normalize(path: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for part in path.components() {
        match part {
            Component::CurDir => {}
            Component::ParentDir => {
                out.pop();
            }
            other => out.push(other),
        }
    }
    out
}

/// What a resolved path is, or `None` when it is not a file or folder (a
/// device name such as `NUL`, a broken link, nothing at all).
pub(crate) fn hit(path: &Path) -> Option<PathHit> {
    let meta = std::fs::metadata(path).ok()?;
    if !meta.is_file() && !meta.is_dir() {
        return None;
    }
    let real = std::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    let dir = meta.is_dir();
    let opens =
        !dir && !runs(path, &meta) && !runs(&real, &meta) && !sealed(&real) && !sealed(path);
    Some(PathHit {
        path: path.to_string_lossy().into_owned(),
        dir,
        opens,
    })
}

fn user_home() -> Option<PathBuf> {
    std::env::var_os("USERPROFILE")
        .or_else(|| std::env::var_os("HOME"))
        .map(PathBuf::from)
}

#[cfg(test)]
#[path = "tests/chat_paths.rs"]
mod tests;
