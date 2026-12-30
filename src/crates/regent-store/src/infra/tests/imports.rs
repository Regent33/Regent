//! Chats from another tool: stored once, updated while untouched, taken back.

use crate::domain::import_entities::{IMPORTED, ImportOutcome, ImportedChat};
use crate::infra::db::{Store, now_epoch};
use regent_kernel::{ChatMessage, Role, SessionId};

const TOOL: &str = "claude-code";

fn chat(id: &str, words: &[&str]) -> ImportedChat {
    let roles = [Role::User, Role::Assistant].into_iter().cycle();
    let messages = words.iter().zip(roles).enumerate();
    ImportedChat {
        foreign_id: id.into(),
        bytes: words.len() as i64 * 100,
        changed_at: 2_000.0,
        title: format!("Chat {id}"),
        project: Some("/work/site".into()),
        workspace: None,
        started_at: 1_000.0,
        messages: messages
            .map(|(i, (w, role))| (role, (*w).to_owned(), 1_000.0 + i as f64))
            .collect(),
    }
}

fn only(store: &Store) -> SessionId {
    let records = store.imported_chats(TOOL).unwrap();
    assert_eq!(records.len(), 1);
    SessionId::from_string(records[0].session_id.clone())
}

fn words(store: &Store, id: &SessionId) -> Vec<String> {
    let rows = store.get_conversation(id).unwrap();
    rows.into_iter()
        .map(|r| r.message.content.unwrap())
        .collect()
}

#[test]
fn a_chat_arrives_with_its_own_dates_and_can_be_found() {
    let store = Store::open_in_memory().unwrap();
    let done = store
        .import_chats(TOOL, 5.0, &[chat("a", &["fix the ferry page", "Done."])])
        .unwrap();
    assert_eq!(done, [ImportOutcome::Added]);
    let id = only(&store);
    let meta = store.session_meta(&id).unwrap();
    assert_eq!(meta.source, TOOL);
    assert_eq!(meta.title.as_deref(), Some("Chat a"));
    assert_eq!((meta.started_at, meta.last_activity_at), (1_000.0, 1_001.0));
    assert_eq!(meta.message_count, 2);
    assert!(meta.is_user_facing());
    assert_eq!(store.session_reviewed_message_count(&id).unwrap(), 2);
    let hits = store.search_messages("ferry", 5).unwrap();
    assert_eq!(hits[0].session_id, id.as_str());
    assert_eq!(hits[0].source, TOOL, "a hit says where it is from");
    let rows = store.get_conversation(&id).unwrap();
    assert!(
        rows.iter()
            .all(|r| r.finish_reason.as_deref() == Some(IMPORTED))
    );
}

#[test]
fn a_longer_chat_replaces_the_copy_and_keeps_the_owners_name_for_it() {
    let store = Store::open_in_memory().unwrap();
    store
        .import_chats(TOOL, 5.0, &[chat("a", &["one", "two"])])
        .unwrap();
    let id = only(&store);
    store.rename_session(&id, Some("My name")).unwrap();
    let done = store
        .import_chats(TOOL, 6.0, &[chat("a", &["one", "two", "three", "four"])])
        .unwrap();
    assert_eq!(done, [ImportOutcome::Updated]);
    assert_eq!(only(&store), id);
    assert_eq!(words(&store, &id), ["one", "two", "three", "four"]);
    let meta = store.session_meta(&id).unwrap();
    assert_eq!(meta.title.as_deref(), Some("My name"));
    assert_eq!(meta.message_count, 4);
    assert!(!store.imported_chats(TOOL).unwrap()[0].continued);
    // The other tool may use the same id: that is another chat.
    let other = store.import_chats("codex", 7.0, &[chat("a", &["one", "two"])]);
    assert_eq!(other.unwrap(), [ImportOutcome::Added]);
}

#[test]
fn a_chat_continued_here_is_never_overwritten_or_taken_back() {
    let store = Store::open_in_memory().unwrap();
    let both = [chat("a", &["one", "two"]), chat("b", &["red", "blue"])];
    store.import_chats(TOOL, 5.0, &both).unwrap();
    let mine = store.imported_chats(TOOL).unwrap()[0].clone();
    let id = SessionId::from_string(mine.session_id.clone());
    store
        .append_message(&id, &ChatMessage::user("and now here"), None, None)
        .unwrap();
    let grown = chat(&mine.foreign_id, &["one", "two", "three", "four"]);
    let done = store.import_chats(TOOL, 6.0, &[grown]).unwrap();
    assert_eq!(done, [ImportOutcome::Continued]);
    assert_eq!(words(&store, &id).len(), 3);

    assert_eq!(store.last_import(TOOL).unwrap().unwrap().chats, 2);
    let undone = store.undo_import(TOOL).unwrap();
    assert_eq!((undone.removed.len(), undone.kept), (1, 1));
    assert_eq!(only(&store), id, "the continued one stays");
    assert!(store.last_import(TOOL).unwrap().is_none());
    assert_eq!(store.undo_import(TOOL).unwrap().removed.len(), 0);
}

/// Rewound to its imported length, a chat still had a turn here.
#[test]
fn a_turn_here_counts_as_continued() {
    let store = Store::open_in_memory().unwrap();
    store
        .import_chats(TOOL, 5.0, &[chat("a", &["one", "two"])])
        .unwrap();
    store
        .record_turn(&only(&store), "m", 1, "ok", None, 1.0)
        .unwrap();
    assert!(store.imported_chats(TOOL).unwrap()[0].continued);
}

#[test]
fn undo_takes_back_one_import_at_a_time_and_search_forgets_it() {
    let store = Store::open_in_memory().unwrap();
    store
        .import_chats(TOOL, 5.0, &[chat("a", &["older ferry", "x"])])
        .unwrap();
    store
        .import_chats(TOOL, 6.0, &[chat("b", &["newer harbour", "y"])])
        .unwrap();
    assert_eq!(store.undo_import(TOOL).unwrap().removed.len(), 1);
    assert!(store.search_messages("harbour", 5).unwrap().is_empty());
    assert_eq!(store.search_messages("ferry", 5).unwrap().len(), 1);
    assert_eq!(store.undo_import(TOOL).unwrap().removed.len(), 1);
    assert!(store.imported_chats(TOOL).unwrap().is_empty());
}

#[test]
fn deleting_the_chat_by_hand_forgets_that_it_was_imported() {
    let store = Store::open_in_memory().unwrap();
    store
        .import_chats(TOOL, 5.0, &[chat("a", &["one", "two"])])
        .unwrap();
    assert!(store.delete_session(&only(&store)).unwrap());
    assert!(store.imported_chats(TOOL).unwrap().is_empty());
}

/// How often a tool is used is counted per answer; answers written elsewhere
/// would make every tool look unused.
#[test]
fn answers_from_elsewhere_are_not_counted_as_regents() {
    let store = Store::open_in_memory().unwrap();
    let mut recent = chat("a", &["one", "two"]);
    recent.messages.iter_mut().for_each(|m| m.2 = now_epoch());
    store.import_chats(TOOL, 5.0, &[recent]).unwrap();
    assert_eq!(store.assistant_turns(30.0).unwrap(), 0);
}
