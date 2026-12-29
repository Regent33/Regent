//! A3/A4 replay: recorded `memory` / `update_persona` calls run again through
//! the real executors on an in-memory store. Ignored, because its input is an
//! export of the owner's own calls (`scripts/dev/export_failed_calls.py`, into
//! a scratch folder). That data is never committed: the repo is public.
//!
//!   REGENT_REPLAY_FILE=<scratch>/calls.jsonl \
//!     cargo test -p regent-tools -j 4 --test replay_failed_calls -- --ignored --nocapture
//!
//! One `{"tool": ..., "arguments": ...}` per line, the arguments verbatim (the
//! JSON string the model sent, or an object). Every call must now write
//! something or return an error, and no `set` may empty a row. Error counts
//! print by message with the quoted part masked, so none of the owner's words
//! reach the terminal.

use regent_graph::{GraphMemory, MemoryTarget};
use regent_store::{ABOUT_SECTIONS, Store};
use regent_tools::{
    DenyAll, ToolCatalog, ToolContext, register_memory_tools, register_persona_tool,
};
use serde_json::Value;
use std::collections::BTreeMap;
use std::sync::Arc;

#[tokio::test]
#[ignore = "needs REGENT_REPLAY_FILE, an export of recorded calls that is never committed"]
async fn recorded_calls_never_succeed_silently_or_wipe_a_row() {
    let path = std::env::var("REGENT_REPLAY_FILE").expect("REGENT_REPLAY_FILE=<exported jsonl>");
    let calls = std::fs::read_to_string(&path).expect("the exported calls");
    let store = Arc::new(Store::open_in_memory().unwrap());
    let graph = Arc::new(GraphMemory::new(Arc::clone(&store)));
    let mut catalog = ToolCatalog::new();
    register_memory_tools(&mut catalog, Arc::clone(&graph), Arc::clone(&store)).unwrap();
    register_persona_tool(&mut catalog, Arc::clone(&store)).unwrap();
    let dir = tempfile::tempdir().unwrap();
    let ctx = ToolContext::new(dir.path().to_path_buf(), Arc::new(DenyAll));
    // Seeded, so a wipe or a blank remove has something to destroy and shows.
    for (slug, _) in ABOUT_SECTIONS {
        store
            .set_persona(&format!("about.{slug}"), &format!("seed {slug}"))
            .unwrap();
    }
    for target in [MemoryTarget::Memory, MemoryTarget::User] {
        graph.add_entry(target, "seed entry").unwrap();
    }

    let mut errors = BTreeMap::<String, usize>::new();
    let (mut writes, mut duplicates, mut violations) = (0, 0, Vec::new());
    let lines = calls
        .lines()
        .enumerate()
        .filter(|(_, l)| !l.trim().is_empty());
    for (n, line) in lines {
        let call: Value =
            serde_json::from_str(line).unwrap_or_else(|e| panic!("line {}: {e}", n + 1));
        let tool = call["tool"].as_str().unwrap_or_default();
        let arguments = match &call["arguments"] {
            Value::String(raw) => raw.clone(),
            other => other.to_string(),
        };
        let action = serde_json::from_str::<Value>(&arguments).ok();
        let action = action
            .as_ref()
            .and_then(|a| a["action"].as_str())
            .map(str::trim);

        let before = snapshot(&graph, &store);
        let reply = catalog.dispatch(tool, &arguments, &ctx).await;
        let after = snapshot(&graph, &store);
        let reply: Value = serde_json::from_str(&reply).unwrap_or(Value::Null);

        if let Some(error) = reply["error"].as_str() {
            *errors.entry(masked(error)).or_default() += 1;
        } else if reply["changed"] == false
            || reply["result"]
                .as_str()
                .is_some_and(|r| r.starts_with("already stored"))
        {
            duplicates += 1; // an honest "nothing to add", not a silent no-op
        } else if before == after {
            violations.push(format!(
                "line {}: {tool} succeeded and wrote nothing",
                n + 1
            ));
        } else {
            writes += 1;
        }
        for ((key, was), (_, now)) in before.iter().zip(&after) {
            if action == Some("set") && !was.is_empty() && now.is_empty() {
                violations.push(format!("line {}: set emptied {key}", n + 1));
            }
        }
    }

    println!("{writes} wrote, {duplicates} were reported duplicates, errors by message:");
    for (message, count) in &errors {
        println!("  {count:>5}  {message}");
    }
    assert!(violations.is_empty(), "{}", violations.join("\n"));
}

/// Every row a call could change, in a fixed order.
fn snapshot(graph: &GraphMemory, store: &Store) -> Vec<(String, String)> {
    let mut rows: Vec<(String, String)> = [MemoryTarget::Memory, MemoryTarget::User]
        .into_iter()
        .map(|t| (t.kind().to_owned(), graph.entries(t).unwrap().join("\n")))
        .collect();
    let keys = ["soul".to_owned()].into_iter().chain(
        ABOUT_SECTIONS
            .iter()
            .map(|(slug, _)| format!("about.{slug}")),
    );
    rows.extend(keys.map(|key| {
        let content = store.get_persona(&key).unwrap();
        (key, content)
    }));
    rows
}

/// The error with everything from its first quote to its last masked: that
/// span is where a message carries the call's own text or a stored line.
fn masked(error: &str) -> String {
    let error = match (error.find('\''), error.rfind('\'')) {
        (Some(first), Some(last)) if last > first => {
            format!("{}'…'{}", &error[..first], &error[last + 1..])
        }
        _ => error.to_owned(),
    };
    error.replace('\n', " ").chars().take(140).collect()
}
