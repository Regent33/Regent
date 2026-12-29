//! Declarative schema + version-gated migrations (the split: column
//! adds are declarative via `IF NOT EXISTS`/reconcile, data/FTS changes go
//! through the numbered chain).

pub const SCHEMA_VERSION: i64 = 12;

/// v8 → v9: retro-stamp the agent's own `background_task` children.
///
/// They were born with source `deacon` — indistinguishable from a chat a person
/// opened — so every session rail listed them ("deacon · 44e848"), which read as
/// Regent starting conversations with itself. New ones are stamped at birth;
/// this is for the ones already on disk. Nothing is deleted: the sessions stay
/// listable, they just stop posing as user chats.
///
/// Matched on the wrapper the tool itself writes (see
/// `SessionManager::run_detached_task`), anchored with `LIKE 'text%'` so it can
/// only ever match a message that STARTS with it — a person quoting the phrase
/// mid-sentence is not caught. Idempotent: re-running matches nothing, because
/// the first pass already moved every row off `deacon`.
pub const MIGRATE_V9_BACKGROUND_SOURCE: &str = "\
UPDATE sessions SET source = 'background' WHERE source = 'deacon' AND EXISTS ( \
  SELECT 1 FROM messages m WHERE m.session_id = sessions.id AND m.role = 'user' \
  AND m.content LIKE '[Background job — no user is present%' \
)";

/// v10 → v11: old totals did not account for every successful provider call
/// (notably compaction summaries and budget wrap-up). The exact missing count
/// cannot be reconstructed, so mark those totals unverified instead of
/// inventing precision. Idempotent for interrupted upgrades.
pub const MIGRATE_V11_USAGE_GAPS: &str = "\
UPDATE usage_totals SET legacy_unverified = 1 \
WHERE id = 1 AND legacy_unverified = 0";

/// Columns added after a table first shipped. Applied by reconcile on every
/// open (idempotent), so plain column adds never need a numbered migration.
pub const RECONCILE_COLUMNS: &[(&str, &str, &str)] = &[
    // (table, column, declaration) — v2: frozen system prompt per session.
    ("sessions", "system_prompt", "TEXT"),
    // Session organization (rename/pin/archive) — additive flags, default off
    // so every existing session lists exactly as before.
    ("sessions", "pinned", "INTEGER NOT NULL DEFAULT 0"),
    ("sessions", "archived", "INTEGER NOT NULL DEFAULT 0"),
    // ADR-038: birth prompt profile ("light"/"full"; NULL = pre-P1 session)
    // and the moment a light session escalated to full (NULL = never did).
    // The escalation-rate report reads these — silent escalation drift is the
    // documented production failure mode the telemetry exists to catch.
    ("sessions", "profile", "TEXT"),
    ("sessions", "escalated_at", "REAL"),
    // Durable learning-loop cursor. A review may only advance this after its
    // tool writes and final response succeed; resume then retries any tail
    // left by an interrupted/failed reviewer instead of silently skipping it.
    (
        "sessions",
        "reviewed_message_count",
        "INTEGER NOT NULL DEFAULT 0",
    ),
    // Usage totals remain provider-reported facts. A completed response that
    // omitted usage increments this counter instead of masquerading as a
    // genuine zero-token call.
    (
        "sessions",
        "unreported_usage_calls",
        "INTEGER NOT NULL DEFAULT 0",
    ),
    // The project folder a Desktop coding session opened, so resuming it after
    // a restart re-opens the same tree. NULL = no override: the session runs in
    // the deacon's own cwd, which is every CLI/platform/background session and
    // was the only behavior before this column existed.
    ("sessions", "workspace", "TEXT"),
    // What wrote part of what this session was asked ("a web page"), when it
    // wasn't the owner. NULL = they wrote it all, as far as is known.
    ("sessions", "outside", "TEXT"),
    // Cross-process ownership of one learning review. Two deacons share one
    // Regent home (the CLI spawns one per command beside the voice server's
    // long-lived one), so an in-memory mutex fences nothing: both processes
    // reviewed the same parent range and paid for two model calls. The claim is
    // token-fenced so a stale owner cannot renew, release, or finish a
    // successor's lease. NULL on every column = unclaimed, which is exactly the
    // behavior of every row written before these columns existed. A crashed
    // owner cannot release, so `review_claim_until` is what lets a successor
    // retry safely.
    ("sessions", "review_claim_token", "TEXT"),
    ("sessions", "review_claim_start", "INTEGER"),
    ("sessions", "review_claim_end", "INTEGER"),
    ("sessions", "review_claim_until", "REAL"),
    // W9: proof-of-life for a running attempt, refreshed by whichever process
    // is actually driving it. Boot recovery interrupts only attempts whose
    // lease has expired — without this it interrupted ALL of them, so a second
    // deacon (the CLI spawns one per command, beside the voice server's
    // long-lived one) marked another process's healthy jobs as interrupted.
    // NULL = written before this column existed: treated as expired, which is
    // exactly the old behavior for old rows.
    ("job_attempts", "heartbeat_at", "REAL"),
    // How long the model thought before this message. NULL = nobody listened.
    ("messages", "reasoning_ms", "INTEGER"),
];

pub const SCHEMA_SQL: &str = r#"
CREATE TABLE IF NOT EXISTS sessions (
    id TEXT PRIMARY KEY,
    source TEXT NOT NULL,
    model TEXT,
    system_prompt TEXT,
    parent_session_id TEXT REFERENCES sessions(id),
    started_at REAL NOT NULL,
    ended_at REAL,
    end_reason TEXT,
    title TEXT,
    pinned INTEGER NOT NULL DEFAULT 0,
    archived INTEGER NOT NULL DEFAULT 0,
    message_count INTEGER NOT NULL DEFAULT 0,
    reviewed_message_count INTEGER NOT NULL DEFAULT 0,
    input_tokens INTEGER NOT NULL DEFAULT 0,
    output_tokens INTEGER NOT NULL DEFAULT 0,
    api_call_count INTEGER NOT NULL DEFAULT 0,
    unreported_usage_calls INTEGER NOT NULL DEFAULT 0
);
CREATE INDEX IF NOT EXISTS idx_sessions_started ON sessions(started_at DESC);
CREATE INDEX IF NOT EXISTS idx_sessions_parent ON sessions(parent_session_id);

-- Successful provider calls not owned by an agent session (for example the
-- Distiller and MoM), plus one honest legacy-coverage flag for upgraded DBs.
CREATE TABLE IF NOT EXISTS usage_totals (
    id INTEGER PRIMARY KEY CHECK (id = 1),
    input_tokens INTEGER NOT NULL DEFAULT 0,
    output_tokens INTEGER NOT NULL DEFAULT 0,
    api_call_count INTEGER NOT NULL DEFAULT 0,
    unreported_usage_calls INTEGER NOT NULL DEFAULT 0,
    legacy_unverified INTEGER NOT NULL DEFAULT 0
);
INSERT OR IGNORE INTO usage_totals (id) VALUES (1);

-- One line per day, chat, model and kind of work (`usage_days.rs`). It
-- stays when the chat is deleted: the tokens were used.
CREATE TABLE IF NOT EXISTS usage_days (
    day TEXT NOT NULL,
    session TEXT NOT NULL,
    model TEXT NOT NULL,
    kind TEXT NOT NULL,
    calls INTEGER NOT NULL,
    input INTEGER NOT NULL,
    cached INTEGER NOT NULL,
    output INTEGER NOT NULL,
    priced INTEGER NOT NULL,
    cost_nanos INTEGER NOT NULL,
    PRIMARY KEY (day, session, model, kind)
);

CREATE TABLE IF NOT EXISTS messages (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    session_id TEXT NOT NULL REFERENCES sessions(id),
    role TEXT NOT NULL,
    content TEXT,
    tool_call_id TEXT,
    tool_calls TEXT,
    tool_name TEXT,
    reasoning TEXT,
    timestamp REAL NOT NULL,
    token_count INTEGER,
    finish_reason TEXT
);
CREATE INDEX IF NOT EXISTS idx_messages_session ON messages(session_id, timestamp);
-- "What did I most recently DO." Every other read path over messages is either
-- relevance-ranked (search_messages, ORDER BY rank) or metadata-only
-- (session_list), so nothing could answer "the last website we pulled up" even
-- though the URL was sitting in a tool result. Partial: tool rows are a small
-- fraction of messages, so this stays cheap on the store's hottest write path.
CREATE INDEX IF NOT EXISTS idx_messages_tool_recent
    ON messages(timestamp DESC) WHERE tool_name IS NOT NULL;

CREATE VIRTUAL TABLE IF NOT EXISTS messages_fts USING fts5(
    content, tool_name, tool_calls
);

CREATE TRIGGER IF NOT EXISTS messages_fts_insert AFTER INSERT ON messages BEGIN
    INSERT INTO messages_fts(rowid, content, tool_name, tool_calls)
    VALUES (new.id, COALESCE(new.content, ''), COALESCE(new.tool_name, ''),
            COALESCE(new.tool_calls, ''));
END;

CREATE TRIGGER IF NOT EXISTS messages_fts_delete AFTER DELETE ON messages BEGIN
    DELETE FROM messages_fts WHERE rowid = old.id;
END;

CREATE TRIGGER IF NOT EXISTS messages_fts_update AFTER UPDATE ON messages BEGIN
    DELETE FROM messages_fts WHERE rowid = old.id;
    INSERT INTO messages_fts(rowid, content, tool_name, tool_calls)
    VALUES (new.id, COALESCE(new.content, ''), COALESCE(new.tool_name, ''),
            COALESCE(new.tool_calls, ''));
END;

CREATE TABLE IF NOT EXISTS turns (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    session_id TEXT NOT NULL REFERENCES sessions(id),
    model TEXT,
    api_calls INTEGER NOT NULL DEFAULT 0,
    outcome TEXT NOT NULL,
    error TEXT,
    started_at REAL NOT NULL,
    ended_at REAL NOT NULL
);
CREATE INDEX IF NOT EXISTS idx_turns_session ON turns(session_id, started_at);

-- Graph memory (v3): entities, facts, preferences, episodes — one graph,
-- provenance-tagged, FTS-indexed. See docs/proposal §5 and ADR-006.
CREATE TABLE IF NOT EXISTS nodes (
    id TEXT PRIMARY KEY,
    kind TEXT NOT NULL,
    name TEXT NOT NULL,
    content TEXT NOT NULL,
    provenance TEXT NOT NULL,
    trust REAL NOT NULL DEFAULT 0.5,
    session_id TEXT,
    created_at REAL NOT NULL,
    updated_at REAL NOT NULL,
    ttl_expires_at REAL,
    access_count INTEGER NOT NULL DEFAULT 0,
    last_accessed_at REAL,
    content_hash TEXT NOT NULL UNIQUE
);
CREATE INDEX IF NOT EXISTS idx_nodes_kind ON nodes(kind, created_at);
CREATE INDEX IF NOT EXISTS idx_nodes_kind_name ON nodes(kind, name);

CREATE TABLE IF NOT EXISTS edges (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    src TEXT NOT NULL REFERENCES nodes(id),
    dst TEXT NOT NULL REFERENCES nodes(id),
    relation TEXT NOT NULL,
    weight REAL NOT NULL DEFAULT 1.0,
    provenance TEXT NOT NULL DEFAULT 'agent_inferred',
    created_at REAL NOT NULL,
    UNIQUE(src, dst, relation)
);
CREATE INDEX IF NOT EXISTS idx_edges_src ON edges(src);
CREATE INDEX IF NOT EXISTS idx_edges_dst ON edges(dst);

-- Vector lane (v4): one embedding per node, keyed by the model that produced
-- it. Brute-force cosine in Rust (regent-store::vector_search) — superior to a
-- C ANN index at personal-agent scale; swappable to vec0 later. ON DELETE
-- CASCADE keeps embeddings in lockstep with node lifecycle. See ADR-013.
CREATE TABLE IF NOT EXISTS node_embeddings (
    node_id TEXT PRIMARY KEY REFERENCES nodes(id) ON DELETE CASCADE,
    model_id TEXT NOT NULL,
    dim INTEGER NOT NULL,
    vector BLOB NOT NULL,
    created_at REAL NOT NULL
);
CREATE INDEX IF NOT EXISTS idx_node_embeddings_model ON node_embeddings(model_id);

CREATE VIRTUAL TABLE IF NOT EXISTS nodes_fts USING fts5(name, content);

CREATE TRIGGER IF NOT EXISTS nodes_fts_insert AFTER INSERT ON nodes BEGIN
    INSERT INTO nodes_fts(rowid, name, content) VALUES (new.rowid, new.name, new.content);
END;

CREATE TRIGGER IF NOT EXISTS nodes_fts_delete AFTER DELETE ON nodes BEGIN
    DELETE FROM nodes_fts WHERE rowid = old.rowid;
END;

CREATE TRIGGER IF NOT EXISTS nodes_fts_update AFTER UPDATE ON nodes BEGIN
    DELETE FROM nodes_fts WHERE rowid = old.rowid;
    INSERT INTO nodes_fts(rowid, name, content) VALUES (new.rowid, new.name, new.content);
END;

-- Write-approval staging (v5): long-term memory writes proposed by the agent
-- wait here until a human approves them (security §10.2/§10.5). Each row holds
-- everything add_node needs to commit on approval. See docs/p4-memory-retrieval-design §4.
CREATE TABLE IF NOT EXISTS pending_memory_writes (
    id TEXT PRIMARY KEY,
    kind TEXT NOT NULL,
    name TEXT NOT NULL,
    content TEXT NOT NULL,
    provenance TEXT NOT NULL,
    trust REAL NOT NULL,
    session_id TEXT,
    ttl_secs REAL,
    created_at REAL NOT NULL
);
CREATE INDEX IF NOT EXISTS idx_pending_writes_created ON pending_memory_writes(created_at);

-- Kanban board (v6): the shared work board for multi-agent orchestration
-- (P6). A dispatcher hands `todo` tasks to worker profiles, which claim them
-- atomically. Board-scoped so tenants/projects stay isolated. See next-steps §P6.
CREATE TABLE IF NOT EXISTS kanban_tasks (
    id TEXT PRIMARY KEY,
    board TEXT NOT NULL,
    title TEXT NOT NULL,
    description TEXT NOT NULL DEFAULT '',
    status TEXT NOT NULL DEFAULT 'todo',
    assignee TEXT,
    created_at REAL NOT NULL,
    updated_at REAL NOT NULL
);
CREATE INDEX IF NOT EXISTS idx_kanban_board_status ON kanban_tasks(board, status, created_at);

-- Board config (v7): each board declares how finished work reaches `done` —
-- 'human' (a person approves), 'agent' (a reviewer agent judges), or 'auto'
-- (self-approve). Boards with no row default to 'human', so existing tasks are
-- unaffected. `reviewer_agent` names the profile used when policy = 'agent'.
-- See next-steps §P6 and the review-before-done flow.
CREATE TABLE IF NOT EXISTS boards (
    board TEXT PRIMARY KEY,
    review_policy TEXT NOT NULL DEFAULT 'human',
    reviewer_agent TEXT,
    created_at REAL NOT NULL
);

-- Conversation→session map (v8): binds a platform conversation key
-- (e.g. `slack:C123`, `discord:456`) to a Regent session, so a chat surface
-- keeps one continuous session across messages instead of starting fresh each
-- time. See P5 webhook ingress.
CREATE TABLE IF NOT EXISTS conversation_sessions (
    conversation_key TEXT PRIMARY KEY,
    session_id TEXT NOT NULL,
    created_at REAL NOT NULL
);

-- Persona (v9): the agent's soul + the user's profile, stored in the DB rather
-- than plaintext files under $REGENT_HOME (security). `key` is 'soul' or
-- 'about'; both rows are seeded empty on open so they always exist + are
-- editable via `regent soul` / `regent about` and a future agent tool.
CREATE TABLE IF NOT EXISTS persona (
    key TEXT PRIMARY KEY,
    content TEXT NOT NULL DEFAULT '',
    updated_at REAL NOT NULL
);

-- Named agents (v10): persistent, reusable agent definitions — a name, a role
-- description, a system prompt, and optional model / tool allow-list. A kanban
-- task assigned to <name> is worked by that agent (the board dispatcher resolves
-- assignee -> definition). Additive: `CREATE TABLE IF NOT EXISTS`, no migration.
-- `tools` is a CSV allow-list; NULL = the full catalog. `model` NULL = inherit.
CREATE TABLE IF NOT EXISTS agents (
    name TEXT PRIMARY KEY,
    description TEXT NOT NULL DEFAULT '',
    system_prompt TEXT NOT NULL DEFAULT '',
    model TEXT,
    tools TEXT,
    created_at REAL NOT NULL,
    updated_at REAL NOT NULL
);

CREATE TABLE IF NOT EXISTS schema_version (version INTEGER NOT NULL);
"#;
