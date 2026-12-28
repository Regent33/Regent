//! How a project's files reach the disk (critic I2). An asset is written to a
//! temporary file and renamed over the old one, never rewritten in place, so a
//! version may hard-link the assets it shares with the current files. One
//! project, every version included, stays under 4 GB (footage comes in by
//! path, so a project may hold clips).

use super::import::Imported;
use super::output::Partial;
use super::project_list::versions_of;
use crate::domain::error::MediaError;
use std::collections::HashSet;
use std::path::Path;

pub(super) const SNAPSHOT_FILES: [&str; 2] = ["index.html", "composition.json"];
const MAX_PROJECT_BYTES: u64 = 4 * 1024 * 1024 * 1024;
/// ponytail: smaller files are copied, not linked. A text asset that another
/// tool edits in place (`file_edit`) must not change old versions with it; a
/// big asset rewritten in place by such a tool still would. Send every writer
/// through [`write_file`] if that ever matters.
const LINK_FROM: u64 = 256 * 1024;

/// Writes `bytes` to `file` through a temporary file and a rename.
fn write_file(file: &Path, bytes: &[u8]) -> Result<(), MediaError> {
    if let Some(parent) = file.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let part = Partial::beside(file);
    std::fs::write(part.path(), bytes)?;
    part.replace().map(drop)
}

/// The files of one write, into a project the caller holds. `files` move in
/// from a scratch folder on the same disk.
pub(super) fn save(
    dir: &Path,
    html: &str,
    text: &str,
    assets: &[(String, Vec<u8>)],
    files: &[Imported],
) -> Result<(), MediaError> {
    let moved: u64 = files
        .iter()
        .map(|f| std::fs::metadata(&f.file).map_or(0, |m| m.len()))
        .sum();
    // Counted high: the page and composition twice, once for the version.
    let inline = assets.iter().map(|(_, b)| b.len()).sum::<usize>() + 2 * (html.len() + text.len());
    check_room(dir, inline as u64 + moved)?;
    if dir.join("composition.json").is_file() {
        snapshot(dir)?;
    }
    std::fs::create_dir_all(dir)?;
    for (path, bytes) in assets {
        write_file(&dir.join(path), bytes)?;
    }
    for f in files {
        let to = dir.join(&f.path);
        if let Some(parent) = to.parent() {
            std::fs::create_dir_all(parent)?;
        }
        // A rename replaces the old name only; a version linked to it keeps its bytes.
        std::fs::rename(&f.file, &to)?;
    }
    super::import_reuse::record(dir, files)?;
    // Assets, then the composition, then the page last: a crash never leaves a
    // page without its composition.
    std::fs::write(dir.join("composition.json"), text)?;
    std::fs::write(dir.join("index.html"), html)?;
    // Refreshed on every write, so an old project picks up kit fixes.
    Ok(crate::infra::kit::install(dir)?)
}

/// What a project (none: a new one) may still take on disk, every version
/// included.
pub(super) fn room_left(dir: Option<&Path>) -> u64 {
    let used = dir.map_or(0, |d| usage(d, &mut HashSet::new()));
    MAX_PROJECT_BYTES.saturating_sub(used)
}

/// Refuses a change that would bring `incoming` more bytes to a project
/// already past what one project may take on disk.
fn check_room(dir: &Path, incoming: u64) -> Result<(), MediaError> {
    let used = usage(dir, &mut HashSet::new());
    if used + incoming <= MAX_PROJECT_BYTES {
        return Ok(());
    }
    Err(MediaError::Invalid(format!(
        "this project and its history already take {} MB, and this change would take it past the 4 GB one project may use. Start a new project, or use smaller assets.",
        used / (1024 * 1024)
    )))
}

/// Bytes `dir` takes on disk, a file linked from several versions counted
/// once. A file that can't be opened is counted every time it is seen.
fn usage(dir: &Path, seen: &mut HashSet<same_file::Handle>) -> u64 {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return 0;
    };
    let mut total = 0;
    for entry in entries.flatten() {
        match entry.file_type() {
            Ok(kind) if kind.is_dir() => total += usage(&entry.path(), seen),
            Ok(kind) if kind.is_file() => {
                let fresh =
                    same_file::Handle::from_path(entry.path()).map_or(true, |h| seen.insert(h));
                if fresh {
                    total += entry.metadata().map_or(0, |m| m.len());
                }
            }
            _ => {}
        }
    }
    total
}

/// Puts the current `index.html`, `composition.json` and `assets/` into
/// `versions/<n+1>/` (critic I4). The folder `assets/` is always made, even
/// empty, so a version from before versions kept assets is told apart.
pub(super) fn snapshot(dir: &Path) -> Result<(), MediaError> {
    let next = versions_of(dir).last().map_or(1, |n| n + 1);
    let to = dir.join("versions").join(next.to_string());
    std::fs::create_dir_all(to.join("assets"))?;
    for name in SNAPSHOT_FILES {
        std::fs::copy(dir.join(name), to.join(name))?;
    }
    if dir.join("assets").is_dir() {
        link_tree(&dir.join("assets"), &to.join("assets"))?;
    }
    Ok(())
}

/// Puts the version in `from` back as the project's current files, its assets
/// replacing the current ones. A version saved before versions kept assets
/// has no `assets/`, and then the current assets stay.
pub(super) fn copy_back(from: &Path, to: &Path) -> Result<(), MediaError> {
    SNAPSHOT_FILES
        .iter()
        .try_for_each(|name| std::fs::copy(from.join(name), to.join(name)).map(drop))?;
    let assets = from.join("assets");
    if !assets.is_dir() {
        return Ok(());
    }
    match std::fs::remove_dir_all(to.join("assets")) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => return Err(e.into()),
        _ => {}
    }
    link_tree(&assets, &to.join("assets"))
}

/// Mirrors `from` into `to`: a big file as a hard link, falling back to a copy
/// where the disk can't link; a small one as a copy. Links are left out, so
/// nothing outside the project is read through a version.
fn link_tree(from: &Path, to: &Path) -> Result<(), MediaError> {
    std::fs::create_dir_all(to)?;
    for entry in std::fs::read_dir(from)?.flatten() {
        let (kind, target) = (entry.file_type()?, to.join(entry.file_name()));
        if kind.is_dir() {
            link_tree(&entry.path(), &target)?;
        } else if kind.is_file() {
            let big = entry.metadata()?.len() >= LINK_FROM;
            if !big || std::fs::hard_link(entry.path(), &target).is_err() {
                std::fs::copy(entry.path(), &target)?;
            }
        }
    }
    Ok(())
}
