//! Made-up chat files in both formats, line by line.

use super::{Chat, Draft};
use crate::domain::tool::Tool;
use regent_kernel::Role;
use serde_json::{Value, json};

fn chat(tool: Tool, lines: &[Value]) -> Option<Chat> {
    let mut draft = Draft::new(tool, 5.0);
    for line in lines {
        draft.line(line.to_string().as_bytes());
    }
    draft.finish()
}

fn at(second: u32) -> String {
    format!("2026-12-01T10:00:{second:02}.500Z")
}

fn claude(kind: &str, second: u32, content: Value) -> Value {
    json!({"type": kind, "timestamp": at(second), "cwd": "/work/site", "sessionId": "s1",
           "message": {"role": kind, "content": content}})
}

fn with(mut line: Value, key: &str, value: Value) -> Value {
    line[key] = value;
    line
}

fn told(chat: &Chat) -> Vec<(Role, &str)> {
    let messages = chat.messages.iter();
    messages
        .map(|(role, text, _)| (*role, text.as_str()))
        .collect()
}

#[test]
fn a_claude_code_chat_keeps_the_words_and_drops_the_rest() {
    let yes = json!(true);
    let job = json!({"kind": "task-notification"});
    let lines = [
        json!({"type": "file-history-snapshot", "snapshot": {}}),
        with(claude("user", 0, json!("Caveat")), "isMeta", yes.clone()),
        claude(
            "user",
            1,
            json!("<system-reminder>the plan</system-reminder>Fix the page"),
        ),
        claude(
            "assistant",
            2,
            json!([{"type": "thinking", "thinking": "hidden thought"}]),
        ),
        claude(
            "assistant",
            3,
            json!([{"type": "text", "text": "Looking."}]),
        ),
        claude(
            "assistant",
            4,
            json!([
                {"type": "tool_use", "name": "Bash", "input": {"command": "npm test"}},
                {"type": "tool_use", "name": "Read", "input": {"file_path": "a.ts"}},
            ]),
        ),
        claude(
            "user",
            5,
            json!([{"type": "tool_result", "content": "tool output"}]),
        ),
        with(
            claude("assistant", 6, json!("a helper")),
            "isSidechain",
            yes.clone(),
        ),
        claude("assistant", 7, json!([{"type": "text", "text": "Done."}])),
        with(
            claude("user", 8, json!("a summary")),
            "isCompactSummary",
            yes.clone(),
        ),
        with(claude("user", 8, json!("a job ended")), "origin", job),
        with(
            claude("assistant", 8, json!("API Error")),
            "isApiErrorMessage",
            yes,
        ),
        claude(
            "user",
            9,
            json!([{"type": "text", "text": "Thanks"}, {"type": "image"}]),
        ),
    ];
    let chat = chat(Tool::ClaudeCode, &lines).unwrap();
    assert_eq!(chat.title, "Fix the page");
    assert_eq!(chat.cwd.as_deref(), Some("/work/site"));
    let answer = "Looking.\n\n[Used Bash: npm test]\n[Used Read: a.ts]\n\nDone.";
    let expected = [
        (Role::User, "Fix the page"),
        (Role::Assistant, answer),
        (Role::User, "Thanks\n\n[picture]"),
    ];
    assert_eq!(told(&chat), expected);
    // An answer's time is when it was done.
    assert_eq!(chat.messages[1].2 - chat.started_at, 6.0);
}

#[test]
fn a_name_the_person_gave_beats_one_the_tool_made_up() {
    let named = json!({"type": "custom-title", "customTitle": "Ferry page"});
    let made_up = json!({"type": "ai-title", "aiTitle": "Greeting"});
    let hello = claude("user", 1, json!("hello there"));
    let found = chat(Tool::ClaudeCode, &[hello.clone(), named, made_up]);
    assert_eq!(found.unwrap().title, "Ferry page");
    let guess = json!({"type": "summary", "summary": "Saying hello"});
    let found = chat(Tool::ClaudeCode, &[hello, guess]);
    assert_eq!(found.unwrap().title, "Saying hello");
}

#[test]
fn something_typed_while_it_worked_is_there_once() {
    let queued = json!({"type": "attachment", "timestamp": at(2), "attachment":
        {"type": "queued_command", "prompt": "and the footer", "commandMode": "prompt"}});
    let lines = [
        claude("user", 1, json!("Fix the header")),
        queued,
        claude("user", 3, json!("and the footer")),
    ];
    let chat = chat(Tool::ClaudeCode, &lines).unwrap();
    let once = "Fix the header\n\nand the footer";
    assert_eq!(told(&chat), [(Role::User, once)]);
}

fn codex(kind: &str, payload: Value) -> Value {
    json!({"timestamp": at(1), "type": kind, "payload": payload})
}

fn message(role: &str, text: &str) -> Value {
    let output = role == "assistant";
    let kind = if output { "output_text" } else { "input_text" };
    json!({"type": "message", "role": role, "content": [{"type": kind, "text": text}]})
}

#[test]
fn a_codex_chat_uses_what_was_typed_and_not_what_was_sent_along() {
    let item = |payload: Value| codex("response_item", payload);
    let call = json!({"type": "function_call", "name": "shell",
        "arguments": "{\"command\":[\"bash\",\"-lc\",\"rg route\"]}"});
    let lines = [
        codex(
            "session_meta",
            json!({"id": "c1", "cwd": "/work/api", "source": "cli"}),
        ),
        item(message("developer", "be careful")),
        item(message("user", "# AGENTS.md instructions for /work/api")),
        item(message(
            "user",
            "<some_new_wrapper>unknown</some_new_wrapper>",
        )),
        item(message("user", "List the routes")),
        codex(
            "event_msg",
            json!({"type": "user_message", "message": "List the routes"}),
        ),
        item(json!({"type": "reasoning", "summary": [{"text": "hidden"}]})),
        item(call),
        item(json!({"type": "function_call_output", "output": "tool output"})),
        item(message("assistant", "There are three.")),
        codex(
            "event_msg",
            json!({"type": "agent_message", "message": "There are three."}),
        ),
    ];
    let chat = chat(Tool::Codex, &lines).unwrap();
    assert_eq!(chat.title, "List the routes");
    let answer = "[Used shell: rg route]\n\nThere are three.";
    let expected = [(Role::User, "List the routes"), (Role::Assistant, answer)];
    assert_eq!(told(&chat), expected);
}

#[test]
fn codex_files_from_before_the_wrapper_still_read() {
    let lines = [
        json!({"id": "c1", "timestamp": at(1), "instructions": "x"}),
        message("user", "Hi"),
        message("assistant", "Hello"),
    ];
    let chat = chat(Tool::Codex, &lines).unwrap();
    assert_eq!(
        told(&chat),
        [(Role::User, "Hi"), (Role::Assistant, "Hello")]
    );
}

#[test]
fn a_helpers_run_is_known_by_its_head() {
    let mut draft = Draft::new(Tool::Codex, 5.0);
    let source = json!({"subagent": {"thread_spawn": {"depth": 1}}});
    let head = codex("session_meta", json!({"cwd": "/a", "source": source}));
    draft.line(head.to_string().as_bytes());
    assert!(draft.helper);
}

#[test]
fn a_chat_nobody_spoke_in_is_none_and_half_a_line_costs_nothing() {
    let answer = claude("assistant", 1, json!("Earlier answer"));
    assert!(chat(Tool::ClaudeCode, std::slice::from_ref(&answer)).is_none());

    let mut draft = Draft::new(Tool::ClaudeCode, 5.0);
    draft.line(answer.to_string().as_bytes());
    draft.line(claude("user", 2, json!("Go on")).to_string().as_bytes());
    draft.line(br#"{"type":"user","message":{"role":"user","content":"cut o"#);
    assert_eq!(draft.read, 2);
    let chat = draft.finish().unwrap();
    let roles: Vec<Role> = chat.messages.iter().map(|m| m.0).collect();
    assert_eq!(roles, [Role::User, Role::Assistant, Role::User]);
    assert_eq!(chat.title, "Go on");
}

#[test]
fn a_pasted_log_is_cut_and_a_key_in_a_title_is_masked() {
    let key = format!("sk-ant-{}", "a1b2c3d4e5f6");
    let log = format!("why does {key} fail\n{}", "é".repeat(150_000));
    let chat = chat(Tool::ClaudeCode, &[claude("user", 1, json!(log))]).unwrap();
    assert_eq!(chat.title, "why does sk-ant-*** fail");
    let text = &chat.messages[0].1;
    assert!(text.len() < 201_000 && text.ends_with("too long to copy.)"));
    assert!(!text.contains("a1b2c3"));
}
