//! Where a job came from and what it is doing (workers T1), plus finding it
//! again by id. Split from `ledger.rs` (file-size rule); same `impl JobLedger`.
//!
//! The ledger is the one source of truth every surface and the model read. On
//! 2026-11-19 none of this was recorded, so the parent chat checked on its job
//! with `dir`, `netstat` and `tasklist`, and told the owner it was "still
//! reading and planning" while the worker was writing its 35th file.

use super::ledger::{JobLedger, JobLimits, next_job_id};
use regent_store::domain::errors::StoreError;
use regent_store::domain::job_entities::JobRow;

/// The chat that started a job and the folder it works in. Default = neither:
/// cron and other callers with no parent chat.
#[derive(Debug, Clone, Default)]
pub struct JobOrigin {
    pub parent_session: Option<String>,
    pub workspace: Option<String>,
    /// Tells this work from other work of the same name; else the name does.
    pub key: Option<String>,
}

impl JobLedger {
    /// [`JobLedger::claim`] for a job that has a parent chat and/or folder.
    pub fn claim_from(
        &self,
        kind: &str,
        label: &str,
        task: &str,
        limits: JobLimits,
        origin: &JobOrigin,
    ) -> Result<(String, bool), StoreError> {
        // The key is the work, not the wording: same kind + same label is the
        // same job. `label` is what the model names the work, and it re-fires
        // with the same one.
        //
        // The id must NOT be derived from the key alone. The key is released
        // when a job reaches a terminal state (that is the point of the partial
        // index), so the next legitimate run of the same work needs a fresh
        // row — a key-derived id collided on the primary key instead, which
        // wedged a cron schedule permanently after its first failure.
        let key = format!("{kind}:{}", origin.key.as_deref().unwrap_or(label));
        let id = format!("job-{}", next_job_id(&key));
        let deadline = limits
            .timeout_secs
            .map(|secs| regent_store::infra::db::now_epoch() + secs as f64);
        self.store.claim_job(
            &id,
            kind,
            label,
            task,
            &key,
            limits.max_attempts,
            deadline,
            origin.parent_session.as_deref(),
            origin.workspace.as_deref(),
        )
    }

    /// Records the step count and latest tool call of a running job.
    pub fn progress(&self, id: &str, step: i64, activity: &str) {
        if let Err(error) = self.store.record_job_progress(id, step, activity) {
            tracing::warn!(%error, job = id, "could not record job progress");
        }
    }

    /// A job by its full id or a unique prefix of it (people and models both
    /// shorten ids). `Err` is a sentence to show as-is.
    pub fn find(&self, id_or_prefix: &str) -> Result<JobRow, String> {
        let wanted = id_or_prefix.trim();
        if let Ok(Some(job)) = self.store.job(wanted) {
            return Ok(job);
        }
        let mut matches = self.store.jobs_with_prefix(wanted).unwrap_or_default();
        match matches.len() {
            0 => Err(format!("no job matches '{wanted}'")),
            1 => Ok(matches.remove(0)),
            _ => Err(format!(
                "'{wanted}' matches more than one job; give more of the id"
            )),
        }
    }

    /// The newest finished jobs, delivered or not (`job.list {all: true}`).
    pub fn recent_finished(&self, limit: usize) -> Vec<JobRow> {
        self.store.recent_finished_jobs(limit).unwrap_or_default()
    }

    /// Jobs a closed Regent left behind that may go on (`Store::cut_off_jobs`).
    pub fn cut_off(&self) -> Vec<JobRow> {
        self.store.cut_off_jobs().unwrap_or_default()
    }

    /// The job whose worker runs in `session_id`, if any.
    pub fn job_for_session(&self, session_id: &str) -> Option<String> {
        self.store.job_for_session(session_id).ok().flatten()
    }
}

#[cfg(test)]
#[path = "../tests/progress.rs"]
mod tests;
