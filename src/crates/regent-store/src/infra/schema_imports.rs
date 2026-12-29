//! Which chats came from another tool, and from which file. Applied like the
//! job tables: `IF NOT EXISTS`, so it needs no numbered migration.

pub const IMPORTS_SCHEMA_SQL: &str = r#"
-- One row per chat copied in from Claude Code or Codex. `message_count` is how
-- many messages came in: a session with another number was continued here and
-- is never overwritten or taken back. `imported_at` is the same for every chat
-- of one run, so that run can be undone; 0 = no longer part of one.
CREATE TABLE IF NOT EXISTS imported_chats (
    tool TEXT NOT NULL,
    foreign_id TEXT NOT NULL,
    session_id TEXT NOT NULL UNIQUE REFERENCES sessions(id) ON DELETE CASCADE,
    bytes INTEGER NOT NULL,
    changed_at REAL NOT NULL,
    project TEXT,
    message_count INTEGER NOT NULL,
    imported_at REAL NOT NULL,
    PRIMARY KEY (tool, foreign_id)
);
"#;
