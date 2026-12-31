//! A card and the background job a chat gave its work to: the job's end is what
//! moves the card, not the chat's answer. Every card said "done" as soon as the
//! chat had spoken, also the ones that got stuck (owner, 2026-12-29).

use crate::domain::errors::StoreError;
use crate::infra::db::{Store, now_epoch};
use rusqlite::{OptionalExtension, params};

impl Store {
    /// Stops a card where it stands and says what stops it. Valid from any
    /// column. False when there is no such card.
    pub fn block_card(&self, id: &str, why: Option<&str>) -> Result<bool, StoreError> {
        self.with_write(|tx| {
            let changed = tx.execute(
                "UPDATE kanban_tasks SET status = 'blocked', why = ?2, updated_at = ?3
                 WHERE id = ?1",
                params![id, why, now_epoch()],
            )?;
            Ok(changed > 0)
        })
    }

    /// The card somebody is at work on under this very title, if there is one:
    /// a background job filed its chat's card a second time.
    pub fn card_at_work(&self, board: &str, title: &str) -> Result<Option<String>, StoreError> {
        self.with_read(|conn| {
            conn.query_row(
                "SELECT id FROM kanban_tasks
                 WHERE board = ?1 AND title = ?2 AND status = 'in_progress' AND NOT archived
                 ORDER BY created_at DESC LIMIT 1",
                params![board, title],
                |row| row.get(0),
            )
            .optional()
        })
    }

    /// The job is over. Its card waits for a look at what came of it, or is
    /// blocked when `stuck`. One that was moved meanwhile stays where it is.
    /// Returns the card and the column it stands in now.
    pub fn settle_job_card(
        &self,
        job: &str,
        stuck: bool,
    ) -> Result<Option<(String, String)>, StoreError> {
        let to = if stuck { "blocked" } else { "in_review" };
        self.with_write(|tx| {
            tx.execute(
                "UPDATE kanban_tasks SET status = ?2, why = NULL, updated_at = ?3
                 WHERE job_id = ?1 AND status = 'in_progress'",
                params![job, to, now_epoch()],
            )?;
            tx.query_row(
                "SELECT id, status FROM kanban_tasks WHERE job_id = ?1",
                params![job],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .optional()
        })
    }

    /// Cards a chat took on whose turn never ended here: Regent was closed.
    /// They would say "working on it" for ever, and nobody knows if it is done.
    pub fn close_left_cards(&self, older_than_secs: f64) -> Result<usize, StoreError> {
        self.with_write(|tx| {
            tx.execute(
                "UPDATE kanban_tasks SET status = 'blocked', updated_at = ?1,
                     why = 'Regent was closed before this was finished.'
                 WHERE assignee = 'regent' AND job_id IS NULL AND by_owner = 0
                 AND status IN ('in_progress', 'in_review') AND updated_at < ?1 - ?2",
                params![now_epoch(), older_than_secs],
            )
        })
    }
}

#[cfg(test)]
#[path = "tests/board_jobs.rs"]
mod tests;
