//! Conversation persistence, usage rollups, and schema reconciliation.

use regent_kernel::{ChatMessage, Role, SessionId, ToolCall};
use regent_store::{Store, Used};

fn used(input: i64, output: i64) -> Used<'static> {
    Used {
        input,
        output,
        ..Used::default()
    }
}

fn sample_tool_call() -> ToolCall {
    ToolCall {
        id: "call_1".into(),
        name: "terminal".into(),
        arguments: r#"{"command":"echo hi"}"#.into(),
    }
}

#[test]
fn conversation_round_trip_preserves_messages() {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(&dir.path().join("state.db")).unwrap();
    let session = SessionId::generate();
    store
        .create_session(
            &session,
            "cli",
            Some("test-model"),
            Some("system text"),
            None,
        )
        .unwrap();

    store
        .append_message(&session, &ChatMessage::user("run echo"), None, None)
        .unwrap();
    let assistant = ChatMessage::assistant(None, vec![sample_tool_call()]);
    store
        .append_message(&session, &assistant, Some(12), Some("tool_calls"))
        .unwrap();
    let tool = ChatMessage::tool_result("call_1", "terminal", r#"{"stdout":"hi"}"#);
    store.append_message(&session, &tool, None, None).unwrap();

    let rows = store.get_conversation(&session).unwrap();
    assert_eq!(rows.len(), 3);
    assert_eq!(rows[0].message.role, Role::User);
    assert_eq!(rows[1].message.tool_calls, vec![sample_tool_call()]);
    assert_eq!(rows[1].finish_reason.as_deref(), Some("tool_calls"));
    assert_eq!(rows[2].message.tool_call_id.as_deref(), Some("call_1"));

    store.record_usage(&session, &used(100, 25)).unwrap();
    assert_eq!(store.session_reviewed_message_count(&session).unwrap(), 0);
    store
        .advance_session_reviewed_message_count(&session, 2)
        .unwrap();
    store
        .advance_session_reviewed_message_count(&session, 1)
        .unwrap();
    assert_eq!(store.session_reviewed_message_count(&session).unwrap(), 2);
    store.end_session(&session, "user_exit").unwrap();

    // v2 surfaces: frozen prompt read-back + turn record
    assert_eq!(
        store.session_system_prompt(&session).unwrap().as_deref(),
        Some("system text")
    );
    store
        .record_turn(
            &session,
            "test-model",
            2,
            "ok",
            None,
            regent_store::now_epoch(),
        )
        .unwrap();
}

#[test]
fn insights_rolls_up_usage_across_sessions() {
    let store = Store::open_in_memory().unwrap();
    assert_eq!(
        store.insights().unwrap(),
        regent_store::InsightsRollup::default()
    );

    let a = SessionId::generate();
    let b = SessionId::generate();
    store
        .create_session(&a, "cli", Some("m"), None, None)
        .unwrap();
    store
        .create_session(&b, "cli", Some("m"), None, None)
        .unwrap();
    store
        .append_message(&a, &ChatMessage::user("hi"), None, None)
        .unwrap();
    store.record_usage(&a, &used(100, 25)).unwrap(); // also bumps api_call_count
    store.record_usage(&b, &used(40, 10)).unwrap();
    store.record_usage(&b, &used(0, 0)).unwrap();
    store.record_unscoped_usage(&used(5, 2)).unwrap();
    store.record_unscoped_usage(&used(0, 0)).unwrap();
    store.record_turn(&a, "m", 2, "ok", None, 1.0).unwrap();
    store
        .record_turn(&b, "m", 1, "error", Some("boom"), 2.0)
        .unwrap();

    let r = store.insights().unwrap();
    assert_eq!(r.sessions, 2);
    assert_eq!(r.input_tokens, 145);
    assert_eq!(r.output_tokens, 37);
    assert_eq!(r.api_calls, 5);
    assert_eq!(r.unreported_usage_calls, 2);
    assert!(!r.legacy_usage_unverified);
    assert_eq!(r.messages, 1);
    assert_eq!(r.turns, 2);
    assert_eq!(r.turns_ok, 1);
}

#[test]
fn v1_database_is_reconciled_to_v2_on_open() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("state.db");
    // Simulate a v1 database: sessions without system_prompt, no turns table.
    {
        let conn = rusqlite::Connection::open(&path).unwrap();
        conn.execute_batch(
            "CREATE TABLE sessions (
                 id TEXT PRIMARY KEY, source TEXT NOT NULL, model TEXT,
                 parent_session_id TEXT, started_at REAL NOT NULL, ended_at REAL,
                 end_reason TEXT, title TEXT, message_count INTEGER NOT NULL DEFAULT 0,
                 input_tokens INTEGER NOT NULL DEFAULT 0,
                 output_tokens INTEGER NOT NULL DEFAULT 0,
                 api_call_count INTEGER NOT NULL DEFAULT 0);
             CREATE TABLE schema_version (version INTEGER NOT NULL);
             INSERT INTO schema_version (version) VALUES (1);
             INSERT INTO sessions (id, source, started_at) VALUES ('sess_old', 'cli', 1.0);",
        )
        .unwrap();
    }

    let store = Store::open(&path).unwrap();
    let old = SessionId::from_string("sess_old");
    // Old rows survive with a NULL prompt; new v2 APIs work immediately.
    assert_eq!(store.session_system_prompt(&old).unwrap(), None);
    store.record_turn(&old, "m", 1, "ok", None, 2.0).unwrap();
}

#[test]
fn unknown_session_is_a_typed_error() {
    let store = Store::open_in_memory().unwrap();
    let missing = SessionId::from_string("sess_missing");
    assert!(matches!(
        store.get_conversation(&missing),
        Err(regent_store::StoreError::UnknownSession(_))
    ));
}
