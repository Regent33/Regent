//! Undo and diff for a background job (workers T5.2).
//!
//! Before the job's first write to a file, its hook copies the file's bytes
//! (or notes that it did not exist) under `$REGENT_HOME/jobs/<id>/before/`,
//! through the existing `CheckpointStore`. Undo puts every copied file back
//! and deletes the files the job created; diff compares each with its copy.
//!
//! The same per-file copies serve a git repo too. Restoring a whole tree with
//! git would also throw away the edits the user made while the job ran, and
//! `GitCheckpoint` keeps its list of untracked files in memory, so a later
//! `regent jobs undo` (another process) could not use it. In a repo the job
//! start still records a git checkpoint (`git stash create`, or HEAD), so
//! `git diff <base>` shows everything since then, terminal writes included.
//!
//! Known ceiling: writes made through the terminal are not captured until
//! the sandbox confines the shell (Part H).

use regent_tools::CheckpointStore;
use std::path::{Path, PathBuf};

/// The file that says undo already ran.
const UNDONE: &str = "undone";

pub struct JobFiles {
    dir: PathBuf,
    store: CheckpointStore,
}

/// One file the job touched, and how it differs from before the job.
#[derive(Debug, Clone, PartialEq)]
pub struct FileChange {
    pub path: String,
    /// `modified` | `created` | `deleted` | `unchanged`.
    pub change: &'static str,
}

impl JobFiles {
    #[must_use]
    pub fn new(jobs_dir: &Path, job_id: &str) -> Self {
        let dir = jobs_dir.join(job_id);
        Self {
            store: CheckpointStore::new(dir.join("before")),
            dir,
        }
    }

    /// Copies `path` as it is now, unless it was copied already: the first
    /// copy is the one undo restores.
    pub fn capture(&self, path: &Path) -> Result<(), String> {
        if self.captured().iter().any(|(seen, _)| seen == path) {
            return Ok(());
        }
        let label = path.display().to_string();
        self.store
            .snapshot(&label, &[path.to_path_buf()])
            .map(|_| ())
            .map_err(|e| e.to_string())
    }

    // ponytail: re-reads every manifest; the hook dedupes in memory first, so
    // this only runs once per file. Index the paths if a job writes thousands.
    fn captured(&self) -> Vec<(PathBuf, Option<PathBuf>)> {
        let checkpoints = self.store.list().unwrap_or_default();
        checkpoints
            .iter()
            .flat_map(|c| self.store.files(&c.id).unwrap_or_default())
            .collect()
    }

    /// Every file the job touched, compared with its copy.
    #[must_use]
    pub fn diff(&self) -> Vec<FileChange> {
        let mut changes: Vec<FileChange> = self
            .captured()
            .into_iter()
            .map(|(path, copy)| {
                let now = std::fs::read(&path).ok();
                let change = match (copy, now) {
                    (None, Some(_)) => "created",
                    (None, None) => "unchanged",
                    (Some(_), None) => "deleted",
                    (Some(copy), Some(now)) => {
                        if std::fs::read(copy).ok().as_deref() == Some(now.as_slice()) {
                            "unchanged"
                        } else {
                            "modified"
                        }
                    }
                };
                FileChange {
                    path: path.display().to_string(),
                    change,
                }
            })
            .collect();
        changes.sort_by(|a, b| a.path.cmp(&b.path));
        changes
    }

    /// Whether undo already ran here.
    #[must_use]
    pub fn undone(&self) -> bool {
        self.dir.join(UNDONE).exists()
    }

    /// Puts the job's files back as they were and deletes the ones it
    /// created. Once only: a second run would overwrite edits made since.
    pub fn undo(&self) -> Result<Vec<FileChange>, String> {
        let marker = self.dir.join(UNDONE);
        if marker.exists() {
            return Err("this job's changes were already undone".to_owned());
        }
        let checkpoints = self.store.list().map_err(|e| e.to_string())?;
        if checkpoints.is_empty() {
            return Err("nothing to undo: the job wrote no files with its file tools".to_owned());
        }
        let changed: Vec<_> = self
            .diff()
            .into_iter()
            .filter(|c| c.change != "unchanged")
            .collect();
        for checkpoint in &checkpoints {
            self.store
                .rollback(&checkpoint.id)
                .map_err(|e| e.to_string())?;
        }
        std::fs::write(&marker, "").map_err(|e| e.to_string())?;
        Ok(changed)
    }

    /// Records a git checkpoint when `workspace` is a repo, for `git diff`,
    /// in the job session's sandbox when it has one.
    pub async fn record_git_base(
        &self,
        workspace: &Path,
        sandbox: Option<std::sync::Arc<dyn regent_sandbox::Wrap>>,
    ) -> Option<String> {
        use regent_code::Checkpoint;
        let mut git = regent_code::GitCheckpoint::new(workspace);
        if let Some(sandbox) = sandbox {
            git = git.with_sandbox(sandbox);
        }
        let base = git.snapshot().await.ok().flatten()?;
        std::fs::create_dir_all(&self.dir).ok()?;
        std::fs::write(self.dir.join("git-base"), &base).ok()?;
        Some(base)
    }

    /// The git checkpoint recorded at the job's start, if any.
    #[must_use]
    pub fn git_base(&self) -> Option<String> {
        let base = std::fs::read_to_string(self.dir.join("git-base")).ok()?;
        Some(base.trim().to_owned()).filter(|b| !b.is_empty())
    }
}

#[cfg(test)]
#[path = "tests/job_files.rs"]
mod tests;
