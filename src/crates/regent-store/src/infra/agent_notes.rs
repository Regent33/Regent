//! What each named agent remembers (ADR-054): a few short notes of its own,
//! read before every task. Never the owner's memory, never another agent's.

use crate::domain::board_entities::{AgentNote, NewNote, NoteSource};
use crate::domain::errors::StoreError;
use crate::infra::db::{Store, now_epoch};
use rusqlite::{OptionalExtension, Transaction, params};

/// All kept notes of one agent, in characters. They ride every one of its
/// tasks (about 700 tokens when full), so they stay few.
pub const NOTES_LIMIT: usize = 2_000;
/// One note: a fact, not a report.
pub const NOTE_LIMIT: usize = 400;
/// How many may wait for the owner at once.
const WAITING_LIMIT: usize = 10;

const COLUMNS: &str = "id, content, source, about, outside, asks, created_at";

fn refused(why: impl Into<String>) -> StoreError {
    StoreError::Board(why.into())
}

fn row_to_note(row: &rusqlite::Row<'_>) -> Result<AgentNote, rusqlite::Error> {
    Ok(AgentNote {
        id: row.get(0)?,
        content: row.get(1)?,
        source: row.get(2)?,
        about: row.get(3)?,
        outside: row.get(4)?,
        asks: row.get(5)?,
        created_at: row.get(6)?,
    })
}

/// One line without spare spaces, or why it can't be a note.
fn checked(content: &str) -> Result<String, StoreError> {
    let line = content.split_whitespace().collect::<Vec<_>>().join(" ");
    let long = line.chars().count();
    if long == 0 {
        return Err(refused("there is nothing to remember in that"));
    }
    if long > NOTE_LIMIT {
        return Err(refused(format!(
            "a note has at most {NOTE_LIMIT} characters, and this has {long}: say it shorter"
        )));
    }
    if let Some(marker) = regent_kernel::first_injection_marker(&line) {
        return Err(refused(format!(
            "not saved: it reads like an instruction planted to take the agent over \
             ('{marker}'). Say it in other words if you meant it"
        )));
    }
    Ok(line)
}

/// Whether `more` characters still fit beside what `agent` keeps.
fn room(tx: &Transaction<'_>, agent: &str, more: usize) -> Result<bool, rusqlite::Error> {
    let used: i64 = tx.query_row(
        "SELECT COALESCE(SUM(LENGTH(content)), 0) FROM agent_notes WHERE agent = ?1 AND asks = 0",
        params![agent],
        |r| r.get(0),
    )?;
    Ok(usize::try_from(used).unwrap_or(0) + more <= NOTES_LIMIT)
}

fn full(agent: &str) -> StoreError {
    refused(format!(
        "{agent}'s memory is full ({NOTES_LIMIT} characters): forget something first"
    ))
}

impl Store {
    /// Keeps a note, or lays it before the owner when it came from outside.
    /// The same words twice are one note; said by the owner, a waiting one is
    /// settled. Returns its id.
    pub fn add_agent_note(&self, note: &NewNote) -> Result<i64, StoreError> {
        let content = checked(&note.content)?;
        if self.find_agent(&note.agent)?.is_none() {
            return Err(refused(format!("there is no agent named '{}'", note.agent)));
        }
        let asks = note.outside.is_some() && note.source == NoteSource::Task;
        let long = content.chars().count();
        self.with_write(|tx| {
            let same: Option<(i64, bool)> = tx
                .query_row(
                    "SELECT id, asks FROM agent_notes WHERE agent = ?1 AND LOWER(content) = LOWER(?2)",
                    params![note.agent, content],
                    |r| Ok((r.get(0)?, r.get(1)?)),
                )
                .optional()?;
            // Only the owner settles a waiting note: its agent writing the same
            // words again, in a task without a page, is not a yes.
            let settles = matches!(same, Some((_, true))) && note.source != NoteSource::Task;
            if let Some((id, _)) = same.filter(|_| !settles) {
                return Ok(Ok(id));
            }
            if !asks && !room(tx, &note.agent, long)? {
                return Ok(Err(full(&note.agent)));
            }
            if let Some((id, _)) = same {
                tx.execute("UPDATE agent_notes SET asks = 0 WHERE id = ?1", params![id])?;
                return Ok(Ok(id));
            }
            let waiting: i64 = tx.query_row(
                "SELECT COUNT(*) FROM agent_notes WHERE agent = ?1 AND asks = 1",
                params![note.agent],
                |r| r.get(0),
            )?;
            if asks && usize::try_from(waiting).unwrap_or(0) >= WAITING_LIMIT {
                return Ok(Err(refused("enough notes wait for the owner already")));
            }
            tx.execute(
                "INSERT INTO agent_notes (agent, content, source, about, outside, asks, created_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
                params![
                    note.agent, content, note.source.as_str(), note.about, note.outside, asks, now_epoch()
                ],
            )?;
            Ok(Ok(tx.last_insert_rowid()))
        })?
    }

    /// Everything about one agent's memory, newest first, waiting ones too.
    pub fn agent_notes(&self, agent: &str) -> Result<Vec<AgentNote>, StoreError> {
        self.with_read(|conn| {
            let mut stmt = conn.prepare(&format!(
                "SELECT {COLUMNS} FROM agent_notes WHERE agent = ?1 ORDER BY id DESC"
            ))?;
            stmt.query_map(params![agent], row_to_note)?.collect()
        })
    }

    /// What `agent` reads before a task, oldest first: the order never changes
    /// by itself, so a provider's cache of the prompt holds.
    pub fn kept_notes(&self, agent: &str) -> Result<Vec<String>, StoreError> {
        let mut notes = self.agent_notes(agent)?;
        notes.retain(|note| !note.asks);
        Ok(notes.iter().rev().map(AgentNote::line).collect())
    }

    /// The owner's yes to a waiting note. False when `agent` has no such one.
    pub fn keep_agent_note(&self, agent: &str, id: i64) -> Result<bool, StoreError> {
        self.with_write(|tx| {
            let long: Option<i64> = tx
                .query_row(
                    "SELECT LENGTH(content) FROM agent_notes WHERE agent = ?1 AND id = ?2 AND asks = 1",
                    params![agent, id],
                    |r| r.get(0),
                )
                .optional()?;
            let Some(long) = long else { return Ok(Ok(false)) };
            if !room(tx, agent, usize::try_from(long).unwrap_or(0))? {
                return Ok(Err(full(agent)));
            }
            tx.execute("UPDATE agent_notes SET asks = 0 WHERE id = ?1", params![id])?;
            Ok(Ok(true))
        })?
    }

    pub fn forget_agent_note(&self, agent: &str, id: i64) -> Result<bool, StoreError> {
        self.with_write(|tx| {
            let sql = "DELETE FROM agent_notes WHERE agent = ?1 AND id = ?2";
            Ok(tx.execute(sql, params![agent, id])? > 0)
        })
    }

    /// Forgets everything `agent` knows; returns how many notes that were.
    pub fn forget_agent_notes(&self, agent: &str) -> Result<usize, StoreError> {
        self.with_write(|tx| tx.execute("DELETE FROM agent_notes WHERE agent = ?1", params![agent]))
    }

    /// How many notes each agent keeps, and how many wait for the owner.
    pub fn count_agent_notes(&self) -> Result<Vec<(String, i64, i64)>, StoreError> {
        self.with_read(|conn| {
            let mut stmt = conn.prepare(
                "SELECT agent, SUM(asks = 0), SUM(asks) FROM agent_notes GROUP BY agent",
            )?;
            stmt.query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?
                .collect()
        })
    }

    /// Whether `agent` learns from its tasks, and whether it may read what
    /// Regent knows about the owner. `None` leaves a switch as it is.
    pub fn set_agent_memory(
        &self,
        agent: &str,
        learns: Option<bool>,
        reads_owner: Option<bool>,
    ) -> Result<(), StoreError> {
        self.with_write(|tx| {
            tx.execute(
                "UPDATE agents SET learns = COALESCE(?2, learns),
                 reads_owner = COALESCE(?3, reads_owner) WHERE name = ?1",
                params![agent, learns, reads_owner],
            )?;
            Ok(())
        })
    }
}

#[cfg(test)]
#[path = "tests/agent_notes.rs"]
mod tests;
