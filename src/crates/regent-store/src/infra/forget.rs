//! Deleting a chat: what Regent kept of it for himself goes too.

use crate::domain::errors::StoreError;
use crate::infra::db::Store;
use regent_kernel::SessionId;
use rusqlite::params;

/// The source of the review after a chat; its first message is a copy of it.
const REVIEW: &str = "review";

impl Store {
    /// Notes whose copy the review `review` holds, for the day `chat` is deleted.
    pub fn review_is_of(&self, review: &SessionId, chat: &SessionId) -> Result<(), StoreError> {
        self.rename_session(review, Some(&title_of(chat)))
            .map(|_| ())
    }

    /// Permanently removes a session and all its history (messages + turns),
    /// the reviews made of it and the episode remembered of it. A chat that
    /// went on from it (compaction) stays. `messages_fts` is cleaned by the
    /// AFTER DELETE trigger on `messages`. Returns whether the session existed.
    pub fn delete_session(&self, id: &SessionId) -> Result<bool, StoreError> {
        self.with_write(|tx| {
            let mut gone: Vec<String> = tx
                .prepare("SELECT id FROM sessions WHERE source = ?1 AND title = ?2")?
                .query_map(params![REVIEW, title_of(id)], |row| row.get(0))?
                .collect::<Result<_, _>>()?;
            gone.push(id.to_string());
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

fn title_of(chat: &SessionId) -> String {
    format!("Review of {chat}")
}

#[cfg(test)]
#[path = "tests/forget.rs"]
mod tests;
