use super::left_unseen;
use regent_kernel::{ChatMessage, ToolCall};
use regent_tools::core_catalog;

/// Each step: the tool, its arguments, and what came back.
fn after(steps: &[(&str, &str, &str)]) -> Option<String> {
    let mut messages = vec![ChatMessage::user("build the tower")];
    for (n, (name, arguments, result)) in steps.iter().enumerate() {
        let id = format!("c{n}");
        let call = ToolCall {
            id: id.clone(),
            name: (*name).into(),
            arguments: (*arguments).into(),
        };
        messages.push(ChatMessage::assistant(None, vec![call]));
        messages.push(ChatMessage::tool_result(&id, *name, *result));
    }
    messages.push(ChatMessage::assistant(Some("done".into()), vec![]));
    left_unseen(&messages, &core_catalog())
}

const WRITE: (&str, &str, &str) = ("write_file", r#"{"path":"a.py"}"#, r#"{"success":true}"#);
const RUN: (&str, &str, &str) = ("terminal", r#"{"command":"python a.py"}"#, "ok");

#[test]
fn only_a_look_after_the_last_change_counts() {
    assert_eq!(after(&[]), None);
    assert_eq!(after(&[WRITE]).as_deref(), Some("write_file"));
    assert_eq!(after(&[WRITE, RUN]), None);
    assert_eq!(after(&[RUN, WRITE]).as_deref(), Some("write_file"));
    // Neither a note nor a card shows how the work came out.
    let note = ("kanban", r#"{"action":"comment"}"#, "{}");
    assert!(after(&[WRITE, note]).is_some());
}

#[test]
fn what_failed_neither_changed_nor_showed_anything() {
    let failed =
        |step: (&'static str, &'static str, &'static str)| (step.0, step.1, r#"{"error":"no"}"#);
    assert_eq!(after(&[WRITE, RUN, failed(WRITE)]), None);
    assert!(after(&[WRITE, failed(RUN)]).is_some());
}

/// Nothing runs in a text for people: reading it back costs more than it shows.
#[test]
fn a_text_needs_no_second_look() {
    let text = ("write_file", r#"{"path":"Report.MD"}"#, "{}");
    assert_eq!(after(&[text]), None);
}
