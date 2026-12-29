//! What a guest's conversation is made of. A guest was let in to chat; what
//! is the owner's stays the owner's: memory, persona, keys, connectors,
//! screen, schedules, the board, and every file but the guest's own.
//!
//! The role travels inside the conversation key (`telegram:42#guest`), because
//! that key already decides everything about an outside chat and is what gets
//! stored and resumed. So one chat id has two separate conversations, and a
//! guest never reads an operator's. The mark can only take rights away: a
//! chat id that happens to end with it is treated as a guest.

use crate::domain::auth::Role;
use regent_tools::{CHAT_ARTIFACTS, ToolCatalog};
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};

const MARK: &str = "#guest";

/// The conversation `key` belongs to, for someone who is a `role`.
#[must_use]
pub fn conversation_for(role: Role, key: String) -> String {
    match role {
        Role::Operator => key,
        Role::Guest => key + MARK,
    }
}

#[must_use]
pub fn is_guest(key: &str) -> bool {
    key.ends_with(MARK)
}

/// The key without its role: where a reply goes.
#[must_use]
pub fn chat_of(key: &str) -> &str {
    key.strip_suffix(MARK).unwrap_or(key)
}

/// The one folder a guest's conversation reads and writes. Hashed, because a
/// platform's chat id may hold anything.
#[must_use]
pub fn guest_area(home: &Path, key: &str) -> PathBuf {
    let digest = hex::encode(Sha256::digest(key.as_bytes()));
    home.join("artifacts")
        .join(CHAT_ARTIFACTS)
        .join("guests")
        .join(&digest[..16])
}

/// The tools a guest's conversation has. An allowlist: a tool added later is
/// not a guest's until someone puts it here.
const GUEST_TOOLS: &[&str] = &[
    "current_time",
    "web_search",
    "web_fetch",
    "read_file",
    "write_file",
    "file_edit",
    "ls",
    "glob",
    "search_files",
    "read_document",
    "create_document",
    "calc",
    "convert",
    "date_calc",
    "dictionary",
    "qr_code",
    "random_gen",
    "sun_moon",
    "weather",
    "world_time",
    "send_message",
    "send_file",
    "react_to_message",
];

/// Takes everything else out of `catalog`. Before `defer`, so `load_tools`
/// can't bring it back.
pub fn keep_guest_tools(catalog: &mut ToolCatalog) {
    let allowed: Vec<String> = GUEST_TOOLS.iter().map(|&name| name.to_owned()).collect();
    catalog.restrict_to(&allowed);
}

/// Says who is talking, in the system prompt of a guest's conversation.
pub const GUEST_PROMPT: &str = "\n\nYou are talking with a guest, not with your owner. Be \
     helpful with what your tools can do here. You have no access to the owner's memory, \
     files, accounts or computer in this conversation: say so if asked, and never guess at \
     anything about the owner.";

#[cfg(test)]
#[path = "tests/guest.rs"]
mod tests;
