//! Unit tests for `hooks` (extracted for the file-size rule; same module tree
//! via #[path] — `use super::*` still sees the parent).

use super::*;
use serde_json::json;
use tokio::sync::mpsc::unbounded_channel;

#[test]
fn the_start_of_a_result_gives_a_terminal_no_orders() {
    assert_eq!(summarize("a\u{1b}[2J\tb\nc"), "a[2J\tb\nc");
    let long = "x".repeat(SUMMARY_MAX_CHARS + 1);
    assert_eq!(summarize(&long).chars().count(), SUMMARY_MAX_CHARS + 1);
    assert!(summarize(&long).ends_with('…'));
    assert!(!summarize(&long[1..]).ends_with('…'), "it fits");
}

#[tokio::test]
async fn delivery_emits_a_message_outbound_notification() {
    let (tx, mut rx) = unbounded_channel();
    let cell: Arc<OnceLock<String>> = Arc::new(OnceLock::new());
    let _ = cell.set("sess_1".to_owned());
    let sink = NotificationDelivery {
        session_id: cell,
        out_tx: tx,
    };

    sink.deliver("", "build is green").await.unwrap();
    let line = rx.recv().await.unwrap();
    let v: serde_json::Value = serde_json::from_str(&line).unwrap();
    assert_eq!(v["method"], "message.outbound");
    assert_eq!(v["params"]["target"], "home");
    assert_eq!(v["params"]["text"], "build is green");
    assert_eq!(v["params"]["session_id"], "sess_1");
}

/// The summary is cut, so the row in the App and the CLI can't count them.
#[test]
fn a_step_that_starts_agents_says_how_many() {
    let (out_tx, mut rx) = unbounded_channel();
    let hook = RpcToolHook {
        session_id: Arc::default(),
        out_tx,
    };
    let mut agents = |tool: &str, args: serde_json::Value| {
        hook.before_dispatch(tool, &args);
        let line = rx.try_recv().unwrap();
        let v: serde_json::Value = serde_json::from_str(&line).unwrap();
        v["params"]["agents"].clone()
    };
    let long = "read it all ".repeat(100);
    let three = json!({"tasks": [long, "two", "three"]});
    assert_eq!(agents("delegate_task", three), 3);
    assert_eq!(agents("delegate_task", json!({"goal": "one"})), 1);
    let same = json!({"goal": "one", "models": ["a/1", "b/2", "c/3"]});
    assert_eq!(agents("delegate_task", same), 3);
    assert!(agents("read_file", json!({"path": "a"})).is_null());
}

#[test]
fn code_detail_discloses_only_bounded_edit_inputs() {
    let edit = code_detail(
        "file_edit",
        &json!({"path": "src/main.rs", "old_string": "old", "new_string": "new"}),
    )
    .unwrap();
    assert_eq!(edit["kind"], "replace");
    assert_eq!(edit["after"], "new");
    assert!(code_detail("terminal", &json!({"command": "echo secret"})).is_none());

    let huge = "x".repeat(CODE_DETAIL_MAX_CHARS + 10);
    let write = code_detail("write_file", &json!({"path": "x", "content": huge})).unwrap();
    assert!(write["after"].as_str().unwrap().ends_with("clipped …"));
}
