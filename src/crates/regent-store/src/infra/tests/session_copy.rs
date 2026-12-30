//! `copy_session`: what `/branch` carries over, and what it doesn't.

use crate::infra::db::Store;
use crate::infra::usage_days::Used;
use regent_kernel::{ChatMessage, SessionId, ToolCall};

fn used(input: i64, output: i64) -> Used<'static> {
    Used {
        input,
        output,
        ..Used::default()
    }
}

#[test]
fn a_copy_has_the_history_and_goes_its_own_way() {
    let store = Store::open_in_memory().unwrap();
    let from = SessionId::generate();
    store
        .create_session(&from, "deacon", Some("m"), Some("the prompt"), None)
        .unwrap();
    store.set_session_workspace(&from, "/work/site").unwrap();
    store.set_session_profile(&from, "light").unwrap();
    let call = ToolCall {
        id: "c1".into(),
        name: "read_file".into(),
        arguments: "{}".into(),
    };
    for message in [
        ChatMessage::user("one"),
        ChatMessage::assistant(None, vec![call]),
        ChatMessage::tool_result("c1", "read_file", "the text"),
    ] {
        store.append_message(&from, &message, None, None).unwrap();
    }
    store.record_usage(&from, &used(900, 90)).unwrap();

    let to = SessionId::generate();
    store
        .copy_session(&from, &to, Some("Site (branch)"))
        .unwrap();
    let words = |id: &SessionId| -> Vec<_> {
        let rows = store.get_conversation(id).unwrap();
        rows.into_iter()
            .map(|r| (r.message.content, r.message.tool_calls.len()))
            .collect()
    };
    assert_eq!(words(&to), words(&from));
    let meta = store.session_meta(&to).unwrap();
    assert_eq!(meta.title.as_deref(), Some("Site (branch)"));
    assert_eq!(meta.message_count, 3);
    assert_eq!(
        store.session_workspace(&to).unwrap().as_deref(),
        Some("/work/site")
    );
    assert_eq!(
        store.session_system_prompt(&to).unwrap().as_deref(),
        Some("the prompt")
    );
    assert_eq!(
        store.session_profile(&to).unwrap(),
        (Some("light".to_owned()), false)
    );
    assert_eq!(store.session_reviewed_message_count(&to).unwrap(), 3);
    let spent = store.session_meta(&from).unwrap().input_tokens;
    assert_eq!((spent, meta.input_tokens), (900, 0), "spent once");

    // What one says next, the other doesn't hear.
    store
        .append_message(&to, &ChatMessage::user("two"), None, None)
        .unwrap();
    assert_eq!(words(&from).len(), 3);
    assert_eq!(words(&to).len(), 4);
}

#[test]
fn copying_nothing_is_an_error() {
    let store = Store::open_in_memory().unwrap();
    let (from, to) = (SessionId::generate(), SessionId::generate());
    assert!(store.copy_session(&from, &to, None).is_err());
    assert!(store.session_meta(&to).is_err());
}

/// Who wrote part of a chat's task stays with it, in a branch too.
#[test]
fn what_else_wrote_in_a_chat_is_kept_and_branched() {
    let store = Store::open_in_memory().unwrap();
    let (a, b) = (SessionId::generate(), SessionId::generate());
    store.create_session(&a, "code", None, None, None).unwrap();
    assert_eq!(store.session_outside(&a).unwrap(), None);
    store.session_heard(&a, "a web page").unwrap();
    store.session_heard(&a, "a connector").unwrap();
    store.copy_session(&a, &b, None).unwrap();
    let kept = Some(("a web page".to_owned(), "code".to_owned()));
    assert_eq!(store.session_outside(&a).unwrap(), kept);
    assert_eq!(store.session_outside(&b).unwrap(), kept);
}
