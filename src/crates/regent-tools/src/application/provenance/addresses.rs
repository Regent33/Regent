//! The addresses in a call, read the way whatever goes there reads them. Split
//! from `provenance.rs` (file-size rule).

use serde_json::Value;

/// Tools that keep or show text and go nowhere with it: a list of links in a
/// file sends nothing. Any other tool may go to an address it is given.
const KEEPS: &[&str] = &[
    "write_file",
    "file_edit",
    "apply_patch",
    "read_file",
    "ls",
    "glob",
    "search_files",
    "memory",
    "memory_search",
    "session_search",
    "session_list",
    "update_persona",
    "skill_manage",
    "todo_write",
    "ask_user",
    // Looks at the addresses in a command itself (`terminal::asked`).
    "terminal",
    // The same for its command, and its page is on this computer.
    "try_page",
];

/// These take an address without its `https://`.
const TAKES_BARE: &[&str] = &["open_url", "web_fetch"];

const SCHEMES: &[&str] = &["http:", "https:", "ws:", "wss:", "ftp:"];

/// Every address in a call, whatever the tool calls it and however deep it
/// lies: a slide's picture took a conversation out as well as a link does.
///
/// All of a text that begins as an address is one, spaces too: a fetcher writes
/// them as `%20`, and one space was enough to take a diary out without a
/// question (blind test, 2026-12-28).
pub(super) fn addresses(tool: &str, args: &Value) -> Vec<String> {
    if KEEPS.contains(&tool) {
        return Vec::new();
    }
    match args {
        Value::String(text) => {
            // As a browser does: `ht\ttp:\\\\a.example` is an address.
            let text: String = text.chars().filter(|c| !"\t\r\n".contains(*c)).collect();
            let text = text.trim_matches(|c: char| c.is_whitespace() || c.is_control());
            let start = text.get(..12).unwrap_or(text).to_lowercase();
            let whole = SCHEMES.iter().any(|scheme| start.starts_with(scheme))
                || start.contains("://")
                || TAKES_BARE.contains(&tool) && text.contains('.');
            if whole {
                return vec![text.to_owned()];
            }
            // A chat app fetches a link in a message to show what is there.
            let words = text.split(|c: char| c.is_whitespace() || "\"'()<>[]".contains(c));
            let links = words.filter(|word| tool == "send_message" && word.contains("://"));
            links.map(str::to_owned).collect()
        }
        Value::Array(items) => items.iter().flat_map(|v| addresses(tool, v)).collect(),
        Value::Object(fields) => fields.values().flat_map(|v| addresses(tool, v)).collect(),
        _ => Vec::new(),
    }
}

#[cfg(test)]
#[path = "../tests/provenance_addresses.rs"]
mod tests;
