//! Talking to a running worker: what was sent to it, and the pause it was
//! asked for. In the database, because whoever asks (the CLI, another chat)
//! is often not the process that runs the job. Same `impl Store`.
//!
//! Background jobs and agents at work on a board task look at these between
//! their steps, so only they can be sent anything.

use crate::domain::errors::StoreError;
use crate::domain::job_entities::JobMessage;
use crate::infra::db::{Store, now_epoch};
use rusqlite::params;

const LIVE_WORKER: &str =
    "id = ?1 AND kind IN ('background', 'board') AND state IN ('queued', 'running')";

impl Store {
    /// Keeps a message for a live worker. `Ok(false)`: there is none by that id.
    pub fn send_job_message(&self, id: &str, message: &JobMessage) -> Result<bool, StoreError> {
        self.with_write(|tx| {
            let sent = tx.execute(
                &format!(
                    "INSERT INTO job_messages (job_id, text, by_owner, source, sent_at)
                     SELECT id, ?2, ?3, ?4, ?5 FROM jobs WHERE {LIVE_WORKER}"
                ),
                params![
                    id,
                    message.text,
                    message.by_owner,
                    message.source,
                    now_epoch()
                ],
            )?;
            Ok(sent > 0)
        })
    }

    /// Hands over what was sent since the last time, oldest first.
    pub fn take_job_messages(&self, id: &str) -> Result<Vec<JobMessage>, StoreError> {
        let waiting: bool = self.with_read(|conn| {
            conn.query_row(
                "SELECT EXISTS (SELECT 1 FROM job_messages WHERE job_id = ?1)",
                params![id],
                |r| r.get(0),
            )
        })?;
        if !waiting {
            return Ok(Vec::new());
        }
        self.with_write(|tx| {
            let messages = tx
                .prepare(
                    "SELECT text, by_owner, source FROM job_messages WHERE job_id = ?1 ORDER BY id",
                )?
                .query_map(params![id], |r| {
                    Ok(JobMessage {
                        text: r.get(0)?,
                        by_owner: r.get(1)?,
                        source: r.get(2)?,
                    })
                })?
                .collect::<Result<Vec<_>, _>>()?;
            tx.execute("DELETE FROM job_messages WHERE job_id = ?1", params![id])?;
            Ok(messages)
        })
    }

    /// Asks a live worker to pause, or to go on. `Ok(false)`: no such worker.
    pub fn request_job_pause(&self, id: &str, pause: bool) -> Result<bool, StoreError> {
        self.with_write(|tx| {
            let changed = tx.execute(
                &format!(
                    "UPDATE jobs SET pause_requested = ?2, updated_at = ?3 WHERE {LIVE_WORKER}"
                ),
                params![id, pause, now_epoch()],
            )?;
            Ok(changed > 0)
        })
    }

    /// The worker holds still from now on.
    pub fn hold_job(&self, id: &str) -> Result<(), StoreError> {
        self.with_write(|tx| {
            tx.execute(
                "UPDATE jobs SET paused_at = ?2 WHERE id = ?1 AND paused_at IS NULL",
                params![id, now_epoch()],
            )?;
            Ok(())
        })
    }

    /// The worker goes on. Its deadline moves by as long as it held still.
    pub fn release_job(&self, id: &str) -> Result<(), StoreError> {
        self.with_write(|tx| {
            tx.execute(
                "UPDATE jobs SET deadline_at = deadline_at + (?2 - paused_at), paused_at = NULL
                 WHERE id = ?1 AND paused_at IS NOT NULL",
                params![id, now_epoch()],
            )?;
            Ok(())
        })
    }
}
