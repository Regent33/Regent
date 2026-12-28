//! What came of a scheduled job. Each run is a row of the job ledger (kind
//! `cron`, labelled with the job's id): this finds the newest one.

use crate::domain::errors::StoreError;
use crate::domain::job_entities::JobRow;
use crate::infra::db::Store;
use crate::infra::jobs::{COLUMNS, row_to_job};
use rusqlite::{OptionalExtension, params};

impl Store {
    /// The newest run of the scheduled job `cron_id`, going on or over. Asked
    /// every moment while the Schedule page is open, so an index leads to it.
    pub fn last_cron_run(&self, cron_id: &str) -> Result<Option<JobRow>, StoreError> {
        self.with_read(|conn| {
            conn.query_row(
                &format!(
                    "SELECT {COLUMNS} FROM jobs WHERE kind = 'cron' AND label = ?1
                     ORDER BY created_at DESC, rowid DESC LIMIT 1"
                ),
                params![cron_id],
                row_to_job,
            )
            .optional()
        })
    }
}

#[cfg(test)]
#[path = "tests/cron_runs.rs"]
mod tests;
