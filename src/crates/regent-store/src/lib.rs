//! regent-store — single-file SQLite persistence (canonical
//! `shared/infrastructure/storage`): WAL mode, sessions, full message
//! history, FTS5 search, turns ledger, and the graph-memory tables.
//!
//! Clean-architecture internal layout: `domain/` holds row entities and
//! typed errors (pure data); `infra/` holds the connection policy, schema,
//! and every SQL implementation. Memory *semantics* live in `regent-graph`.
//!
//! The API is synchronous by design; async callers wrap calls in
//! `tokio::task::spawn_blocking` (the agent does this in one place).

pub mod domain;
pub mod infra;

pub use domain::board_entities::{AgentNote, KanbanTaskRow, NewNote, NoteSource};
pub use domain::entities::{
    AgentRow, BoardRow, EdgeRow, InsightsRollup, NeighborRow, NodeRow, PendingWriteRow,
    RecentAction, ReviewClaimOutcome, ReviewLease, ReviewPolicy, SearchHit, SessionMeta,
    SessionMixReport, SourceMix, StoredMessage, TurnRecord, WindowMessage,
};
pub use domain::errors::StoreError;
pub use domain::gatekeeper_entities::{GatekeeperDecisionRow, GatekeeperStats};
pub use domain::import_entities::{
    IMPORTED, IMPORTED_SOURCES, ImportOutcome, ImportRecord, ImportedChat, LastImport,
    UndoneImport, is_chat_app, is_imported_source, is_work,
};
pub use infra::agent_notes::NOTES_LIMIT;
pub use infra::db::{Store, now_epoch};
pub use infra::persona::{ABOUT_SECTIONS, is_valid_persona_key, persona_budget};
pub use infra::profiles::{DEFAULT_PROFILE, is_valid_profile_name};
pub use infra::search::natural_fts_query;
pub use infra::usage_days::{Ever, UsageBy, UsageOf, UsageSum, Used};
