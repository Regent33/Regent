//! What counts as made by a turn.

use super::{by_message, since};
use regent_kernel::{ChatMessage, ToolCall};
use regent_store::{StoredMessage, now_epoch};
use std::path::Path;

fn at(id: i64, timestamp: f64, message: ChatMessage) -> StoredMessage {
    StoredMessage {
        id,
        message,
        timestamp,
        finish_reason: None,
    }
}

fn call(arguments: &str) -> ChatMessage {
    let call = ToolCall {
        id: "c1".into(),
        name: "terminal".into(),
        arguments: arguments.into(),
    };
    ChatMessage::assistant(None, vec![call])
}

fn says(text: &str) -> ChatMessage {
    ChatMessage::assistant(Some(text.into()), Vec::new())
}

fn write(root: &Path, rel: &str) {
    let path = root.join(rel);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, b"made").unwrap();
}

fn names(made: &[serde_json::Value]) -> Vec<&str> {
    let mut all: Vec<&str> = made.iter().map(|f| f["rel"].as_str().unwrap()).collect();
    all.sort_unstable();
    all
}

#[test]
fn a_turn_made_what_is_new_and_what_it_names() {
    let root = tempfile::tempdir().unwrap();
    write(root.path(), "sales/deck.pptx");
    write(root.path(), "frames/one.png");
    write(root.path(), "frames/two.png");
    write(root.path(), "other-chat/letter.docx");
    write(root.path(), "create/clip/composition.json");
    let now = now_epoch();
    let chat = [
        at(1, now - 5.0, ChatMessage::user("a deck, and letter.docx")),
        // The deck is named by the result, the pictures only by their folder.
        at(
            2,
            now,
            call(r#"{"command":"draw C:\\me\\.regent\\artifacts\\frames\\ composition.json"}"#),
        ),
        at(3, now, says("Your deck.pptx is ready.")),
    ];
    let made = since(root.path(), &chat, now - 5.0);
    assert_eq!(
        names(&made),
        ["frames/one.png", "frames/two.png", "sales/deck.pptx"]
    );
    assert_eq!(made[0]["bytes"], 4);
    // Opened again, they stand under the turn's last answer.
    let again = by_message(root.path(), &chat);
    assert_eq!(names(&again[&3]), names(&made));
}

#[test]
fn a_file_that_was_there_before_is_not_made_by_naming_it() {
    let root = tempfile::tempdir().unwrap();
    write(root.path(), "sales/deck.pptx");
    let later = now_epoch() + 60.0;
    let chat = [
        at(1, later, ChatMessage::user("what is in it?")),
        at(2, later, call(r#"{"path":"artifacts/sales/deck.pptx"}"#)),
        at(3, later, says("deck.pptx has ten slides.")),
    ];
    assert!(since(root.path(), &chat, later).is_empty());
    assert!(by_message(root.path(), &chat).is_empty());
}

#[test]
fn a_turn_without_tools_made_nothing() {
    let root = tempfile::tempdir().unwrap();
    write(root.path(), "sales/deck.pptx");
    let now = now_epoch();
    let chat = [
        at(1, now - 5.0, ChatMessage::user("hi")),
        at(2, now, says("Hi, deck.pptx is still there.")),
    ];
    assert!(since(root.path(), &chat, now - 5.0).is_empty());
}
