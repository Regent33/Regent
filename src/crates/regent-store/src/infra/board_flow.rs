//! A card's way over the board: handed to an agent, started, stopped, looked at
//! and sent back (ADR-054). The plain columns and the atomic claim are in
//! `kanban.rs`; what a run is doing is in the job ledger.

use crate::domain::board_entities::KanbanTaskRow;
use crate::domain::errors::StoreError;
use crate::infra::db::{Store, now_epoch};
use crate::infra::kanban::{COLUMNS, FROM, row_to_task};
use rusqlite::params;

/// The same agent already works on another card.
const BUSY: &str = "EXISTS (SELECT 1 FROM kanban_tasks o JOIN jobs oj ON oj.id = o.job_id
    WHERE o.status = 'in_progress' AND oj.state = 'running' AND o.assignee IS t.assignee)";

impl Store {
    /// The card's words or its result may come from `from`. The first one stays.
    pub fn card_heard(&self, id: &str, from: &str) -> Result<(), StoreError> {
        self.with_write(|tx| {
            tx.execute(
                "UPDATE kanban_tasks SET outside = COALESCE(outside, ?2) WHERE id = ?1",
                params![id, from],
            )?;
            Ok(())
        })
    }

    /// A card, handed to `agent` if one is named. `by_owner`: a person wrote it.
    pub fn create_card(
        &self,
        (id, board): (&str, &str),
        (title, description): (&str, &str),
        agent: Option<&str>,
        by_owner: bool,
    ) -> Result<(), StoreError> {
        self.with_write(|tx| {
            tx.execute(
                "INSERT INTO kanban_tasks
                 (id, board, title, description, status, assignee, by_owner, created_at, updated_at)
                 VALUES (?1, ?2, ?3, ?4, 'todo', ?5, ?6, ?7, ?7)",
                params![id, board, title, description, agent, by_owner, now_epoch()],
            )?;
            Ok(())
        })
    }

    /// The cards to start now: one for each agent that is free, oldest first.
    /// `all` is false while agents don't work by themselves: then only those
    /// somebody started by hand. One that nobody has is the owner's own to-do,
    /// and stays theirs until they start it.
    pub fn next_cards(&self, board: &str, all: bool) -> Result<Vec<KanbanTaskRow>, StoreError> {
        let waiting = self.with_read(|conn| {
            let mut stmt = conn.prepare(&format!(
                "SELECT {COLUMNS} {FROM} WHERE t.board = ?1 AND t.status = 'todo'
                 AND NOT t.archived AND (t.wanted OR (?2 AND t.assignee IS NOT NULL)) AND NOT {BUSY} ORDER BY t.created_at, t.id"
            ))?;
            stmt.query_map(params![board, all], row_to_task)?
                .collect::<Result<Vec<_>, _>>()
        })?;
        let mut seen = std::collections::HashSet::new();
        Ok(waiting
            .into_iter()
            .filter(|card| seen.insert(card.assignee.clone()))
            .collect())
    }

    /// Asks for a card to be done now. False when it isn't waiting.
    pub fn want_card(&self, id: &str) -> Result<bool, StoreError> {
        self.change_card(
            "UPDATE kanban_tasks SET status = 'todo', wanted = 1, updated_at = ?2
             WHERE id = ?1 AND status IN ('todo', 'blocked') AND NOT archived",
            id,
        )
    }

    /// Not now after all: it waits again. False when nobody had started it.
    pub fn leave_card(&self, id: &str) -> Result<bool, StoreError> {
        self.change_card(
            "UPDATE kanban_tasks SET wanted = 0, updated_at = ?2
             WHERE id = ?1 AND status = 'todo' AND wanted = 1",
            id,
        )
    }

    /// Back to its agent with what was wrong, and started again. False while it
    /// is being worked on. `by_owner`: these are a person's words; a card a
    /// model wrote into is no longer the owner's alone.
    pub fn send_card_back(
        &self,
        id: &str,
        words: &str,
        by_owner: bool,
    ) -> Result<bool, StoreError> {
        self.with_write(|tx| {
            let changed = tx.execute(
                "UPDATE kanban_tasks
                 SET status = 'todo', wanted = 1, feedback = ?3, by_owner = by_owner AND ?4,
                     updated_at = ?2
                 WHERE id = ?1 AND status IN ('in_review', 'blocked', 'done')",
                params![id, now_epoch(), words, by_owner],
            )?;
            Ok(changed > 0)
        })
    }

    /// Corrects what a card asks for; `None` leaves that part as it is.
    /// `by_owner`: as in [`Store::send_card_back`].
    pub fn edit_card(
        &self,
        id: &str,
        (title, description): (Option<&str>, Option<&str>),
        by_owner: bool,
    ) -> Result<bool, StoreError> {
        self.with_write(|tx| {
            let changed = tx.execute(
                "UPDATE kanban_tasks
                 SET title = COALESCE(?3, title), description = COALESCE(?4, description),
                     by_owner = by_owner AND ?5, updated_at = ?2
                 WHERE id = ?1",
                params![id, now_epoch(), title, description, by_owner],
            )?;
            Ok(changed > 0)
        })
    }

    /// Puts a card away, or back into the column it stood in. False when it is there
    /// already, or while an agent works on it. Nobody waits for one that is away.
    pub fn archive_card(&self, id: &str, away: bool) -> Result<bool, StoreError> {
        self.with_write(|tx| {
            let changed = tx.execute(
                "UPDATE kanban_tasks SET archived = ?3, wanted = 0, updated_at = ?2
                 WHERE id = ?1 AND archived != ?3 AND NOT EXISTS
                 (SELECT 1 FROM jobs WHERE jobs.id = job_id AND jobs.state = 'running')",
                params![id, now_epoch(), away],
            )?;
            Ok(changed > 0)
        })
    }

    /// What was put away, the latest first.
    pub fn archived_cards(&self, board: &str) -> Result<Vec<KanbanTaskRow>, StoreError> {
        self.with_read(|conn| {
            let mut stmt = conn.prepare(&format!(
                "SELECT {COLUMNS} {FROM} WHERE t.board = ?1 AND t.archived
                 ORDER BY t.updated_at DESC, t.id"
            ))?;
            stmt.query_map(params![board], row_to_task)?.collect()
        })
    }

    /// Takes a card off the board. Its run stays in the job ledger.
    pub fn drop_card(&self, id: &str) -> Result<bool, StoreError> {
        self.with_write(|tx| {
            Ok(tx.execute("DELETE FROM kanban_tasks WHERE id = ?1", params![id])? > 0)
        })
    }

    /// Ties a card to the run that works on it.
    pub fn set_card_job(&self, id: &str, job: &str) -> Result<(), StoreError> {
        self.with_write(|tx| {
            tx.execute(
                "UPDATE kanban_tasks SET job_id = ?2 WHERE id = ?1",
                params![id, job],
            )?;
            Ok(())
        })
    }

    /// Cards whose run ended without anybody moving them (Regent was closed)
    /// stood in "working on it" forever. They are blocked, so the owner sees
    /// them and can start them again. One a person moved there stays there.
    pub fn block_lost_cards(&self, grace_secs: f64) -> Result<usize, StoreError> {
        self.with_write(|tx| {
            tx.execute(
                "UPDATE kanban_tasks AS t SET status = 'blocked', updated_at = ?1
                 WHERE status = 'in_progress' AND job_id IN (SELECT id FROM jobs
                   WHERE state NOT IN ('queued', 'running') AND updated_at >= t.updated_at
                   AND updated_at < ?1 - ?2)",
                params![now_epoch(), grace_secs],
            )
        })
    }

    /// A card the chat worked on itself, when its turn is over: done, or not
    /// done after all. One made just for that turn goes; another waits again.
    /// Nothing happens to a card that meanwhile went elsewhere.
    pub fn settle_own_card(
        &self,
        id: &str,
        answer: Option<&str>,
        made: bool,
    ) -> Result<bool, StoreError> {
        const OWN: &str = "id = ?1 AND job_id IS NULL AND status IN ('in_progress', 'in_review')";
        self.with_write(|tx| {
            let set = "UPDATE kanban_tasks SET outcome = ?3, updated_at = ?2, status =";
            let sql = match (answer, made) {
                (Some(_), _) => format!("{set} 'done' WHERE {OWN}"),
                (None, true) => {
                    format!("DELETE FROM kanban_tasks WHERE {OWN} AND ?2 > 0 AND ?3 IS NULL")
                }
                (None, false) => format!("{set} 'todo' WHERE {OWN}"),
            };
            Ok(tx.execute(&sql, params![id, now_epoch(), answer])? > 0)
        })
    }

    fn change_card(&self, sql: &str, id: &str) -> Result<bool, StoreError> {
        self.with_write(|tx| Ok(tx.execute(sql, params![id, now_epoch()])? > 0))
    }
}

#[cfg(test)]
#[path = "tests/board_flow.rs"]
mod tests;
