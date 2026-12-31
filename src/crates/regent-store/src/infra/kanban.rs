//! Kanban board persistence — the shared work board for multi-agent
//! orchestration. Dumb CRUD with one critical invariant: claiming is **atomic**
//! (a single conditional UPDATE) so two workers never grab the same task. All
//! board *policy* (who dispatches, failure auto-block) lives above this layer.

use crate::domain::board_entities::KanbanTaskRow;
use crate::domain::errors::StoreError;
use crate::infra::db::{Store, now_epoch};
use rusqlite::{OptionalExtension, params};

pub(crate) const COLUMNS: &str = "t.id, t.board, t.title, t.description, t.status, t.assignee, \
    t.created_at, t.updated_at, t.by_owner, t.wanted, t.feedback, t.job_id, \
    COALESCE(j.state = 'running', 0), j.last_activity, COALESCE(j.result, t.outcome), \
    CASE t.status WHEN 'blocked' THEN COALESCE(t.why, j.error) ELSE j.error END, t.outside";
/// A card with its latest run.
pub(crate) const FROM: &str = "FROM kanban_tasks t LEFT JOIN jobs j ON j.id = t.job_id";

pub(crate) fn row_to_task(row: &rusqlite::Row<'_>) -> Result<KanbanTaskRow, rusqlite::Error> {
    Ok(KanbanTaskRow {
        id: row.get(0)?,
        board: row.get(1)?,
        title: row.get(2)?,
        description: row.get(3)?,
        status: row.get(4)?,
        assignee: row.get(5)?,
        created_at: row.get(6)?,
        updated_at: row.get(7)?,
        by_owner: row.get(8)?,
        wanted: row.get(9)?,
        feedback: row.get(10)?,
        job_id: row.get(11)?,
        running: row.get(12)?,
        activity: row.get(13)?,
        result: row.get(14)?,
        error: row.get(15)?,
        outside: row.get(16)?,
    })
}

impl Store {
    /// Adds a task in the `todo` column.
    pub fn create_task(
        &self,
        id: &str,
        board: &str,
        title: &str,
        description: &str,
    ) -> Result<(), StoreError> {
        self.create_card((id, board), (title, description), None, false)
    }

    /// Tasks on a board, optionally filtered by status, oldest first. Those in the
    /// archive are in [`Store::archived_cards`].
    pub fn list_tasks(
        &self,
        board: &str,
        status: Option<&str>,
    ) -> Result<Vec<KanbanTaskRow>, StoreError> {
        self.with_read(|conn| match status {
            Some(status) => {
                let mut stmt = conn.prepare(&format!(
                    "SELECT {COLUMNS} {FROM} WHERE t.board = ?1 AND t.status = ?2
                     AND NOT t.archived ORDER BY t.created_at, t.id"
                ))?;
                stmt.query_map(params![board, status], row_to_task)?
                    .collect()
            }
            None => {
                let mut stmt = conn.prepare(&format!(
                    "SELECT {COLUMNS} {FROM} WHERE t.board = ?1 AND NOT t.archived
                     ORDER BY t.created_at, t.id"
                ))?;
                stmt.query_map(params![board], row_to_task)?.collect()
            }
        })
    }

    pub fn find_task(&self, id: &str) -> Result<Option<KanbanTaskRow>, StoreError> {
        self.with_read(|conn| {
            conn.query_row(
                &format!("SELECT {COLUMNS} {FROM} WHERE t.id = ?1"),
                params![id],
                row_to_task,
            )
            .optional()
        })
    }

    /// Atomically claims a `todo` task (→ `in_progress`). Returns false if the
    /// task was already claimed/gone — the race-free guard that stops two
    /// workers taking the same task. A pre-set assignee (e.g. a named agent the
    /// task was assigned to) is preserved via COALESCE; only an unassigned task
    /// takes `claimer` as its assignee.
    pub fn claim_task(&self, id: &str, claimer: &str) -> Result<bool, StoreError> {
        self.with_write(|tx| {
            let changed = tx.execute(
                "UPDATE kanban_tasks
                 SET status = 'in_progress', assignee = COALESCE(assignee, ?1), wanted = 0,
                     updated_at = ?2
                 WHERE id = ?3 AND status = 'todo' AND NOT archived",
                params![claimer, now_epoch(), id],
            )?;
            Ok(changed > 0)
        })
    }

    /// Hands a waiting or blocked task to `assignee` (e.g. a named agent; empty:
    /// to nobody) WITHOUT starting it, so the board dispatcher can claim and run
    /// it as that agent. Returns false for any other task (or none).
    pub fn assign_task(&self, id: &str, assignee: &str) -> Result<bool, StoreError> {
        self.with_write(|tx| {
            let changed = tx.execute(
                "UPDATE kanban_tasks SET assignee = NULLIF(?1, ''), updated_at = ?2
                 WHERE id = ?3 AND status IN ('todo', 'blocked')",
                params![assignee, now_epoch(), id],
            )?;
            Ok(changed > 0)
        })
    }

    /// Moves a task to a new status unconditionally. Returns false if the task
    /// doesn't exist.
    pub fn set_task_status(&self, id: &str, status: &str) -> Result<bool, StoreError> {
        self.with_write(|tx| {
            let changed = tx.execute(
                "UPDATE kanban_tasks SET status = ?1, why = NULL, updated_at = ?2 WHERE id = ?3",
                params![status, now_epoch(), id],
            )?;
            Ok(changed > 0)
        })
    }

    /// Atomically moves a task `from` → `to` only if it's currently in `from`.
    /// Returns false when the precondition doesn't hold (wrong column, or the
    /// task is gone) — enforces the workflow (e.g. approve only from review).
    pub fn transition_task(&self, id: &str, from: &str, to: &str) -> Result<bool, StoreError> {
        self.with_write(|tx| {
            let changed = tx.execute(
                "UPDATE kanban_tasks SET status = ?1, updated_at = ?2 WHERE id = ?3 AND status = ?4",
                params![to, now_epoch(), id, from],
            )?;
            Ok(changed > 0)
        })
    }
}

#[cfg(test)]
#[path = "kanban_tests.rs"]
mod tests;
