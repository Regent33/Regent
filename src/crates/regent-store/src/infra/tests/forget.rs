//! What is left of a chat once it was deleted: nothing.

use crate::Store;
use crate::domain::entities::NodeRow;
use regent_kernel::{ChatMessage, SessionId};

fn chat(store: &Store, id: &str, source: &str, parent: Option<&SessionId>) -> SessionId {
    let sid = SessionId::from_string(id);
    store
        .create_session(&sid, source, None, None, parent)
        .unwrap();
    store
        .append_message(&sid, &ChatMessage::user("the surprise party"), None, None)
        .unwrap();
    sid
}

fn remembered(store: &Store, kind: &str, of: &SessionId) -> String {
    let id = format!("{kind} of {of}");
    let node = NodeRow {
        id: id.clone(),
        kind: kind.into(),
        name: id.clone(),
        content: "a party is planned".into(),
        provenance: "agent_inferred".into(),
        trust: 0.5,
        session_id: Some(of.to_string()),
        created_at: 1.0,
        updated_at: 1.0,
        ttl_expires_at: None,
        access_count: 0,
        content_hash: id.clone(),
    };
    assert!(store.insert_node(&node).unwrap());
    id
}

#[test]
fn delete_removes_session_and_history() {
    let store = Store::open_in_memory().unwrap();
    let sid = chat(&store, "sess-del", "deacon", None);
    store
        .append_message(&sid, &regent_kernel::ChatMessage::user("hello"), None, None)
        .unwrap();

    assert!(store.delete_session(&sid).unwrap());
    assert!(store.session_meta(&sid).is_err(), "session row gone");
    assert!(store.get_conversation(&sid).is_err(), "history gone");
    // Deleting again is a no-op (already removed).
    assert!(!store.delete_session(&sid).unwrap());
}

#[test]
fn what_regent_kept_of_it_for_himself_goes_too() {
    let store = Store::open_in_memory().unwrap();
    let (gone, other) = (
        chat(&store, "gone", "deacon", None),
        chat(&store, "other", "deacon", None),
    );
    let mut kept = Vec::new();
    for of in [&gone, &other] {
        let review = chat(&store, &format!("review {of}"), "review", None);
        store.review_is_of(&review, of).unwrap();
        kept.push((review, remembered(&store, "episode", of)));
    }
    // What they asked to have remembered is theirs, whatever chat it came from.
    let fact = remembered(&store, "fact", &gone);
    let (episode, fact_id) = (kept[0].1.as_str(), fact.as_str());
    store
        .upsert_edge(episode, fact_id, "about", 1.0, "agent_inferred")
        .unwrap();

    assert!(store.delete_session(&gone).unwrap());
    let there = |(review, episode): &(SessionId, String)| {
        (
            store.session_meta(review).is_ok(),
            store.find_node(episode).unwrap().is_some(),
        )
    };
    assert_eq!(there(&kept[0]), (false, false));
    assert_eq!(there(&kept[1]), (true, true), "the other chat's own");
    assert!(store.find_node(&fact).unwrap().is_some());
}

/// It failed with "FOREIGN KEY constraint failed".
#[test]
fn a_chat_that_went_on_in_another_can_be_deleted() {
    let store = Store::open_in_memory().unwrap();
    let first = chat(&store, "first", "deacon", None);
    let next = chat(&store, "next", "deacon", Some(&first));
    assert!(store.delete_session(&first).unwrap());
    assert_eq!(store.session_meta(&next).unwrap().parent_session_id, None);
}
