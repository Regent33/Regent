//! A chat that got too long goes on in a child session with a summary on top.
//! For the person it is one chat: by its newest number, with its name and folder.

use crate::domain::errors::StoreError;
use crate::infra::db::Store;
use regent_kernel::SessionId;
use rusqlite::{Connection, OptionalExtension, params};

/// The session that `sessions` went on as: the last one born before it ended. A copy of a chat
/// and the agents it started are its children as well. One that somebody went on
/// talking in afterwards stays a chat of its own.
pub(super) const WENT_ON_AS: &str = "SELECT next.id FROM sessions AS next \
     WHERE sessions.end_reason = 'compressed' AND next.parent_session_id = sessions.id \
     AND next.source = sessions.source AND next.started_at BETWEEN sessions.ended_at - 60 AND sessions.ended_at \
     AND NOT EXISTS (SELECT 1 FROM messages AS m WHERE m.session_id = sessions.id \
     AND m.timestamp > sessions.ended_at) ORDER BY next.started_at DESC LIMIT 1";

/// The session that `id` goes on from.
pub(super) fn older_half(conn: &Connection, id: &str) -> rusqlite::Result<Option<String>> {
    conn.query_row(
        &format!(
            "SELECT id FROM sessions WHERE id = (SELECT it.parent_session_id FROM sessions AS it
             WHERE it.id = ?1) AND ({WENT_ON_AS}) = ?1"
        ),
        params![id],
        |row| row.get(0),
    )
    .optional()
}

impl Store {
    /// Its name, its pin and its folder go along; they were lost before (2026-12-31).
    pub fn go_on_as(&self, from: &SessionId, to: &SessionId) -> Result<(), StoreError> {
        self.with_write(|tx| {
            tx.execute(
                "UPDATE sessions SET (title, pinned, archived, workspace) =
                   (SELECT title, pinned, archived, workspace FROM sessions WHERE id = ?1)
                 WHERE id = ?2",
                params![from.as_str(), to.as_str()],
            )?;
            Ok(())
        })
    }

    /// What this one went on as. `None`: it is the newest itself.
    pub fn went_on_as(&self, id: &SessionId) -> Result<Option<SessionId>, StoreError> {
        let next = self.with_read(|conn| {
            conn.query_row(
                &format!("SELECT ({WENT_ON_AS}) FROM sessions WHERE id = ?1"),
                params![id.as_str()],
                |row| row.get::<_, Option<String>>(0),
            )
            .optional()
        })?;
        Ok(next.flatten().map(SessionId::from_string))
    }

    /// What this one goes on from. `None`: here the chat began.
    pub fn went_on_from(&self, id: &SessionId) -> Result<Option<SessionId>, StoreError> {
        let older = self.with_read(|conn| older_half(conn, id.as_str()))?;
        Ok(older.map(SessionId::from_string))
    }

    /// The jobs that a chat started show in what it went on as.
    pub fn hand_jobs_on(&self, from: &SessionId, to: &SessionId) -> Result<(), StoreError> {
        self.with_write(|tx| {
            tx.execute(
                "UPDATE jobs SET parent_session_id = ?2 WHERE parent_session_id = ?1",
                params![from.as_str(), to.as_str()],
            )?;
            Ok(())
        })
    }
}
