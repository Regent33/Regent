//! Chats copied in from another tool (Claude Code, Codex). Pure data; the SQL
//! is in `infra/imports.rs`.

use regent_kernel::Role;

/// The `finish_reason` of every message that was copied in. It stays with the
/// message when a chat is branched, so its words are never taken for words the
/// owner said to Regent.
pub const IMPORTED: &str = "imported";

/// `sessions.source` of a chat that was copied in.
pub const IMPORTED_SOURCES: &[&str] = &["claude-code", "codex"];

/// Whether a chat with this source came from another tool.
#[must_use]
pub fn is_imported_source(source: &str) -> bool {
    IMPORTED_SOURCES.contains(&source)
}

/// `sessions.source` of what the owner and Regent's own work wrote here.
const OWN_SOURCES: &[&str] = &[
    "deacon",
    "background",
    "cron",
    "code",
    "explore",
    "review",
    "delegate",
    "board",
    "cli",
];

/// Whether a session with this source was opened to do one piece of work: its
/// first message is that work, whoever wanted it.
#[must_use]
pub fn is_work(source: &str) -> bool {
    matches!(
        source,
        "background" | "cron" | "code" | "kanban" | "delegate" | "explore" | "review"
    )
}

/// Whether other people may have written in a chat with this source: one in a
/// chat app.
#[must_use]
pub fn is_chat_app(source: &str) -> bool {
    !OWN_SOURCES.contains(&source) && !is_imported_source(source)
}

/// One chat, ready to be stored.
#[derive(Debug, Clone, PartialEq)]
pub struct ImportedChat {
    /// The tool's own id for the chat.
    pub foreign_id: String,
    /// The file as it was when read: tells later whether it grew.
    pub bytes: i64,
    pub changed_at: f64,
    pub title: String,
    /// The folder the chat was about, and the same when it can be opened here.
    pub project: Option<String>,
    pub workspace: Option<String>,
    pub started_at: f64,
    /// Strictly user, assistant, user… with the time of each.
    pub messages: Vec<(Role, String, f64)>,
}

/// What is known about a chat that was copied in before.
#[derive(Debug, Clone, PartialEq)]
pub struct ImportRecord {
    pub foreign_id: String,
    pub session_id: String,
    pub bytes: i64,
    pub changed_at: f64,
    /// Someone went on with it in Regent, so it is theirs now.
    pub continued: bool,
}

/// What became of one chat.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImportOutcome {
    Added,
    /// It had grown, and nobody had gone on with it here.
    Updated,
    /// Left alone: it was continued in Regent.
    Continued,
}

/// The newest import from a tool that can still be taken back.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LastImport {
    pub at: f64,
    pub chats: i64,
}

/// What `undo_import` did.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct UndoneImport {
    /// The sessions that are gone.
    pub removed: Vec<String>,
    /// Chats kept because they were continued in Regent.
    pub kept: usize,
}
