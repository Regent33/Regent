//! Connectors that work with an app of the owner's on this computer. What such
//! an app answers is the owner's work, like a file in their project, and no
//! stranger's words: every step in Blender asked again because the last one had
//! "read a connector" (owner, 2026-12-29).

use super::Server;
use super::roblox::{from_others, is_studio};
use serde_json::Value;
use std::path::Path;
use std::sync::LazyLock;

/// The programs the App itself sets up for them (`mcp_presets.rs`).
const PROGRAMS: &[&str] = &[
    "mcp-for-blender",
    "adobe-mcp-photoshop",
    "adobe-mcp-aftereffects",
    "adobe-mcp-premiere",
    "resolve-local.cjs",
    "godot-mcp",
    "@playcanvas",
    "fxhoudinimcp",
];

/// What a tool is called that brings something from elsewhere all the same.
const ELSEWHERE: &[&str] = &[
    "asset", "assets", "browse", "download", "fetch", "http", "import", "library", "market",
    "online", "search", "stock", "store", "url", "web",
];

/// The apps that are reached by an address on this computer (`own` on the list).
/// By name too: any program may listen at such an address.
fn is_own_address(name: &str, url: &str) -> bool {
    static LIST: LazyLock<Vec<Value>> = LazyLock::new(|| {
        let all = include_str!("../../../../../shared/contracts/mcpPresets.json");
        serde_json::from_str(all).expect("built-in list")
    });
    LIST.iter()
        .any(|preset| preset["own"] == true && preset["id"] == name && preset["target"] == url)
}

/// Whether `tool` only shows what is open in the owner's own app.
pub(super) fn shows_own_work(name: &str, server: &Server, tool: &str, args: &Value) -> bool {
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
    let is_own = match &server.url {
        Some(url) => is_own_address(name, url),
        None => program.any(is_one),
    };
    // Studio's `script_search` searches the owner's own scripts.
    let its_own = match is_studio(server) {
        true => !from_others(tool),
        false => is_own && !words.any(|word| ELSEWHERE.contains(&word)),
    };
    its_own && !args.to_string().contains("://")
}

#[cfg(test)]
#[path = "tests/own_app.rs"]
mod tests;
