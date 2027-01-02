//! The tools a worker starts with. Each of its requests carries them all, and it
//! got every one of the 45: 12,800 tokens in front of "count to three", where a
//! chat has 4,700 (measured 2026-12-28).

use regent_tools::ToolCatalog;

/// What most work begins with. `load_tools` brings each of the others.
const AT_HAND: [&str; 11] = [
    "read_file",
    "write_file",
    "file_edit",
    "apply_patch",
    "glob",
    "search_files",
    "code_map",
    "ls",
    "terminal",
    "web_search",
    "web_fetch",
];

/// Fewer than this to put aside, and the list of them costs what it saves.
const WORTH_IT: usize = 8;

/// Puts the rest aside, for this worker alone: what it loads, no other one gets.
pub(crate) fn keep_at_hand(catalog: &mut ToolCatalog) {
    let mut rest = catalog.names();
    rest.retain(|name| !AT_HAND.contains(&name.as_str()) && name != "delegate_task");
    if rest.len() < WORTH_IT {
        return;
    }
    if let Err(error) = catalog.defer(&rest) {
        tracing::warn!(%error, "a worker starts with every tool");
    }
}
