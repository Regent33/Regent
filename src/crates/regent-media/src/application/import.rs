//! Files brought into a project by path (`create_project` `from`): Rust copies
//! them, the model never carries the bytes. Every video becomes an all-intra
//! proxy at the composition's frame rate (`import_proxy.rs`), so each frame
//! decodes on its own and a seek lands on exactly that frame; variable-rate
//! phone footage, HEVC and ProRes come out as constant-rate H.264 (VP9 for a
//! clip kept transparent). Pictures, sound and anything else are copied as
//! they are. A file sent again unchanged is not brought in again
//! (`import_reuse.rs`).

use super::import_proxy::{proxy, proxy_fps};
use super::import_reuse::{key, load, unchanged};
use super::output::slot;
use super::project::check_asset_path;
use super::project_disk::room_left;
use crate::domain::composition::Composition;
use crate::domain::error::MediaError;
use serde::Serialize;
use std::path::{Path, PathBuf};

/// One file brought in by path may be at most 2 GB.
pub const MAX_FROM_BYTES: u64 = 2 * 1024 * 1024 * 1024;
const VIDEO: [&str; 15] = [
    "mp4", "m4v", "mov", "webm", "mkv", "avi", "mpg", "mpeg", "ts", "mts", "m2ts", "wmv", "flv",
    "3gp", "ogv",
];

/// A file ready to move into the project at `path`. `codec` is `copy` for a
/// file kept as it is; a proxy reports what ffprobe read back from it.
#[derive(Debug, Clone, Serialize)]
pub struct Imported {
    pub path: String,
    /// Where it waits, in the scratch folder.
    #[serde(skip)]
    pub file: PathBuf,
    pub codec: String,
    pub fps: f64,
    pub frames: u64,
    pub has_audio: bool,
    /// Where it came from (hashed), so the same file sent again is kept.
    #[serde(skip)]
    pub source: Option<String>,
}

fn invalid(m: String) -> MediaError {
    MediaError::Invalid(m)
}

pub(super) fn ext_of(path: &Path) -> String {
    path.extension()
        .and_then(|e| e.to_str())
        .unwrap_or_default()
        .to_ascii_lowercase()
}

/// Brings each `(asset path, source file)` into `scratch` (a folder on the
/// store's disk, so the write can move them by a rename). Every path and size
/// is checked before any work starts. `project` is the folder of the project
/// an edit writes to: an asset already made from the same, unchanged file is
/// skipped (it stays), and the rest must fit the room the project has left.
/// `untrusted` (a chat-platform session) encodes in the one slot such
/// sessions share.
pub async fn import_assets(
    list: &[(String, PathBuf)],
    comp: &Composition,
    scratch: &Path,
    untrusted: bool,
    project: Option<&Path>,
) -> Result<Vec<Imported>, MediaError> {
    let kept = project.map(load).unwrap_or_default();
    let mut todo = Vec::new();
    for (path, src) in list {
        check_asset_path(path)?;
        let meta = std::fs::metadata(src)
            .ok()
            .filter(std::fs::Metadata::is_file)
            .ok_or_else(|| invalid(format!("{} is not a file that can be read", src.display())))?;
        if meta.len() > MAX_FROM_BYTES {
            return Err(invalid(format!(
                "{} is {:.1} GB; a file brought in by path may be at most 2 GB. Trim it first \
                 (edit_video), then bring the shorter file in.",
                src.display(),
                meta.len() as f64 / (1u64 << 30) as f64
            )));
        }
        let video = VIDEO.contains(&ext_of(src).as_str());
        let how = match video {
            // A mockup's proxy takes the clip's own rate, read when it is made.
            true => format!(
                "{} {}x{} {path}",
                proxy_fps(comp, 0.0),
                comp.width,
                comp.height
            ),
            false => "copy".to_owned(),
        };
        let source = key(src, &meta, &how);
        if !project.is_some_and(|dir| unchanged(dir, &kept, path, &source)) {
            todo.push((path, src, video, meta.len(), source));
        }
    }
    let mut room = room_left(project);
    let total: u64 = todo.iter().map(|t| t.3).sum();
    if total > room {
        return Err(invalid(format!(
            "these files total {} MB and this project has {} MB left of the 4 GB one project may \
             use. Bring in fewer or shorter files, or start a new project.",
            total >> 20,
            room >> 20
        )));
    }
    let mut out = Vec::new();
    for (i, (path, src, video, _, source)) in todo.into_iter().enumerate() {
        let to = scratch.join(format!("{i}.{}", ext_of(Path::new(path))));
        let mut made = if video {
            let _slot = slot(untrusted).await?;
            proxy(path, src, comp, &to, room).await?
        } else {
            tokio::fs::copy(src, &to).await?;
            Imported {
                path: path.clone(),
                file: to.clone(),
                codec: "copy".into(),
                fps: 0.0,
                frames: 0,
                has_audio: false,
                source: None,
            }
        };
        room = room.saturating_sub(std::fs::metadata(&to).map_or(0, |m| m.len()));
        made.source = Some(source);
        out.push(made);
    }
    Ok(out)
}

#[cfg(test)]
#[path = "tests/import_formats.rs"]
mod formats_tests;
#[cfg(test)]
#[path = "tests/import_room.rs"]
mod room_tests;
#[cfg(test)]
#[path = "tests/import.rs"]
mod tests;
