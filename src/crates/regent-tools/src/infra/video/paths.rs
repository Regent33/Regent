//! Where a video tool writes: `artifacts/video/`, a name that is never taken,
//! and always through the session's path jail.

use crate::domain::entities::ToolContext;
use std::path::{Path, PathBuf};

/// A file name the model proposed, reduced to safe characters and without the
/// extension the format will add. `None` when nothing usable is left.
fn clean_stem(proposed: &str, ext: &str) -> Option<String> {
    let name = Path::new(proposed).file_name()?.to_str()?;
    let name = if ext.is_empty() {
        name
    } else {
        name.strip_suffix(&format!(".{ext}")).unwrap_or(name)
    };
    let stem: String = name
        .chars()
        .map(|c| {
            if c.is_alphanumeric() || " ._-".contains(c) {
                c
            } else {
                '_'
            }
        })
        .collect();
    let stem = stem.trim_matches(['.', ' ']).to_owned();
    (!stem.is_empty()).then_some(stem)
}

/// The first of `stem`, `stem-2`, `stem-3`... that does not exist in `dir`.
pub(super) fn unused_path(dir: &Path, stem: &str, ext: &str) -> PathBuf {
    let name = |n: u32| {
        let base = if n == 1 {
            stem.to_owned()
        } else {
            format!("{stem}-{n}")
        };
        if ext.is_empty() {
            base
        } else {
            format!("{base}.{ext}")
        }
    };
    (1..)
        .map(|n| dir.join(name(n)))
        .find(|p| !p.exists())
        .expect("an unused name exists")
}

/// The output path for a tool run: the proposed name (or `default_stem`) in
/// `artifacts/video`, made unique and checked against the jail. `ext` is empty
/// for a folder of png frames.
pub(super) fn output_path(
    ctx: &ToolContext,
    proposed: Option<&str>,
    default_stem: &str,
    ext: &str,
) -> Result<PathBuf, String> {
    let stem = proposed
        .and_then(|p| clean_stem(p, ext))
        .or_else(|| clean_stem(default_stem, ""))
        .unwrap_or_else(|| "video".to_owned());
    let root = ctx.artifacts_dir.clone().unwrap_or_else(|| ctx.cwd.clone());
    let path = unused_path(&root.join("video"), &stem, ext);
    let checked = ctx
        .resolve(&path.to_string_lossy())
        .map_err(|e| e.to_string())?;
    absolute(&checked)
}

/// An absolute path without Windows' verbatim prefix, which ffmpeg and the
/// browser do not all understand.
pub(crate) fn absolute(path: &Path) -> Result<PathBuf, String> {
    let abs = std::path::absolute(path).map_err(|e| e.to_string())?;
    let text = abs.to_string_lossy().into_owned();
    Ok(text.strip_prefix(r"\\?\").map_or(abs, PathBuf::from))
}
