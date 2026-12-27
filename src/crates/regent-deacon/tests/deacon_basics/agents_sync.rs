//! Agent changes must reach connected views, including in-process admin edits.
use crate::helpers::{ScriptedProvider, make_session_manager};
use regent_deacon::{AdminDeps, Dispatcher, RpcRequest};
use serde_json::{Value, json};
use std::sync::Arc;
use tempfile::TempDir;

#[tokio::test]
async fn agent_crud_notifies_after_persistence_and_other_clients_read_fresh_rows() {
    let dir = TempDir::new().unwrap();
    let (writer, mut notices) = make_session_manager(&dir, ScriptedProvider::with(vec![]));
    let (reader, _reader_notices) = make_session_manager(&dir, ScriptedProvider::with(vec![]));
    for description in ["original", "updated"] {
        writer
            .agents_set("reviewer", description, "Review code", None, None)
            .unwrap();
        let event: Value =
            serde_json::from_str(&notices.try_recv().expect("change notification")).unwrap();
        assert_eq!(event["method"], "agents.changed");
        assert_eq!(
            event["params"],
            json!({"name": "reviewer", "removed": false})
        );
        assert_eq!(
            reader.agents_show("reviewer").unwrap().unwrap().description,
            description
        );
    }
    assert!(writer.agents_remove("reviewer").unwrap());
    let event: Value = serde_json::from_str(&notices.try_recv().unwrap()).unwrap();
    assert_eq!(event["method"], "agents.changed");
    assert_eq!(
        event["params"],
        json!({"name": "reviewer", "removed": true})
    );
    assert!(reader.agents_list().unwrap().is_empty());
    assert!(!writer.agents_remove("reviewer").unwrap());
    assert!(notices.try_recv().is_err(), "a missing row is not a change");
}

#[tokio::test]
async fn agent_admin_edits_notify_the_client_and_external_senders_cannot_mutate() {
    let dir = TempDir::new().unwrap();
    let (manager, mut notices) = make_session_manager(&dir, ScriptedProvider::with(vec![]));
    manager.install_admin(AdminDeps::default());
    let params = json!({"name": "planner", "description": "Plan work"});
    manager
        .run_admin_command("agents.set", params.clone(), false)
        .await
        .unwrap();
    let event: Value = serde_json::from_str(&notices.try_recv().unwrap()).unwrap();
    assert_eq!(
        event["method"], "agents.changed",
        "not lost on the admin response channel"
    );
    assert_eq!(manager.agents_list().unwrap().len(), 1);
    assert!(
        manager
            .run_admin_command("agents.set", params, true)
            .await
            .is_err()
    );
    assert!(
        manager
            .run_admin_command("agents.remove", json!({"name": "planner"}), true)
            .await
            .is_err()
    );
    assert!(notices.try_recv().is_err());
    assert_eq!(manager.agents_list().unwrap().len(), 1);
}

#[tokio::test]
async fn invalid_agent_edits_do_not_publish_changes() {
    let dir = TempDir::new().unwrap();
    let (manager, mut notices) = make_session_manager(&dir, ScriptedProvider::with(vec![]));
    let (tx, mut replies) = tokio::sync::mpsc::unbounded_channel();
    let dispatcher = Dispatcher::new(Arc::clone(&manager), tx);
    dispatcher
        .handle(RpcRequest {
            jsonrpc: "2.0".into(),
            method: "agents.set".into(),
            params: json!({"name": "two words"}),
            id: Some(json!(1)),
        })
        .await;
    let reply: Value = serde_json::from_str(&replies.try_recv().unwrap()).unwrap();
    assert_eq!(reply["error"]["code"], -32602);
    assert!(notices.try_recv().is_err());
    assert!(manager.agents_list().unwrap().is_empty());
}

/// A model making an agent from chat wrote `prompt` (the CLI's flag) and sent
/// `tools` as a list: the prompt was dropped and the list read as "every
/// tool", silently. A key `agents.set` doesn't take is refused by name, and a
/// list of tool names is the same as the comma-separated text.
#[tokio::test]
async fn agents_set_names_a_wrong_key_and_takes_tools_as_a_list() {
    let dir = TempDir::new().unwrap();
    let (manager, _notices) = make_session_manager(&dir, ScriptedProvider::with(vec![]));
    manager.install_admin(AdminDeps::default());
    let wrong = json!({"name": "ui", "description": "UI", "prompt": "Design UIs"});
    let err = manager
        .run_admin_command("agents.set", wrong, false)
        .await
        .unwrap_err();
    assert!(
        err.contains("'prompt'") && err.contains("system_prompt"),
        "{err}"
    );
    let bad_type = json!({"name": "ui", "model": 3});
    let err = manager
        .run_admin_command("agents.set", bad_type, false)
        .await
        .unwrap_err();
    assert!(err.contains("'model'"), "{err}");
    assert!(manager.agents_list().unwrap().is_empty());
    let listed = json!({"name": "ui", "description": "UI", "system_prompt": "Design UIs",
        "tools": ["file_edit", "browser"]});
    manager
        .run_admin_command("agents.set", listed, false)
        .await
        .unwrap();
    let row = manager.agents_show("ui").unwrap().unwrap();
    assert_eq!(row.tools.as_deref(), Some("file_edit,browser"));
    assert_eq!(row.system_prompt, "Design UIs");
}
