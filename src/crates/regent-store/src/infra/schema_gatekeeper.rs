//! The v12 Gatekeeper-layer decision ledger (ADR-047). Split from `schema.rs`
//! like the job ledger and applied as its own `IF NOT EXISTS` batch by
//! `Store::open`, so it needs no numbered migration: an older database simply
//! gains the table.

pub const GATEKEEPER_SCHEMA_SQL: &str = r#"
-- One row per Gatekeeper decision: what was asked, who answered, what it said,
-- what it cost. It is the egress record too: `state_fields` + `state_sha256`
-- say WHAT left the machine without storing the words. `state_json` (the
-- already-redacted state) is written only when the owner turns on
-- `gatekeeper.keep_state_locally`. Rows stay local and are purged after
-- `gatekeeper.retention_days`.
--
-- `model_requested` vs `model_answered` catches a silent version change behind
-- a pinned id; `question_set_version` ties every answer to the exact wording
-- and option count it was given, because confidence depends on both.
-- `session_id`, `turn_id`, `language`, `threshold_json`, `action`, `explored`,
-- `grant_id` and the label columns are filled by the decisions that need them
-- (turn setup, computer-use grants, the eval set); a connection test leaves
-- them NULL.
CREATE TABLE IF NOT EXISTS gatekeeper_decisions (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    ts REAL NOT NULL,
    session_id TEXT,
    turn_id TEXT,
    kind TEXT NOT NULL,
    mode TEXT NOT NULL,
    backend TEXT,
    model_requested TEXT,
    model_answered TEXT,
    question_set_version TEXT NOT NULL,
    state_sha256 TEXT NOT NULL,
    state_bytes INTEGER NOT NULL DEFAULT 0,
    state_fields TEXT NOT NULL DEFAULT '[]',
    state_json TEXT,
    language TEXT,
    answers_json TEXT,
    threshold_json TEXT,
    action TEXT,
    explored INTEGER NOT NULL DEFAULT 0,
    fallback_reason TEXT,
    error TEXT,
    latency_ms INTEGER NOT NULL DEFAULT 0,
    input_tokens INTEGER NOT NULL DEFAULT 0,
    cost_usd REAL NOT NULL DEFAULT 0,
    grant_id TEXT,
    label TEXT,
    label_source TEXT
);
CREATE INDEX IF NOT EXISTS idx_gatekeeper_decisions_ts ON gatekeeper_decisions(ts);
"#;
