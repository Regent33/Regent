//! What a running job is doing, and finding a job again by id (workers T1).
//! Split from `jobs_read.rs` (file-size rule); same `impl Store`.

use crate::domain::errors::StoreError;
use crate::domain::job_entities::JobRow;
use crate::infra::db::{Store, now_epoch};
use crate::infra::jobs::{COLUMNS, row_to_job};
use rusqlite::{OptionalExtension, params};

impl Store {
    /// Stamps a job's step count and its latest tool call.
    pub fn record_job_progress(
        &self,
        id: &str,
        step: i64,
        activity: &str,
    ) -> Result<(), StoreError> {
        self.with_write(|tx| {
            tx.execute(
                "UPDATE jobs SET step = ?2, last_activity = ?3, last_activity_at = ?4
                 WHERE id = ?1",
                params![id, step, activity, now_epoch()],
            )?;
            Ok(())
        })
    }

    /// Jobs whose id starts with `prefix`, at most two: enough to tell a
    /// unique match from an ambiguous one. `substr`, not `LIKE`, so a `%` or
    /// `_` the user typed is a literal.
    pub fn jobs_with_prefix(&self, prefix: &str) -> Result<Vec<JobRow>, StoreError> {
        self.with_read(|conn| {
            let mut stmt = conn.prepare(&format!(
                "SELECT {COLUMNS} FROM jobs WHERE substr(id, 1, length(?1)) = ?1
                 ORDER BY created_at DESC LIMIT 2"
            ))?;
            stmt.query_map(params![prefix], row_to_job)?.collect()
        })
    }

    /// The newest jobs in a terminal state, delivered or not.
    pub fn recent_finished_jobs(&self, limit: usize) -> Result<Vec<JobRow>, StoreError> {
        self.with_read(|conn| {
            let mut stmt = conn.prepare(&format!(
                "SELECT {COLUMNS} FROM jobs WHERE state NOT IN ('queued', 'running')
                 ORDER BY updated_at DESC, id DESC LIMIT ?1"
            ))?;
            stmt.query_map(params![limit as i64], row_to_job)?.collect()
        })
    }

    /// The job running in `session_id`, if that session is a job's worker.
    pub fn job_for_session(&self, session_id: &str) -> Result<Option<String>, StoreError> {
        self.with_read(|conn| {
            conn.query_row(
                "SELECT id FROM jobs WHERE session_id = ?1 ORDER BY created_at DESC LIMIT 1",
                params![session_id],
                |r| r.get(0),
            )
            .optional()
        })
    }
}

#[cfg(test)]
#[path = "tests/jobs_progress.rs"]
mod tests;
