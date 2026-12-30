//! Reading the project store: what exists, and one project's versions and
//! exports. A store is the folder that holds the projects: the owner's is
//! `artifacts/create`, a chat platform's `artifacts/chat/create`.

use crate::domain::composition::{AudioTrack, Composition, Kind};
use crate::domain::error::MediaError;
use crate::domain::slug;
use serde::{Deserialize, Serialize};
use std::ops::Deref;
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

#[derive(Debug, Clone, Serialize)]
pub struct ProjectSummary {
    pub slug: String,
    pub title: String,
    pub kind: Kind,
    pub width: u32,
    pub height: u32,
    /// A motion's frame rate and length; screens have neither.
    pub fps: Option<u32>,
    pub duration_s: Option<f64>,
    /// The version the folder holds now: 1 for a new project.
    pub version: u32,
    pub updated_ms: u64,
    pub archived: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct ExportFile {
    pub name: String,
    pub bytes: u64,
    pub modified_ms: u64,
}

#[derive(Debug, Clone, Serialize)]
pub struct ProjectDetail {
    #[serde(flatten)]
    pub summary: ProjectSummary,
    /// Saved earlier versions, oldest first.
    pub versions: Vec<u32>,
    pub exports: Vec<ExportFile>,
    /// What the timeline check of the write that made this version said.
    pub warnings: Vec<String>,
    /// The soundtrack, so the page's preview can play it in step.
    pub audio: Vec<AudioTrack>,
}

/// The file that keeps the latest write's timeline check.
pub(super) const CHECKS: &str = "timeline.json";

#[derive(Serialize, Deserialize)]
struct Checks {
    version: u32,
    warnings: Vec<String>,
}

/// Keeps the latest write's timeline check with the version it checked, so
/// a newer write or a restore (a version of its own) never shows it.
pub(super) fn save_checks(dir: &Path, warnings: &[String]) -> Result<(), MediaError> {
    let checks = Checks {
        version: current_version(dir),
        warnings: warnings.to_vec(),
    };
    let text = serde_json::to_vec(&checks).map_err(|e| MediaError::Invalid(e.to_string()))?;
    Ok(std::fs::write(dir.join(CHECKS), text)?)
}

fn warnings_of(dir: &Path, version: u32) -> Vec<String> {
    std::fs::read(dir.join(CHECKS))
        .ok()
        .and_then(|bytes| serde_json::from_slice::<Checks>(&bytes).ok())
        .filter(|c| c.version == version)
        .map(|c| c.warnings)
        .unwrap_or_default()
}

impl Deref for ProjectDetail {
    type Target = ProjectSummary;
    fn deref(&self) -> &ProjectSummary {
        &self.summary
    }
}

fn millis(path: &Path) -> u64 {
    std::fs::metadata(path)
        .and_then(|m| m.modified())
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map_or(0, |d| d.as_millis() as u64)
}

/// The size of the files directly in `dir`.
fn files_bytes(dir: &Path) -> u64 {
    std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| e.metadata().ok().filter(std::fs::Metadata::is_file))
        .map(|m| m.len())
        .sum()
}

/// The saved snapshot numbers in `versions/`, oldest first.
pub(super) fn versions_of(dir: &Path) -> Vec<u32> {
    let mut found: Vec<u32> = std::fs::read_dir(dir.join("versions"))
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| e.file_name().to_str()?.parse().ok())
        .collect();
    found.sort_unstable();
    found
}

pub(super) fn current_version(dir: &Path) -> u32 {
    versions_of(dir).last().map_or(1, |n| n + 1)
}

fn summary(slug: &str, dir: &Path) -> Option<ProjectSummary> {
    let comp = Composition::load(dir).ok()?;
    Some(ProjectSummary {
        slug: slug.to_owned(),
        title: comp.title.unwrap_or_else(|| slug.to_owned()),
        kind: comp.kind,
        width: comp.width,
        height: comp.height,
        fps: comp.fps,
        duration_s: comp.duration_s,
        version: current_version(dir),
        archived: dir.join(super::project_actions::ARCHIVE).is_file(),
        updated_ms: millis(&dir.join("composition.json")),
    })
}

/// Every project in `store`, most recently changed first.
#[must_use]
pub fn list(store: &Path) -> Vec<ProjectSummary> {
    list_all(store)
        .into_iter()
        .filter(|row| !row.archived)
        .collect()
}

#[must_use]
pub fn list_all(store: &Path) -> Vec<ProjectSummary> {
    let mut all: Vec<ProjectSummary> = std::fs::read_dir(store)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| {
            let name = e.file_name();
            let slug = name.to_str()?;
            summary(slug, &project_dir(store, slug).ok()?)
        })
        .collect();
    all.sort_by(|a, b| b.updated_ms.cmp(&a.updated_ms).then(a.slug.cmp(&b.slug)));
    all
}

pub(super) fn project_dir(store: &Path, slug: &str) -> Result<PathBuf, MediaError> {
    if !slug::is_valid(slug) {
        return Err(MediaError::Invalid(format!(
            "slug '{slug}' must be 1 to {} characters of a-z, 0-9 and -",
            slug::MAX_SLUG
        )));
    }
    let dir = store.join(slug);
    // A folder that already exists must be a real folder in the store: one
    // that is a link or junction would take writes, restores and reads to
    // wherever it points (critic M4, write side).
    if let (Ok(real), Ok(real_store)) = (dir.canonicalize(), store.canonicalize())
        && real != real_store.join(slug)
    {
        return Err(MediaError::Invalid(format!(
            "project '{slug}' is a link to another folder, which Create never follows"
        )));
    }
    Ok(dir)
}

pub fn get(store: &Path, slug: &str) -> Result<ProjectDetail, MediaError> {
    let dir = project_dir(store, slug)?;
    let summary = summary(slug, &dir)
        .ok_or_else(|| MediaError::Invalid(format!("there is no project '{slug}'")))?;
    // A PNG export is a folder of screens; a run still writing (`.partial-`)
    // is not an export yet.
    let mut exports: Vec<ExportFile> = std::fs::read_dir(dir.join("exports"))
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| {
            let (name, path) = (e.file_name().to_str()?.to_owned(), e.path());
            let bytes = if path.is_dir() {
                files_bytes(&path)
            } else {
                e.metadata().ok()?.len()
            };
            (!name.contains(".partial-")).then(|| ExportFile {
                name,
                bytes,
                modified_ms: millis(&path),
            })
        })
        .collect();
    exports.sort_by(|a, b| b.modified_ms.cmp(&a.modified_ms).then(a.name.cmp(&b.name)));
    Ok(ProjectDetail {
        warnings: warnings_of(&dir, summary.version),
        audio: Composition::load(&dir).map(|c| c.audio).unwrap_or_default(),
        summary,
        versions: versions_of(&dir),
        exports,
    })
}
