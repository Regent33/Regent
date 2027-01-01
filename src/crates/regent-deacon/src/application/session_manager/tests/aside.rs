//! Unit tests for `aside::flatten`.
use super::{HISTORY_CHARS, TOOL_CHARS, flatten};
use regent_kernel::{ChatMessage, ToolCall};

#[test]
fn every_role_reads_as_a_line_and_tool_output_is_cut() {
    let call = ToolCall {
        id: "c1".into(),
        name: "read_file".into(),
        arguments: r#"{"path":"main.rs"}"#.into(),
    };
    let long = "x".repeat(TOOL_CHARS + 50);
    let history = [
        ChatMessage::user("what's in main.rs?"),
        ChatMessage::assistant(None, vec![call]),
        ChatMessage::tool_result("c1", "read_file", long),
        ChatMessage::assistant(Some("It starts the server.".into()), vec![]),
    ];
    let text = flatten(history.iter());
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(lines[0], "User: what's in main.rs?");
    assert_eq!(lines[1], "[Regent used read_file main.rs]");
    assert_eq!(lines[2].len(), "[read_file returned: ]".len() + TOOL_CHARS);
    assert_eq!(lines[3], "Regent: It starts the server.");
}

#[test]
fn a_long_history_keeps_its_newest_part() {
    let history: Vec<_> = (0..3000)
        .map(|i| ChatMessage::user(format!("message number {i}")))
        .collect();
    let text = flatten(history.iter());
    assert_eq!(text.chars().count(), HISTORY_CHARS);
    assert!(text.ends_with("User: message number 2999"));
}
