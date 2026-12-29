//! An edit that sends the same `from` file again keeps the proxy it already
//! made (critic I2): re-encoding it took minutes and stored a new copy each
//! time, since a version can hard-link a file but not a re-encode.
//! `<project>/.imports.json` remembers, per asset, a hash of where it came
//! from (the source's path, size and time, and how it was made) and the size
//! and time of the file that was moved in, so a restore or an inline write
//! over the same name is never mistaken for it. Paths are hashed, so the
//! page (which can read its own folder) never sees the owner's file names.

use super::import::Imported;
use crate::domain::error::MediaError;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::hash::{Hash, Hasher};
use std::path::Path;
use std::time::UNIX_EPOCH;

const FILE: &str = ".imports.json";

#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
pub(super) struct Made {
    source: String,
    len: u64,
    modified: u128,
}

pub(super) type Kept = BTreeMap<String, Made>;

fn modified(meta: &std::fs::Metadata) -> u128 {
    let at = meta
        .modified()
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok());
    at.map_or(0, |d| d.as_nanos())
}

/// The identity of one import: the source file as it is now, and `how` it
/// becomes an asset (the proxy's rate and size, or a plain copy).
pub(super) fn key(src: &Path, meta: &std::fs::Metadata, how: &str) -> String {
    let real = src.canonicalize().unwrap_or_else(|_| src.to_path_buf());
    let mut h = std::collections::hash_map::DefaultHasher::new();
    (real, meta.len(), modified(meta), how).hash(&mut h);
    format!("{:016x}", h.finish())
}

/// What the project remembers; nothing for a new project or a bad file.
pub(super) fn load(project: &Path) -> Kept {
    std::fs::read(project.join(FILE))
        .ok()
        .and_then(|b| serde_json::from_slice(&b).ok())
        .unwrap_or_default()
}

/// Whether `assets/<path>` is still what `key` made.
pub(super) fn unchanged(project: &Path, kept: &Kept, path: &str, key: &str) -> bool {
    let Some(made) = kept.get(path).filter(|m| m.source == key) else {
        return false;
    };
    std::fs::metadata(project.join(path))
        .is_ok_and(|m| m.is_file() && m.len() == made.len && modified(&m) == made.modified)
}

/// Notes each moved-in file with where it came from. Called once they are
/// in place under `dir`.
pub(super) fn record(dir: &Path, files: &[Imported]) -> Result<(), MediaError> {
    let mut kept = load(dir);
    for f in files {
        let (Some(source), Ok(meta)) = (&f.source, std::fs::metadata(dir.join(&f.path))) else {
            continue;
        };
        let made = Made {
            source: source.clone(),
            len: meta.len(),
            modified: modified(&meta),
        };
        kept.insert(f.path.clone(), made);
    }
    let text = serde_json::to_vec_pretty(&kept).map_err(|e| MediaError::Invalid(e.to_string()))?;
    Ok(std::fs::write(dir.join(FILE), text)?)
}
