//! Storing chats from another tool, and taking an import back.

use crate::domain::errors::StoreError;
use crate::domain::import_entities::{
    IMPORTED, ImportOutcome, ImportRecord, ImportedChat, LastImport, UndoneImport,
};
use crate::infra::db::Store;
use regent_kernel::{Role, SessionId};
use rusqlite::{OptionalExtension, Transaction, params};

/// Someone went on with the chat here: it has other messages than came in, or
/// a turn ran in it. `s` is the session, `i` its row in `imported_chats`.
const CONTINUED: &str = "(s.message_count <> i.message_count \
     OR EXISTS (SELECT 1 FROM turns t WHERE t.session_id = s.id))";

/// Chats removed in one transaction, so a large undo never blocks a chat that
/// is being written meanwhile.
const UNDO_STEP: usize = 25;

impl Store {
    /// Stores `chats` in one transaction. A chat that is already here is
    /// replaced with the longer one, unless it was continued in Regent. `run`
    /// is the same for every chat of one import.
    pub fn import_chats(
        &self,
        tool: &str,
        run: f64,
        chats: &[ImportedChat],
    ) -> Result<Vec<ImportOutcome>, StoreError> {
        self.with_write(|tx| chats.iter().map(|c| store_chat(tx, tool, run, c)).collect())
    }

    /// Every chat from `tool` that is here.
    pub fn imported_chats(&self, tool: &str) -> Result<Vec<ImportRecord>, StoreError> {
        self.with_read(|conn| {
            let mut stmt = conn.prepare(&format!(
                "SELECT i.foreign_id, i.session_id, i.bytes, i.changed_at, {CONTINUED}
                 FROM imported_chats i JOIN sessions s ON s.id = i.session_id
                 WHERE i.tool = ?1"
            ))?;
            let rows = stmt.query_map(params![tool], |r| {
                Ok(ImportRecord {
                    foreign_id: r.get(0)?,
                    session_id: r.get(1)?,
                    bytes: r.get(2)?,
                    changed_at: r.get(3)?,
                    continued: r.get(4)?,
                })
            })?;
            rows.collect()
        })
    }

    /// The newest import from `tool` that can still be undone.
    pub fn last_import(&self, tool: &str) -> Result<Option<LastImport>, StoreError> {
        self.with_read(|conn| {
            conn.query_row(
                "SELECT imported_at, COUNT(*) FROM imported_chats
                 WHERE tool = ?1 AND imported_at > 0
                 GROUP BY imported_at ORDER BY imported_at DESC LIMIT 1",
                params![tool],
                |r| {
                    Ok(LastImport {
                        at: r.get(0)?,
                        chats: r.get(1)?,
                    })
                },
            )
            .optional()
        })
    }

    /// Takes the newest import from `tool` back. Chats continued in Regent
    /// stay, and no longer count as part of an import.
    pub fn undo_import(&self, tool: &str) -> Result<UndoneImport, StoreError> {
        let Some(last) = self.last_import(tool)? else {
            return Ok(UndoneImport::default());
        };
        let ids: Vec<String> = self.with_read(|conn| {
            conn.prepare(
                "SELECT session_id FROM imported_chats WHERE tool = ?1 AND imported_at = ?2",
            )?
            .query_map(params![tool, last.at], |r| r.get(0))?
            .collect()
        })?;
        let mut undone = UndoneImport::default();
        for some in ids.chunks(UNDO_STEP) {
            let gone = self.with_write(|tx| {
                let mut gone = Vec::new();
                for id in some {
                    if remove_untouched(tx, id)? {
                        gone.push(id.clone());
                    }
                }
                Ok(gone)
            })?;
            undone.kept += some.len() - gone.len();
            undone.removed.extend(gone);
        }
        Ok(undone)
    }
}

fn store_chat(
    tx: &Transaction<'_>,
    tool: &str,
    run: f64,
    chat: &ImportedChat,
) -> Result<ImportOutcome, rusqlite::Error> {
    let known: Option<(String, bool)> = tx
        .prepare_cached(&format!(
            "SELECT s.id, {CONTINUED} FROM imported_chats i JOIN sessions s ON s.id = i.session_id
             WHERE i.tool = ?1 AND i.foreign_id = ?2"
        ))?
        .query_row(params![tool, chat.foreign_id], |r| {
            Ok((r.get(0)?, r.get(1)?))
        })
        .optional()?;
    let count = chat.messages.len() as i64;
    let (id, outcome) = match known {
        Some((_, true)) => return Ok(ImportOutcome::Continued),
        Some((id, false)) => {
            tx.execute("DELETE FROM messages WHERE session_id = ?1", params![id])?;
            tx.execute(
                "UPDATE imported_chats SET bytes = ?1, changed_at = ?2, message_count = ?3
                 WHERE session_id = ?4",
                params![chat.bytes, chat.changed_at, count, id],
            )?;
            // Its name, pin and place in the archive are the owner's by now.
            tx.execute(
                "UPDATE sessions SET message_count = ?1, reviewed_message_count = ?1 WHERE id = ?2",
                params![count, id],
            )?;
            (id, ImportOutcome::Updated)
        }
        None => {
            let id = SessionId::generate().to_string();
            // It counts as reviewed: nothing is learned from text from outside.
            tx.execute(
                "INSERT INTO sessions (id, source, started_at, title, message_count,
                                       reviewed_message_count, workspace)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?5, ?6)",
                params![id, tool, chat.started_at, chat.title, count, chat.workspace],
            )?;
            tx.execute(
                "INSERT INTO imported_chats (tool, foreign_id, session_id, bytes, changed_at,
                                             project, message_count, imported_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
                params![
                    tool,
                    chat.foreign_id,
                    id,
                    chat.bytes,
                    chat.changed_at,
                    chat.project,
                    count,
                    run
                ],
            )?;
            (id, ImportOutcome::Added)
        }
    };
    let mut insert = tx.prepare_cached(
        "INSERT INTO messages (session_id, role, content, timestamp, finish_reason)
         VALUES (?1, ?2, ?3, ?4, ?5)",
    )?;
    for (role, text, at) in &chat.messages {
        insert.execute(params![id, Role::as_str(*role), text, at, IMPORTED])?;
    }
    Ok(outcome)
}

/// Removes the chat, or lets go of it when it was continued here.
fn remove_untouched(tx: &Transaction<'_>, id: &str) -> Result<bool, rusqlite::Error> {
    let continued: Option<bool> = tx
        .query_row(
            &format!(
                "SELECT {CONTINUED} FROM imported_chats i JOIN sessions s ON s.id = i.session_id
                 WHERE s.id = ?1"
            ),
            params![id],
            |r| r.get(0),
        )
        .optional()?;
    if continued == Some(false) {
        tx.execute("DELETE FROM messages WHERE session_id = ?1", params![id])?;
        // Its row in `imported_chats` goes with it.
        tx.execute("DELETE FROM sessions WHERE id = ?1", params![id])?;
        return Ok(true);
    }
    tx.execute(
        "UPDATE imported_chats SET imported_at = 0 WHERE session_id = ?1",
        params![id],
    )?;
    Ok(false)
}

#[cfg(test)]
#[path = "tests/imports.rs"]
mod tests;
