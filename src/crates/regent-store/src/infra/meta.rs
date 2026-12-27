use crate::domain::entities::{INTERNAL_SESSION_SOURCES, SessionMeta, TurnRecord};
use crate::domain::errors::StoreError;
use crate::infra::db::Store;
use regent_kernel::SessionId;
use rusqlite::{OptionalExtension, params};

// last_activity_at is computed rather than stored: multi-turn surfaces such as
// Butler keep one session active long enough that start time is not recency.
const SESSION_COLUMNS: &str = "id, source, model, system_prompt, parent_session_id, started_at, \
     ended_at, end_reason, message_count, input_tokens, output_tokens, api_call_count, \
     title, pinned, archived, COALESCE((SELECT MAX(m.timestamp) FROM messages m \
     WHERE m.session_id = sessions.id), started_at) AS last_activity_at";

fn row_to_meta(row: &rusqlite::Row<'_>) -> Result<SessionMeta, rusqlite::Error> {
    Ok(SessionMeta {
        id: row.get(0)?,
        source: row.get(1)?,
        model: row.get(2)?,
        system_prompt: row.get(3)?,
        parent_session_id: row.get(4)?,
        started_at: row.get(5)?,
        ended_at: row.get(6)?,
        end_reason: row.get(7)?,
        message_count: row.get(8)?,
        input_tokens: row.get(9)?,
        output_tokens: row.get(10)?,
        api_call_count: row.get(11)?,
        title: row.get(12)?,
        pinned: row.get(13)?,
        archived: row.get(14)?,
        last_activity_at: row.get(15)?,
    })
}

impl Store {
    pub fn session_meta(&self, id: &SessionId) -> Result<SessionMeta, StoreError> {
        let meta = self.with_read(|conn| {
            conn.query_row(
                &format!("SELECT {SESSION_COLUMNS} FROM sessions WHERE id = ?1"),
                params![id.as_str()],
                row_to_meta,
            )
            .optional()
        })?;
        meta.ok_or_else(|| StoreError::UnknownSession(id.to_string()))
    }

    /// Returns the most recently active sessions (newest first). Long-lived
    /// keyed conversations such as Butler must rise when a new turn lands.
    /// Archived sessions are included — the surface filters them; the query
    /// stays lazy so nothing that used to appear silently drops out.
    pub fn list_sessions(&self, limit: usize) -> Result<Vec<SessionMeta>, StoreError> {
        self.with_read(|conn| {
            let mut stmt = conn.prepare(&format!(
                "SELECT {SESSION_COLUMNS} FROM sessions ORDER BY last_activity_at DESC LIMIT ?1"
            ))?;
            let rows = stmt.query_map(params![limit as i64], row_to_meta)?;
            rows.collect()
        })
    }

    /// The newest chats a person had, as [`SessionMeta::is_user_facing`] has
    /// it, but counted by the database: after a limit on all sessions, Regent's
    /// own runs left no room for older chats.
    pub fn list_chats(&self, limit: usize) -> Result<Vec<SessionMeta>, StoreError> {
        let internal = INTERNAL_SESSION_SOURCES.join("','");
        self.with_read(|conn| {
            let mut stmt = conn.prepare(&format!(
                "SELECT {SESSION_COLUMNS} FROM sessions
                 WHERE message_count > 0 AND source NOT IN ('{internal}')
                 ORDER BY last_activity_at DESC LIMIT ?1"
            ))?;
            let rows = stmt.query_map(params![limit as i64], row_to_meta)?;
            rows.collect()
        })
    }

    /// Sets (or clears) a session's human title. Returns whether the row exists.
    pub fn rename_session(&self, id: &SessionId, title: Option<&str>) -> Result<bool, StoreError> {
        self.with_write(|tx| {
            Ok(tx.execute(
                "UPDATE sessions SET title = ?1 WHERE id = ?2",
                params![title, id.as_str()],
            )? > 0)
        })
    }

    /// Pins/unpins a session. Returns whether the row exists.
    pub fn set_session_pinned(&self, id: &SessionId, pinned: bool) -> Result<bool, StoreError> {
        self.with_write(|tx| {
            Ok(tx.execute(
                "UPDATE sessions SET pinned = ?1 WHERE id = ?2",
                params![pinned, id.as_str()],
            )? > 0)
        })
    }

    /// Archives/unarchives a session. Returns whether the row exists.
    pub fn set_session_archived(&self, id: &SessionId, archived: bool) -> Result<bool, StoreError> {
        self.with_write(|tx| {
            Ok(tx.execute(
                "UPDATE sessions SET archived = ?1 WHERE id = ?2",
                params![archived, id.as_str()],
            )? > 0)
        })
    }

    /// Permanently removes a session and all its history (messages + turns).
    /// `messages_fts` is cleaned by the AFTER DELETE trigger on `messages`.
    /// Returns whether the session row existed.
    pub fn delete_session(&self, id: &SessionId) -> Result<bool, StoreError> {
        self.with_write(|tx| {
            tx.execute(
                "DELETE FROM messages WHERE session_id = ?1",
                params![id.as_str()],
            )?;
            tx.execute(
                "DELETE FROM turns WHERE session_id = ?1",
                params![id.as_str()],
            )?;
            let removed = tx.execute("DELETE FROM sessions WHERE id = ?1", params![id.as_str()])?;
            Ok(removed > 0)
        })
    }

    pub fn turns_for_session(&self, id: &SessionId) -> Result<Vec<TurnRecord>, StoreError> {
        self.with_read(|conn| {
            let mut stmt = conn.prepare(
                "SELECT model, api_calls, outcome, error, started_at, ended_at
                 FROM turns WHERE session_id = ?1 ORDER BY id",
            )?;
            let rows = stmt.query_map(params![id.as_str()], |row| {
                Ok(TurnRecord {
                    model: row.get(0)?,
                    api_calls: row.get(1)?,
                    outcome: row.get(2)?,
                    error: row.get(3)?,
                    started_at: row.get(4)?,
                    ended_at: row.get(5)?,
                })
            })?;
            rows.collect()
        })
    }
}

#[cfg(test)]
mod tests {
    use crate::Store;
    use regent_kernel::SessionId;

    fn seed(store: &Store, id: &str) -> SessionId {
        let sid = SessionId::from_string(id);
        store.create_session(&sid, "cli", None, None, None).unwrap();
        sid
    }

    #[test]
    fn rename_pin_archive_roundtrip_through_list() {
        let store = Store::open_in_memory().unwrap();
        let sid = seed(&store, "sess-1");

        // Defaults: no title, not pinned, not archived.
        let meta = store.session_meta(&sid).unwrap();
        assert_eq!(meta.title, None);
        assert!(!meta.pinned && !meta.archived);

        assert!(store.rename_session(&sid, Some("My chat")).unwrap());
        assert!(store.set_session_pinned(&sid, true).unwrap());
        assert!(store.set_session_archived(&sid, true).unwrap());

        // Roundtrip through list_sessions (the RPC read path).
        let listed = store.list_sessions(20).unwrap();
        let row = listed.iter().find(|m| m.id == "sess-1").unwrap();
        assert_eq!(row.title.as_deref(), Some("My chat"));
        assert!(row.pinned && row.archived, "archived rows still list");

        // Unknown session → false, no error.
        assert!(
            !store
                .rename_session(&SessionId::from_string("nope"), Some("x"))
                .unwrap()
        );
    }

    #[test]
    fn active_keyed_session_rises_above_newer_but_idle_session() {
        let store = Store::open_in_memory().unwrap();
        let butler = seed(&store, "sess-butler");
        let idle = seed(&store, "sess-idle");

        // Butler can live for the entire voice-server process. A fresh turn in
        // that old keyed session must make it visible at the top of the rail.
        store
            .append_message(
                &butler,
                &regent_kernel::ChatMessage::user("new voice turn"),
                None,
                None,
            )
            .unwrap();

        let listed = store.list_sessions(20).unwrap();
        assert_eq!(listed[0].id, butler.to_string());
        assert!(listed[0].last_activity_at >= listed[0].started_at);
        assert!(listed.iter().any(|session| session.id == idle.to_string()));
    }

    #[test]
    fn an_old_chat_is_listed_however_many_runs_of_regents_own_came_after() {
        let store = Store::open_in_memory().unwrap();
        let said = regent_kernel::ChatMessage::user("hello");
        let chat = seed(&store, "sess-chat");
        store.append_message(&chat, &said, None, None).unwrap();
        for n in 0..5 {
            let id = SessionId::from_string(format!("sess-review-{n}"));
            store
                .create_session(&id, "review", None, None, None)
                .unwrap();
            store.append_message(&id, &said, None, None).unwrap();
        }
        seed(&store, "sess-never-used");
        let listed = store.list_chats(2).unwrap();
        let ids: Vec<&str> = listed.iter().map(|s| s.id.as_str()).collect();
        assert_eq!(ids, ["sess-chat"]);
        assert!(listed.iter().all(crate::SessionMeta::is_user_facing));
    }

    #[test]
    fn delete_removes_session_and_history() {
        let store = Store::open_in_memory().unwrap();
        let sid = seed(&store, "sess-del");
        store
            .append_message(&sid, &regent_kernel::ChatMessage::user("hello"), None, None)
            .unwrap();

        assert!(store.delete_session(&sid).unwrap());
        assert!(store.session_meta(&sid).is_err(), "session row gone");
        assert!(store.get_conversation(&sid).is_err(), "history gone");
        // Deleting again is a no-op (already removed).
        assert!(!store.delete_session(&sid).unwrap());
    }
}
