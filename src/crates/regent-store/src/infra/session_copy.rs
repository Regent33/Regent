//! `/branch`: a second session with the same history.

use crate::domain::errors::StoreError;
use crate::infra::db::{Store, now_epoch};
use regent_kernel::SessionId;
use rusqlite::{OptionalExtension, params};

impl Store {
    /// `from` wrote part of what this session was asked. The first one stays.
    pub fn session_heard(&self, id: &SessionId, from: &str) -> Result<(), StoreError> {
        self.with_write(|tx| {
            tx.execute(
                "UPDATE sessions SET outside = COALESCE(outside, ?2) WHERE id = ?1",
                params![id.as_str(), from],
            )?;
            Ok(())
        })
    }

    /// What wrote part of it, and the session's source; `None` when the owner
    /// wrote it all. A look back at a chat begins with that chat's text.
    pub fn session_outside(&self, id: &SessionId) -> Result<Option<(String, String)>, StoreError> {
        self.with_read(|conn| {
            conn.query_row(
                "SELECT COALESCE(outside, 'an earlier chat'), source FROM sessions
                 WHERE id = ?1 AND (outside IS NOT NULL OR source = 'review')",
                params![id.as_str()],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .optional()
        })
    }

    /// Copies `from` and its saved messages into a new session `to`. Its token
    /// counts start at zero (they were spent once) and its history counts as
    /// reviewed, so nothing is learned from it twice.
    pub fn copy_session(
        &self,
        from: &SessionId,
        to: &SessionId,
        title: Option<&str>,
    ) -> Result<(), StoreError> {
        let copied = self.with_write(|tx| {
            let copied = tx.execute(
                "INSERT INTO sessions (id, source, model, system_prompt, started_at, title,
                                       message_count, reviewed_message_count, profile,
                                       escalated_at, workspace, outside)
                 SELECT ?1, source, model, system_prompt, ?2, ?3,
                        message_count, message_count, profile, escalated_at, workspace,
                        outside
                 FROM sessions WHERE id = ?4",
                params![to.as_str(), now_epoch(), title, from.as_str()],
            )?;
            tx.execute(
                "INSERT INTO messages (session_id, role, content, tool_call_id, tool_calls,
                                       tool_name, reasoning, timestamp, token_count,
                                       finish_reason, reasoning_ms)
                 SELECT ?1, role, content, tool_call_id, tool_calls, tool_name, reasoning,
                        timestamp, token_count, finish_reason, reasoning_ms
                 FROM messages WHERE session_id = ?2 ORDER BY id",
                params![to.as_str(), from.as_str()],
            )?;
            Ok(copied)
        })?;
        if copied == 0 {
            return Err(StoreError::UnknownSession(from.to_string()));
        }
        Ok(())
    }
}

#[cfg(test)]
#[path = "tests/session_copy.rs"]
mod tests;
