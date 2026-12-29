use super::project::open;
use super::project_list::project_dir;
use super::project_lock::hold;
use crate::domain::error::MediaError;
use std::path::Path;

pub(super) const ARCHIVE: &str = ".regent-archived";

pub fn set_archived(store: &Path, slug: &str, archived: bool) -> Result<(), MediaError> {
    let dir = project_dir(store, slug)?;
    let _held = hold(&dir)?;
    open(store, slug)?;
    let path = dir.join(ARCHIVE);
    if archived {
        match std::fs::File::create_new(&path) {
            Ok(_) => Ok(()),
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists && path.is_file() => Ok(()),
            Err(e) => Err(e.into()),
        }
    } else {
        match std::fs::remove_file(path) {
            Ok(()) => Ok(()),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(e) => Err(e.into()),
        }
    }
}

/// Keep the project from being removed while the export is writing.
pub fn hold_export(store: &Path, slug: &str) -> Result<super::project::Held, MediaError> {
    hold(&project_dir(store, slug)?)
}

#[cfg(test)]
#[path = "tests/project_actions.rs"]
mod tests;
