//! One change at a time per project (critic I3). A write, its poster and any
//! rollback run under one hold, and a restore takes the same hold, so two
//! changes never interleave inside one folder or number a version twice. A
//! new project's slug is claimed by creating its folder, which only one
//! caller can do.

use super::project_list::project_dir;
use crate::domain::error::MediaError;
use crate::domain::slug::slug_for;
use std::collections::BTreeSet;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard, PoisonError};

/// The project folders some call holds right now.
/// ponytail: one process only. The deacon and the gateway are two processes;
/// they share a store only for chat-platform projects (`artifacts/chat/create`).
/// A lock file per project if that ever matters.
static HELD: Mutex<BTreeSet<PathBuf>> = Mutex::new(BTreeSet::new());

fn held() -> MutexGuard<'static, BTreeSet<PathBuf>> {
    HELD.lock().unwrap_or_else(PoisonError::into_inner)
}

/// A project one call holds; let go when dropped.
#[derive(Debug)]
pub struct Held(PathBuf);

impl Drop for Held {
    fn drop(&mut self) {
        held().remove(&self.0);
    }
}

/// Holds the project in `dir`, or says it is busy. Busy fails at once rather
/// than waiting: two changes to one page at the same moment would overwrite
/// each other anyway, so the second is told to come back.
pub(super) fn hold(dir: &Path) -> Result<Held, MediaError> {
    if held().insert(dir.to_path_buf()) {
        return Ok(Held(dir.to_path_buf()));
    }
    let name = dir.file_name().and_then(|n| n.to_str()).unwrap_or("?");
    Err(MediaError::Invalid(format!(
        "project '{name}' is busy: another change to it is still running; try again when it ends"
    )))
}

/// A new project's slug for `title`, held: the first free name whose folder
/// this call creates (`create_dir` fails for everyone after the first).
pub(super) fn claim(store: &Path, title: &str) -> Result<(String, Held), MediaError> {
    std::fs::create_dir_all(store)?;
    let mut taken: BTreeSet<String> = std::fs::read_dir(store)?
        .flatten()
        .filter_map(|e| e.file_name().to_str().map(str::to_owned))
        .collect();
    loop {
        let slug = slug_for(title, &taken);
        let dir = project_dir(store, &slug)?;
        let Ok(mine) = hold(&dir) else {
            taken.insert(slug);
            continue;
        };
        match std::fs::create_dir(&dir) {
            Ok(()) => return Ok((slug, mine)),
            Err(e) if e.kind() == ErrorKind::AlreadyExists => {
                taken.insert(slug);
            }
            Err(e) => return Err(e.into()),
        }
    }
}
