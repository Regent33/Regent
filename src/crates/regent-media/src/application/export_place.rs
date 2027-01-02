//! Where a Create export lands, and how (critic I2, M9). Every export is
//! written through a file of its own beside its final name and given that name
//! only when finished, so two exports at once never share a file, and one that
//! finds its name taken becomes `name-2`. A project deleted while it exports
//! gets nothing back and no empty folder resurrects it.

use super::output::Partial;
use crate::domain::error::MediaError;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

pub(super) const STILLS: &str = "stills.jpg";

/// `name.ext`, or `name-2.ext`... when taken now: a video's target, which a
/// render refuses if it exists. A clash later still ends as `-2` (`keep`).
pub(super) fn unused(dir: &Path, stem: &str, ext: &str) -> PathBuf {
    (1..)
        .map(|n| match n {
            1 => dir.join(format!("{stem}.{ext}")),
            n => dir.join(format!("{stem}-{n}.{ext}")),
        })
        .find(|p| !p.exists())
        .expect("a free name exists")
}

fn gone(project: &Path) -> bool {
    !project.join("composition.json").is_file()
}

fn deleted() -> MediaError {
    MediaError::Invalid("the project was deleted while it exported; nothing was saved".into())
}

/// The project's `exports/` folder, made if need be, but never inside a
/// project deleted meanwhile (critic M9): `create_dir`, not `create_dir_all`.
pub(super) fn exports_dir(project: &Path) -> Result<PathBuf, MediaError> {
    let out = project.join("exports");
    match std::fs::create_dir(&out) {
        Ok(()) => Ok(out),
        Err(e) if e.kind() == ErrorKind::AlreadyExists => Ok(out),
        Err(_) if gone(project) => Err(deleted()),
        Err(e) => Err(e.into()),
    }
}

/// `file`, now at its final name, unless the project was deleted meanwhile:
/// then it goes, with the folders its export made, so no ghost is left.
pub(super) fn placed(project: &Path, file: PathBuf) -> Result<PathBuf, MediaError> {
    if !gone(project) {
        return Ok(file);
    }
    let _ = std::fs::remove_file(&file).or_else(|_| std::fs::remove_dir_all(&file));
    let _ = std::fs::remove_dir(project.join("exports"));
    let _ = std::fs::remove_dir(project);
    Err(deleted())
}

/// Gives a finished run its real name, or `name-2`... when another export
/// took it meanwhile (critic I2), unless the project was deleted (M9).
pub(super) fn finish(project: &Path, partial: Partial) -> Result<PathBuf, MediaError> {
    let kept = partial
        .keep()
        .map_err(|e| if gone(project) { deleted() } else { e })?;
    placed(project, kept)
}

/// Writes `bytes` as `exports/<name>` through a file of its own, so two
/// exports at once never share one.
pub(super) fn save(project: &Path, name: &str, bytes: &[u8]) -> Result<PathBuf, MediaError> {
    let partial = Partial::beside(&exports_dir(project)?.join(name));
    std::fs::write(partial.path(), bytes)?;
    finish(project, partial)
}

/// Writes the project's `poster.png` through a file of its own and puts it in
/// place whole. It is the one current poster, not an export, so it replaces
/// the last one rather than becoming `poster-2.png`.
pub(super) fn save_poster(project: &Path, png: &[u8]) -> Result<PathBuf, MediaError> {
    let partial = Partial::beside(&project.join("poster.png"));
    std::fs::write(partial.path(), png)?;
    partial.replace()
}

/// The moments the last write's check looked at, as one picture beside the
/// poster; gone again when a write makes none (a mockup).
pub(super) fn save_stills(
    project: &Path,
    jpeg: Option<&[u8]>,
) -> Result<Option<PathBuf>, MediaError> {
    let file = project.join(STILLS);
    let Some(jpeg) = jpeg else {
        let _ = std::fs::remove_file(file);
        return Ok(None);
    };
    let partial = Partial::beside(&file);
    std::fs::write(partial.path(), jpeg)?;
    partial.replace().map(Some)
}
