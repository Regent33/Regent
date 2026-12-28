//! `truncate_conversation`: what `/undo` and `/retry` cut.

use crate::infra::db::Store;
use regent_kernel::{ChatMessage, SessionId};

#[test]
fn truncating_drops_the_tail_and_the_count_follows() {
    let store = Store::open_in_memory().unwrap();
    let id = SessionId::generate();
    store.create_session(&id, "cli", None, None, None).unwrap();
    for text in ["one", "two"] {
        store
            .append_message(&id, &ChatMessage::user(text), None, None)
            .unwrap();
        let reply = ChatMessage::assistant(Some(format!("re {text}")), vec![]);
        store.append_message(&id, &reply, None, None).unwrap();
    }
    let rows = store.get_conversation(&id).unwrap();
    let second = rows[2].id;

    assert_eq!(store.truncate_conversation(&id, second).unwrap(), 2);
    let left = store.get_conversation(&id).unwrap();
    let texts: Vec<_> = left.iter().map(|m| m.message.content.clone()).collect();
    assert_eq!(texts, [Some("one".to_owned()), Some("re one".to_owned())]);
    assert_eq!(store.session_meta(&id).unwrap().message_count, 2);
    // Search forgets them too.
    assert!(store.search_messages("two", 10).unwrap().is_empty());
}

#[test]
fn another_sessions_messages_are_untouched() {
    let store = Store::open_in_memory().unwrap();
    let (a, b) = (SessionId::generate(), SessionId::generate());
    for id in [&a, &b] {
        store.create_session(id, "cli", None, None, None).unwrap();
        store
            .append_message(id, &ChatMessage::user("hi"), None, None)
            .unwrap();
    }
    assert_eq!(store.truncate_conversation(&a, 0).unwrap(), 1);
    assert_eq!(store.get_conversation(&b).unwrap().len(), 1);
}
