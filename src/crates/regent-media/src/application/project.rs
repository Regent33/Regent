//! The Create project store. Each function takes the store folder itself (the
//! owner's `artifacts/create`, a chat platform's `artifacts/chat/create`);
//! `<store>/<slug>/` holds `index.html`, `composition.json`, `assets/`,
//! `versions/<n>/`, `exports/` and `poster.png`. Every write is checked first
//! and nothing is written on error; an edit keeps the file it replaces as the
//! next version.

use super::import::Imported;
use super::project_disk::{copy_back, save, snapshot};
use super::project_list::{current_version, project_dir, versions_of};
use super::project_lock::{claim, hold};
use crate::domain::composition::{Composition, Kind};
use crate::domain::error::MediaError;
use std::path::{Component, Path, PathBuf};

pub use super::project_actions::{hold_export, set_archived};
pub use super::project_list::{ExportFile, ProjectDetail, ProjectSummary, get, list, list_all};
pub use super::project_lock::Held;
pub use crate::domain::slug::slug_for;

const MAX_ASSET_BYTES: usize = 50 * 1024 * 1024;
const MAX_HTML_BYTES: usize = 8 * 1024 * 1024;

#[derive(Debug, Clone)]
pub struct Project {
    pub slug: String,
    pub dir: PathBuf,
    pub comp: Composition,
}

fn invalid(msg: impl Into<String>) -> MediaError {
    MediaError::Invalid(msg.into())
}

/// The composition as it will be saved (with the title in it), or why not.
fn checked(title: &str, html: &str, comp_json: &str) -> Result<(Composition, String), MediaError> {
    if title.trim().is_empty() {
        return Err(invalid("title is required"));
    }
    if html.trim().is_empty() {
        return Err(invalid("index.html is empty"));
    }
    if html.len() > MAX_HTML_BYTES {
        return Err(invalid("index.html is over 8 MB; put big files in assets/"));
    }
    let mut json: serde_json::Value =
        serde_json::from_str(comp_json).map_err(|e| invalid(format!("composition.json: {e}")))?;
    let object = json
        .as_object_mut()
        .ok_or_else(|| invalid("composition.json must be a JSON object"))?;
    object.insert("title".into(), title.into());
    let text = serde_json::to_string_pretty(&json).map_err(|e| invalid(e.to_string()))?;
    let comp = Composition::parse(&text)?;
    if comp.kind != Kind::Motion && !html.contains("data-screen") {
        return Err(invalid(
            "a mockup or prototype needs at least one <section data-screen=\"Name\"> in index.html",
        ));
    }
    Ok((comp, text))
}

/// Refuses a page that [`write`] would refuse, before any slow work (a
/// proxy can take minutes) is spent on it (critic M8).
pub fn check_page(title: &str, html: &str, comp_json: &str) -> Result<(), MediaError> {
    checked(title, html, comp_json).map(drop)
}

/// The folder of the existing project `slug` in `store`; `None` when there
/// is none yet (a new project).
pub fn existing_dir(store: &Path, slug: &str) -> Result<Option<PathBuf>, MediaError> {
    let dir = project_dir(store, slug)?;
    Ok(dir.join("composition.json").is_file().then_some(dir))
}

/// An asset path is `assets/...`, relative, with no `..`.
pub(super) fn check_asset_path(path: &str) -> Result<(), MediaError> {
    let parts: Vec<&str> = path.split('/').collect();
    let plain = Path::new(path)
        .components()
        .all(|c| matches!(c, Component::Normal(_)));
    let ok = plain
        && !path.contains(['\\', ':'])
        && parts.len() >= 2
        && parts[0] == "assets"
        && parts.iter().all(|p| !p.is_empty() && *p != ".");
    if ok {
        return Ok(());
    }
    Err(invalid(format!(
        "asset path '{path}' must look like assets/name.png: relative, inside assets/, no '..'"
    )))
}

/// Inline assets: good paths, and at most 50 MB in one write.
fn check_assets(assets: &[(String, Vec<u8>)]) -> Result<(), MediaError> {
    let mut total = 0;
    for (path, bytes) in assets {
        check_asset_path(path)?;
        total += bytes.len();
    }
    if total > MAX_ASSET_BYTES {
        return Err(invalid(format!(
            "assets total {} MB, over the 50 MB limit",
            total / (1024 * 1024)
        )));
    }
    Ok(())
}

/// Saves a creation. A new `slug` (or none) makes a project; an existing one
/// is an edit, and the files it replaces become the next version. The
/// assets are `("assets/<path>", bytes)`. A project another call holds is
/// busy, and nothing is written.
pub fn write(
    store: &Path,
    slug: Option<&str>,
    title: &str,
    html: &str,
    comp_json: &str,
    assets: &[(String, Vec<u8>)],
) -> Result<Project, MediaError> {
    write_held(store, slug, title, html, comp_json, assets).map(|(project, _)| project)
}

/// [`write`], with the project held until the returned guard drops: keep it
/// while the poster is checked and, if that fails, the write is taken back.
pub fn write_held(
    store: &Path,
    slug: Option<&str>,
    title: &str,
    html: &str,
    comp_json: &str,
    assets: &[(String, Vec<u8>)],
) -> Result<(Project, Held), MediaError> {
    write_held_with(store, slug, title, html, comp_json, assets, &[])
}

/// [`write_held`], plus files brought in by path ([`import_assets`]). They
/// were made in a scratch folder inside `store`, so each moves in by a rename.
///
/// [`import_assets`]: super::import::import_assets
pub fn write_held_with(
    store: &Path,
    slug: Option<&str>,
    title: &str,
    html: &str,
    comp_json: &str,
    assets: &[(String, Vec<u8>)],
    files: &[Imported],
) -> Result<(Project, Held), MediaError> {
    let (comp, text) = checked(title, html, comp_json)?;
    check_assets(assets)?;
    files.iter().try_for_each(|f| check_asset_path(&f.path))?;
    let (slug, held, fresh) = match slug {
        Some(s) => {
            let dir = project_dir(store, s)?;
            (s.to_owned(), hold(&dir)?, !dir.exists())
        }
        None => claim(store, title).map(|(s, held)| (s, held, true))?,
    };
    let dir = project_dir(store, &slug)?;
    if let Err(error) = save(&dir, html, &text, assets, files) {
        // A first write that fails gives its folder back while still held,
        // so the name is free again (critic M5).
        if fresh {
            let _ = std::fs::remove_dir_all(&dir);
        }
        return Err(error);
    }
    Ok((Project { slug, dir, comp }, held))
}

/// Removes a whole project under its hold, so a delete never runs beneath a
/// write that would make the folder again (critic M4). A project another call
/// holds is busy.
pub fn delete(store: &Path, slug: &str) -> Result<(), MediaError> {
    let dir = project_dir(store, slug)?;
    let _held = hold(&dir)?;
    Ok(std::fs::remove_dir_all(&dir)?)
}

/// An existing project, ready to export.
pub fn open(store: &Path, slug: &str) -> Result<Project, MediaError> {
    let dir = project_dir(store, slug)?;
    let comp =
        Composition::load(&dir).map_err(|_| invalid(format!("there is no project '{slug}'")))?;
    Ok(Project {
        slug: slug.to_owned(),
        dir,
        comp,
    })
}

/// Brings `version` back as the current one. What was current is kept as a
/// new version first, so a restore never loses work. A project another call
/// holds (a model edit in flight) is busy.
pub fn restore(store: &Path, slug: &str, version: u32) -> Result<Project, MediaError> {
    let dir = project_dir(store, slug)?;
    let _held = hold(&dir)?;
    let from = dir.join("versions").join(version.to_string());
    if !from.join("index.html").is_file() {
        return Err(invalid(format!(
            "project '{slug}' has no version {version}; it is on version {}",
            current_version(&dir)
        )));
    }
    snapshot(&dir)?;
    copy_back(&from, &dir)?;
    Ok(Project {
        slug: slug.to_owned(),
        comp: Composition::load(&dir)?,
        dir,
    })
}

/// Takes the last write back: the newest version replaces the current files,
/// or, for a project's first write, the project goes away. Used when a
/// creation's poster fails to render, so the page never keeps a broken version.
/// Call it while still holding that write ([`write_held`]'s guard).
pub fn discard_last_write(store: &Path, slug: &str) -> Result<(), MediaError> {
    let dir = project_dir(store, slug)?;
    let Some(last) = versions_of(&dir).last().copied() else {
        return Ok(std::fs::remove_dir_all(&dir)?);
    };
    let from = dir.join("versions").join(last.to_string());
    copy_back(&from, &dir)?;
    std::fs::remove_dir_all(from)?;
    let _ = std::fs::remove_dir(dir.join("versions"));
    Ok(())
}

#[cfg(test)]
#[path = "tests/project_disk.rs"]
mod disk_tests;
#[cfg(test)]
#[path = "tests/kit.rs"]
mod kit_tests;
#[cfg(test)]
#[path = "tests/project_lock.rs"]
mod lock_tests;
#[cfg(test)]
#[path = "tests/project.rs"]
mod tests;
