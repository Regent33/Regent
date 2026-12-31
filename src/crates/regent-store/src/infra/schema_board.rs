//! What a named agent remembers, and what a card on the board knows about its
//! last run (ADR-054). Split from `schema.rs` for the file-size rule; applied
//! by `Store::open` like the job tables, so it needs no numbered migration.

pub const BOARD_SCHEMA_SQL: &str = r#"
-- One short fact each, read by its agent before every task. `source` is who it
-- came from: 'owner' wrote it, 'sent_back' is what the owner said when a task
-- came back, 'task' the agent learned itself; `about` is that task's title.
-- `outside` names what the agent had read by then ("a web page"), if anything:
-- such a note waits (`asks`) until the owner says yes.
CREATE TABLE IF NOT EXISTS agent_notes (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    agent TEXT NOT NULL,
    content TEXT NOT NULL,
    source TEXT NOT NULL,
    about TEXT,
    outside TEXT,
    asks INTEGER NOT NULL DEFAULT 0,
    created_at REAL NOT NULL
);
CREATE INDEX IF NOT EXISTS idx_agent_notes_agent ON agent_notes(agent, id);
"#;

pub const BOARD_RECONCILE_COLUMNS: &[(&str, &str, &str)] = &[
    // The owner wrote this card, not a model that may have read a page.
    ("kanban_tasks", "by_owner", "INTEGER NOT NULL DEFAULT 0"),
    // Started by hand: it runs also while agents don't work by themselves.
    ("kanban_tasks", "wanted", "INTEGER NOT NULL DEFAULT 0"),
    // What the owner said when they sent it back.
    ("kanban_tasks", "feedback", "TEXT"),
    // Its latest run, in `jobs`: what it is doing, and what came of it.
    ("kanban_tasks", "job_id", "TEXT"),
    // What was read from outside before somebody wrote its words or its result
    // ("a web page"), if anything: whoever reads the card has read that.
    ("kanban_tasks", "outside", "TEXT"),
    // What stops a blocked card, in the words of whoever blocked it.
    ("kanban_tasks", "why", "TEXT"),
    // What the chat said when its own work on the card was done.
    ("kanban_tasks", "outcome", "TEXT"),
    // Put away: off the board and out of every agent's reach, in the column it
    // stood in, until somebody puts it back.
    ("kanban_tasks", "archived", "INTEGER NOT NULL DEFAULT 0"),
    ("agents", "learns", "INTEGER NOT NULL DEFAULT 1"),
    ("agents", "reads_owner", "INTEGER NOT NULL DEFAULT 0"),
];
