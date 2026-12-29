//! Path helpers shared by the renderer, the exports and the network guard.

use std::path::PathBuf;

/// `p` without Windows' `\\?\` long-path prefix, which `canonicalize` adds and
/// which ffmpeg, the browser and `starts_with` comparisons do not expect.
pub(crate) fn plain(p: PathBuf) -> PathBuf {
    let text = p.to_string_lossy();
    match text.strip_prefix(r"\\?\") {
        Some(rest) => PathBuf::from(rest),
        None => p,
    }
}
