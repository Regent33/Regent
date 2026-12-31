//! Deleting a chat: what Regent kept of it for himself goes too.

use super::sessions::row_to_stored;
use crate::domain::entities::StoredMessage;
use crate::domain::errors::StoreError;
use crate::infra::db::Store;
use crate::infra::went_on::older_half;
use regent_kernel::SessionId;
use rusqlite::params;

/// The source of the review after a chat; its first message is a copy of it.
const REVIEW: &str = "review";

/// The source of the sessions that code for a chat.
const CODE: &str = "code";

impl Store {
    /// Notes whose copy the review `review` holds, for the day `chat` is deleted.
    pub fn review_is_of(&self, review: &SessionId, chat: &SessionId) -> Result<(), StoreError> {
        self.rename_session(review, Some(&title_of(chat.as_str())))
            .map(|_| ())
    }

    /// Notes that the session `work` codes for `chat`.
    pub fn work_is_for(&self, work: &SessionId, chat: &str) -> Result<(), StoreError> {
        self.with_write(|tx| {
            tx.execute(
                "UPDATE sessions SET parent_session_id = ?1 WHERE id = ?2",
                params![chat, work.as_str()],
            )?;
            Ok(())
        })
    }

    /// What was coded for `chat` between two of its rows. A session that got
    /// too long goes on in a child, with copies of its last rows.
    pub fn work_between(
        &self,
        chat: &SessionId,
        after: i64,
        before: i64,
    ) -> Result<Vec<StoredMessage>, StoreError> {
        self.with_read(|conn| {
            let mut stmt = conn.prepare_cached(
                "WITH RECURSIVE work(id) AS (
                     SELECT id FROM sessions WHERE parent_session_id = ?1 AND source = ?2
                     UNION
                     SELECT s.id FROM sessions s JOIN work ON s.parent_session_id = work.id
                 )
                 SELECT id, role, content, tool_call_id, tool_calls, tool_name, reasoning,
                        timestamp, finish_reason, reasoning_ms
                 FROM messages
                 WHERE session_id IN (SELECT id FROM work) AND id > ?3 AND id < ?4 ORDER BY id",
            )?;
            let rows =
                stmt.query_map(params![chat.as_str(), CODE, after, before], row_to_stored)?;
            rows.collect()
        })
    }

    /// Permanently removes a session and all its history (messages + turns),
    /// the reviews made of it, what was coded for it and the episode remembered of it, and the
    /// same of the older part it goes on from (compaction). What went on from it stays. `messages_fts` is cleaned by the
    /// AFTER DELETE trigger on `messages`. Returns whether the session existed.
    pub fn delete_session(&self, id: &SessionId) -> Result<bool, StoreError> {
        self.with_write(|tx| {
            let (mut gone, mut half) = (Vec::<String>::new(), Some(id.to_string()));
            while let Some(id) = half {
                half = older_half(tx, &id)?;
                let its = tx
                    .prepare(
                        "SELECT id FROM sessions WHERE source = ?1 AND title = ?2
                         UNION SELECT id FROM sessions WHERE source = ?3 AND parent_session_id = ?4",
                    )?
                    .query_map(params![REVIEW, title_of(&id), CODE, id], |row| row.get(0))?
                    .collect::<Result<Vec<_>, _>>()?;
                gone.splice(0..0, its.into_iter().chain([id]));
            }
            let mut removed = 0;
            for id in &gone {
                const EPISODE: &str =
                    "SELECT id FROM nodes WHERE kind = 'episode' AND session_id = ?1";
                for sql in [
                    &format!("DELETE FROM edges WHERE src IN ({EPISODE}) OR dst IN ({EPISODE})"),
                    "DELETE FROM nodes WHERE kind = 'episode' AND session_id = ?1",
                    "DELETE FROM messages WHERE session_id = ?1",
                    "DELETE FROM turns WHERE session_id = ?1",
                    "UPDATE sessions SET parent_session_id = NULL WHERE parent_session_id = ?1",
                ] {
                    tx.execute(sql, params![id])?;
                }
                removed = tx.execute("DELETE FROM sessions WHERE id = ?1", params![id])?;
            }
            Ok(removed > 0)
        })
    }
}

fn title_of(chat: &str) -> String {
    format!("Review of {chat}")
}

#[cfg(test)]
#[path = "tests/forget.rs"]
mod tests;
