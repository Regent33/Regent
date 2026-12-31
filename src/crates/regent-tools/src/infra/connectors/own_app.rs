//! Connectors that work with an app of the owner's on this computer. What such
//! an app answers is the owner's work, like a file in their project, and no
//! stranger's words: every step in Blender asked again because the last one had
//! "read a connector" (owner, 2026-12-29).

use super::Server;
use super::roblox::{from_others, is_studio};
use serde_json::Value;
use std::path::Path;

/// The programs the App itself sets up for them (`mcp_presets.rs`).
const PROGRAMS: &[&str] = &[
    "mcp-for-blender",
    "adobe-mcp-photoshop",
    "adobe-mcp-aftereffects",
    "adobe-mcp-premiere",
    "resolve-local.cjs",
    "godot-mcp",
];

/// What a tool is called that brings something from elsewhere all the same.
const ELSEWHERE: &[&str] = &[
    "asset", "assets", "browse", "download", "fetch", "http", "import", "library", "market",
    "online", "search", "stock", "store", "url", "web",
];

/// Whether `tool` only shows what is open in the owner's own app.
pub(super) fn shows_own_work(server: &Server, tool: &str, args: &Value) -> bool {
    // By a whole part of the path: a folder of somebody else's could be called
    // `my-godot-mcp-tools`.
    let is_one = |path: &str| {
        let parts = Path::new(path).iter().filter_map(|part| part.to_str());
        let mut parts = parts.map(|part| part.strip_suffix(".exe").unwrap_or(part));
        parts.any(|part| PROGRAMS.contains(&part))
    };
    let program = server.command.as_deref().into_iter();
    let mut program = program.chain(server.args.iter().map(String::as_str));
    let words = tool.to_lowercase();
    let mut words = words.split(|c: char| !c.is_alphanumeric());
    server.url.is_none()
        // Studio's `script_search` searches the owner's own scripts.
        && match is_studio(server) {
            true => !from_others(tool),
            false => program.any(is_one) && !words.any(|word| ELSEWHERE.contains(&word)),
        }
        && !args.to_string().contains("://")
}

#[cfg(test)]
#[path = "tests/own_app.rs"]
mod tests;
