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

/// Shortened at `id`: what it goes on as.
fn shortened(store: &Store, id: &SessionId, on_as: &str) -> SessionId {
    let next = chat(store, on_as, "deacon", Some(id));
    store.go_on_as(id, &next).unwrap();
    store.end_session(id, "compressed").unwrap();
    next
}

#[test]
fn a_shortened_chat_is_one_chat_and_goes_as_one() {
    let store = Store::open_in_memory().unwrap();
    let first = chat(&store, "first", "deacon", None);
    store.rename_session(&first, Some("Party")).unwrap();
    // A copy made earlier and an agent it started are its children too.
    let copy = chat(&store, "copy", "deacon", Some(&first));
    let agent = chat(&store, "agent", "delegate", Some(&first));
    let second = shortened(&store, &first, "second");
    let third = shortened(&store, &second, "third");
    assert_eq!(store.went_on_from(&third).unwrap(), Some(second.clone()));
    assert_eq!(store.went_on_as(&second).unwrap(), Some(third.clone()));
    assert_eq!(store.went_on_as(&third).unwrap(), None);
    for other in [&copy, &agent] {
        assert_eq!(store.went_on_from(other).unwrap(), None, "{other}");
    }
    let listed = store.list_chats(9).unwrap();
    let mut names: Vec<_> = listed.iter().map(|c| c.id.as_str()).collect();
    names.sort_unstable();
    assert_eq!(names, ["copy", "third"]);
    assert_eq!(
        store.session_meta(&third).unwrap().title.as_deref(),
        Some("Party")
    );

    assert!(store.delete_session(&third).unwrap());
    for half in [&first, &second, &third] {
        assert!(store.session_meta(half).is_err(), "{half} is left");
    }
    assert!(
        store.session_meta(&copy).is_ok(),
        "the copy is another chat"
    );
}

#[test]
fn a_chat_that_was_gone_on_with_after_all_stays_listed() {
    let store = Store::open_in_memory().unwrap();
    let first = chat(&store, "first", "deacon", None);
    shortened(&store, &first, "second");
    std::thread::sleep(std::time::Duration::from_millis(5));
    let more = ChatMessage::user("and the cake?");
    store.append_message(&first, &more, None, None).unwrap();
    assert_eq!(store.went_on_as(&first).unwrap(), None);
    assert_eq!(store.list_chats(9).unwrap().len(), 2);
}
