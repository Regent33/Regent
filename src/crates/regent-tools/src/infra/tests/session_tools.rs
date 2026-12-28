//! Unit tests for `session_tools` (extracted for the file-size rule; same
//! module tree via #[path] — `use super::*` still sees the parent).

use super::{SESSION_SEARCH_MAX, SNIPPET_MAX_CHARS, cap_snippet, clamp_session_limit};

#[test]
fn limit_is_clamped_to_a_sane_range() {
    assert_eq!(clamp_session_limit(None), 10, "default when unset");
    assert_eq!(clamp_session_limit(Some(5)), 5, "honored when in range");
    // An oversized request is bounded — recall can't become a full dump.
    assert_eq!(
        clamp_session_limit(Some(9999)),
        SESSION_SEARCH_MAX,
        "oversized clamped to max"
    );
    assert_eq!(
        clamp_session_limit(Some(20)),
        SESSION_SEARCH_MAX,
        "at the cap"
    );
    assert_eq!(clamp_session_limit(Some(0)), 1, "zero floored to 1");
}

#[test]
fn snippets_are_capped_on_a_char_boundary() {
    // 3-byte chars, oversized: the cut lands on a char boundary, never mid-byte.
    let capped = cap_snippet(&"漢".repeat(1000));
    assert_eq!(capped.chars().count(), SNIPPET_MAX_CHARS + 1, "+1 ellipsis");
    assert!(capped.ends_with('…'));
    assert!(capped.is_char_boundary(capped.len()), "valid UTF-8");
    // A short snippet is returned untouched.
    assert_eq!(cap_snippet("short"), "short");
}

#[tokio::test]
async fn a_hit_in_a_chat_from_another_tool_says_which() {
    use super::super::{SessionSearchTool, ToolContext, ToolExecutor};
    use regent_store::{ImportedChat, Store};
    use std::sync::Arc;
    let store = Arc::new(Store::open_in_memory().unwrap());
    let chat = ImportedChat {
        foreign_id: "a".into(),
        bytes: 1,
        changed_at: 1.0,
        title: "Ferry".into(),
        project: None,
        workspace: None,
        started_at: 1.0,
        messages: vec![(regent_kernel::Role::User, "the ferry page".into(), 1.0)],
    };
    store.import_chats("codex", 1.0, &[chat]).unwrap();
    let ctx = ToolContext::new(std::env::temp_dir(), Arc::new(crate::DenyAll));
    let found = SessionSearchTool {
        store: Arc::clone(&store),
    };
    let args = serde_json::json!({"query": "ferry"});
    let found = found.execute(args, &ctx).await.unwrap();
    assert!(found.contains(r#""imported_from":"codex""#), "{found}");
    let listed = super::super::session_list::sessions_json(&store, 5, None);
    assert!(listed.contains(r#""imported_from":"codex""#), "{listed}");
}
