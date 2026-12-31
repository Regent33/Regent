//! Message/usage persistence for sessions. Split from `sessions.rs`
//! (file-size rule) — extension impl on the same Store.

use super::sessions::row_to_stored;
use crate::domain::entities::StoredMessage;
use crate::domain::errors::StoreError;
use crate::domain::import_entities::IMPORTED;
use crate::infra::db::{Store, now_epoch};
use crate::infra::usage_days::{Used, count_today};
use regent_kernel::{ChatMessage, SessionId};
use rusqlite::{OptionalExtension, params};

impl Store {
    /// Appends one message and bumps the session counter. Returns the row id.
    pub fn append_message(
        &self,
        session_id: &SessionId,
        message: &ChatMessage,
        token_count: Option<i64>,
        finish_reason: Option<&str>,
    ) -> Result<i64, StoreError> {
        let tool_calls_json =
            if message.tool_calls.is_empty() {
                None
            } else {
                Some(serde_json::to_string(&message.tool_calls).map_err(|e| {
                    StoreError::CorruptRow(format!("tool_calls serialization: {e}"))
                })?)
            };
        self.with_write(|tx| {
            tx.execute(
                "INSERT INTO messages (session_id, role, content, tool_call_id, tool_calls,
                                       tool_name, reasoning, timestamp, token_count, finish_reason,
                                       reasoning_ms)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
                params![
                    session_id.as_str(),
                    message.role.as_str(),
                    message.content,
                    message.tool_call_id,
                    tool_calls_json,
                    message.tool_name,
                    message.reasoning,
                    now_epoch(),
                    token_count,
                    finish_reason,
                    message.reasoning_ms,
                ],
            )?;
            let row_id = tx.last_insert_rowid();
            tx.execute(
                "UPDATE sessions SET message_count = message_count + 1 WHERE id = ?1",
                params![session_id.as_str()],
            )?;
            Ok(row_id)
        })
    }

    /// Adds an answer to its chat and to today (`usage_days.rs`). One whose
    /// tokens nobody reported is counted as such, so zero never implies the
    /// provider positively reported zero tokens.
    pub fn record_usage(&self, session_id: &SessionId, used: &Used) -> Result<(), StoreError> {
        self.with_write(|tx| {
            tx.execute(
                "UPDATE sessions SET input_tokens = input_tokens + ?1,
                        output_tokens = output_tokens + ?2,
                        api_call_count = api_call_count + 1,
                        unreported_usage_calls = unreported_usage_calls + ?3
                 WHERE id = ?4",
                params![
                    used.input,
                    used.output,
                    used.unreported(),
                    session_id.as_str()
                ],
            )?;
            count_today(tx, session_id.as_str(), used)
        })
    }

    /// Tool invocations in the last `days` days, counted by tool name —
    /// derived from the messages ledger (tool-result rows carry `tool_name`),
    /// so usage-earned tool tiering (SPL §3.5) needs no separate counter table
    /// or write path.
    pub fn tool_use_counts(
        &self,
        days: f64,
    ) -> Result<std::collections::HashMap<String, u32>, StoreError> {
        self.with_read(|conn| {
            let mut stmt = conn.prepare(
                "SELECT tool_name, COUNT(*) FROM messages
                 WHERE role = 'tool' AND tool_name IS NOT NULL AND timestamp > ?1
                 GROUP BY tool_name",
            )?;
            let rows = stmt.query_map(params![now_epoch() - days * 86_400.0], |r| {
                Ok((r.get::<_, String>(0)?, r.get::<_, u32>(1)?))
            })?;
            rows.collect()
        })
    }

    /// Assistant turns in the last `days` days — the denominator tool residency
    /// is priced against.
    ///
    /// A raw use count cannot say whether a tool is worth its schema: 21 uses is
    /// a lot in a hundred turns and nothing in four thousand. Measured here, one
    /// month of real use ran 4,152 turns, which made `create_document` cost
    /// ~6.2M tokens of residency to serve those 21 calls. Answers copied in from
    /// another tool don't count: Regent's tools had no part in them.
    pub fn assistant_turns(&self, days: f64) -> Result<u32, StoreError> {
        self.with_read(|conn| {
            conn.query_row(
                "SELECT COUNT(*) FROM messages WHERE role = 'assistant' AND timestamp > ?1
                   AND finish_reason IS NOT ?2",
                params![now_epoch() - days * 86_400.0, IMPORTED],
                |r| r.get(0),
            )
        })
    }

    /// The number of the chat's newest row, or 0: whether anything came into it,
    /// without reading it.
    pub fn newest_message(&self, session_id: &SessionId) -> Result<i64, StoreError> {
        self.with_read(|conn| {
            conn.query_row(
                "SELECT COALESCE(MAX(id), 0) FROM messages WHERE session_id = ?1",
                params![session_id.as_str()],
                |r| r.get(0),
            )
        })
    }

    /// Reconstructs the conversation in append order (for transcript replay).
    pub fn get_conversation(
        &self,
        session_id: &SessionId,
    ) -> Result<Vec<StoredMessage>, StoreError> {
        let exists: Option<String> = self.with_read(|conn| {
            conn.query_row(
                "SELECT id FROM sessions WHERE id = ?1",
                params![session_id.as_str()],
                |r| r.get(0),
            )
            .optional()
        })?;
        if exists.is_none() {
            return Err(StoreError::UnknownSession(session_id.to_string()));
        }
        self.with_read(|conn| {
            let mut stmt = conn.prepare(
                "SELECT id, role, content, tool_call_id, tool_calls, tool_name, reasoning,
                        timestamp, finish_reason, reasoning_ms
                 FROM messages WHERE session_id = ?1 ORDER BY id",
            )?;
            let rows = stmt.query_map(params![session_id.as_str()], row_to_stored)?;
            rows.collect()
        })
    }

    /// What the person said first in this chat.
    pub fn opening_words(&self, session_id: &str) -> Result<Option<String>, StoreError> {
        self.with_read(|conn| {
            let mut stmt = conn.prepare_cached(
                "SELECT content FROM messages
                 WHERE session_id = ?1 AND role = 'user' ORDER BY id LIMIT 1",
            )?;
            let mut rows = stmt.query(params![session_id])?;
            Ok(rows.next()?.map(|row| row.get(0)).transpose()?.flatten())
        })
    }

    /// Deletes this session's messages from row `from_id` on (`/undo`,
    /// `/retry`) and returns how many went. Search forgets them through the
    /// `messages_fts` delete trigger.
    pub fn truncate_conversation(
        &self,
        session_id: &SessionId,
        from_id: i64,
    ) -> Result<usize, StoreError> {
        self.with_write(|tx| {
            let removed = tx.execute(
                "DELETE FROM messages WHERE session_id = ?1 AND id >= ?2",
                params![session_id.as_str(), from_id],
            )?;
            tx.execute(
                "UPDATE sessions SET message_count = MAX(0, message_count - ?1) WHERE id = ?2",
                params![removed as i64, session_id.as_str()],
            )?;
            Ok(removed)
        })
    }

    /// Record a successful provider call that is not owned by an agent
    /// session (for example Distiller or Mixture-of-Models work).
    pub fn record_unscoped_usage(&self, used: &Used) -> Result<(), StoreError> {
        self.with_write(|tx| {
            tx.execute(
                "UPDATE usage_totals SET input_tokens = input_tokens + ?1,
                        output_tokens = output_tokens + ?2,
                        api_call_count = api_call_count + 1,
                        unreported_usage_calls = unreported_usage_calls + ?3
                 WHERE id = 1",
                params![used.input, used.output, used.unreported()],
            )?;
            count_today(tx, "", used)
        })
    }
}

#[cfg(test)]
#[path = "tests/session_messages.rs"]
mod tests;
