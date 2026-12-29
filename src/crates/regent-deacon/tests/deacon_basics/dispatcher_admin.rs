//! Admin surfaces: the in-process `regent` tool routing, config.get, cron CRUD,
//! and commands.list.

use crate::helpers::{ScriptedProvider, make_session_manager};
use regent_deacon::Dispatcher;
use serde_json::{Value, json};
use std::sync::Arc;
use tempfile::TempDir;
use tokio::sync::mpsc::unbounded_channel;

// The in-process `regent` admin tool routes through this: it must reach real
// handlers once installed, refuse turn/session-lifecycle methods, and report
// when the composition root hasn't installed the self-handle.
#[tokio::test]
async fn run_admin_command_routes_and_refuses_lifecycle() {
    let dir = TempDir::new().unwrap();
    let provider = ScriptedProvider::with(vec![]);
    let (sm, _rx) = make_session_manager(&dir, provider);

    // Not installed yet → clear refusal (no panic, no hang).
    let err = sm
        .run_admin_command("model.get", json!({}), false)
        .await
        .unwrap_err();
    assert!(err.contains("not installed"), "got: {err}");

    sm.install_admin(regent_deacon::AdminDeps::default());

    // Happy path: forwards to the live model.get handler.
    let result = sm
        .run_admin_command("model.get", json!({}), false)
        .await
        .unwrap();
    assert_eq!(result["model"], "scripted");

    // Turn/session lifecycle is off-limits to the agent.
    let err = sm
        .run_admin_command("prompt.submit", json!({}), false)
        .await
        .unwrap_err();
    assert!(err.contains("owner-only"), "got: {err}");
}

// Research finding 17 (Phase 0 of the Gatekeeper plan): the agent's `regent`
// tool reached every RPC but seven, so an injected message could run
// `config.set tools.hook_tool_start "<cmd>"` (a shell spawned on every tool
// call — no approval), answer an approval-channel question, write keys past
// manage_keys' approval, or move its own jail. These are the owner's, never
// the agent's — and an unclassified method is refused, not waved through.
#[tokio::test]
async fn agent_admin_cannot_reach_owner_only_surfaces() {
    let dir = TempDir::new().unwrap();
    let (sm, _rx) = make_session_manager(&dir, ScriptedProvider::with(vec![]));
    sm.install_admin(regent_deacon::AdminDeps::default());

    let owner_only = [
        ("question.respond", json!({"session_id": "s", "answer": {}})),
        (
            "env.set",
            json!({"name": "OPENAI_API_KEY", "value": "sk-x"}),
        ),
        ("workspace.set", json!({"session_id": "s", "root": "C:\\"})),
        ("pty.write", json!({"pty_id": "pty_x", "data": "ZGly"})),
        ("memory.approve", json!({"id": 1})),
        ("git.push", json!({})),
    ];
    for (method, params) in owner_only {
        let err = sm
            .run_admin_command(method, params, false)
            .await
            .unwrap_err();
        assert!(
            err.contains("owner-only"),
            "{method} must be refused: {err}"
        );
    }
    let err = sm
        .run_admin_command("some.future_method", json!({}), false)
        .await
        .unwrap_err();
    assert!(err.contains("isn't a Regent method"), "{err}");
}

// The plan's floor for finding 17: a session whose messages come from outside
// users gets no config write at all — and nothing else but reads.
#[tokio::test]
async fn an_untrusted_sessions_agent_may_only_read_status() {
    let dir = TempDir::new().unwrap();
    let (sm, _rx) = make_session_manager(&dir, ScriptedProvider::with(vec![]));
    sm.install_admin(regent_deacon::AdminDeps::default());
    let set = json!({"path": "model.default", "value": "x"});
    let err = sm
        .run_admin_command("config.set", set, true)
        .await
        .unwrap_err();
    assert!(err.contains("outside users"), "got: {err}");
    let err = sm
        .run_admin_command(
            "cron.add",
            json!({"name": "x", "schedule": "30m", "prompt": "y"}),
            true,
        )
        .await
        .unwrap_err();
    assert!(err.contains("outside users"), "got: {err}");
    let model = sm
        .run_admin_command("model.get", json!({}), true)
        .await
        .unwrap();
    assert_eq!(model["model"], "scripted");
}

// config.get hands the agent the whole config; the HTTP ingress token must not
// ride along into its transcript. The owner's copy is untouched.
#[tokio::test]
async fn the_agents_config_get_masks_the_http_token() {
    let dir = TempDir::new().unwrap();
    let (sm, _rx) = make_session_manager(&dir, ScriptedProvider::with(vec![]));
    let mut config = regent_deacon::DeaconConfig::default();
    config.http.token = "hunter2-token".to_owned();
    sm.install_admin(regent_deacon::AdminDeps {
        config: Some(config),
        ..Default::default()
    });
    let got = sm
        .run_admin_command("config.get", json!({}), false)
        .await
        .unwrap();
    assert_eq!(got["http"]["token"], "****");
    assert!(!got.to_string().contains("hunter2-token"));
}

#[tokio::test]
async fn dispatcher_config_get_round_trips_the_loaded_config() {
    let dir = TempDir::new().unwrap();
    let provider = ScriptedProvider::with(vec![]);
    let (sm, _rx) = make_session_manager(&dir, provider);
    let (tx, mut out_rx) = unbounded_channel();
    let cfg = regent_deacon::DeaconConfig::default();
    let expected_version = cfg.config_version;
    let d = Dispatcher::new(sm, tx).with_config(cfg);

    d.handle(regent_deacon::RpcRequest {
        jsonrpc: "2.0".into(),
        method: "config.get".into(),
        params: json!({}),
        id: Some(json!(1)),
    })
    .await;
    let v: Value = serde_json::from_str(&out_rx.recv().await.unwrap()).unwrap();
    assert_eq!(v["result"]["_config_version"], expected_version);
    assert_eq!(v["result"]["cron"]["tick_interval_secs"], 30);
}

#[tokio::test]
async fn dispatcher_cron_add_list_remove_round_trip() {
    let dir = TempDir::new().unwrap();
    let provider = ScriptedProvider::with(vec![]);
    let (sm, _rx) = make_session_manager(&dir, provider);
    let (tx, mut out_rx) = unbounded_channel();
    let repo: Arc<dyn regent_cron::JobRepository> =
        Arc::new(regent_cron::FsJobRepository::new(dir.path().join("cron")).unwrap());
    let d = Dispatcher::new(sm, tx).with_cron(repo);

    // add
    d.handle(regent_deacon::RpcRequest {
        jsonrpc: "2.0".into(),
        method: "cron.add".into(),
        params: json!({"name": "report", "schedule": "30m", "prompt": "write the report"}),
        id: Some(json!(1)),
    })
    .await;
    let v: Value = serde_json::from_str(&out_rx.recv().await.unwrap()).unwrap();
    let job_id = v["result"]["id"].as_str().unwrap().to_owned();
    assert!(job_id.starts_with("job_"));

    // list
    d.handle(regent_deacon::RpcRequest {
        jsonrpc: "2.0".into(),
        method: "cron.list".into(),
        params: json!({}),
        id: Some(json!(2)),
    })
    .await;
    let v: Value = serde_json::from_str(&out_rx.recv().await.unwrap()).unwrap();
    let jobs = v["result"].as_array().unwrap();
    assert_eq!(jobs.len(), 1);
    assert_eq!(jobs[0]["name"], "report");

    // remove
    d.handle(regent_deacon::RpcRequest {
        jsonrpc: "2.0".into(),
        method: "cron.remove".into(),
        params: json!({"id": job_id}),
        id: Some(json!(3)),
    })
    .await;
    let v: Value = serde_json::from_str(&out_rx.recv().await.unwrap()).unwrap();
    assert_eq!(v["result"]["removed"], true);

    // bad schedule is a -32602
    d.handle(regent_deacon::RpcRequest {
        jsonrpc: "2.0".into(),
        method: "cron.add".into(),
        params: json!({"name": "x", "schedule": "tuesday", "prompt": "y"}),
        id: Some(json!(4)),
    })
    .await;
    let v: Value = serde_json::from_str(&out_rx.recv().await.unwrap()).unwrap();
    assert_eq!(v["error"]["code"], -32602);
}

#[tokio::test]
async fn dispatcher_commands_list_is_non_empty() {
    let dir = TempDir::new().unwrap();
    let provider = ScriptedProvider::with(vec![]);
    let (sm, _rx) = make_session_manager(&dir, provider);
    let (tx, mut out_rx) = unbounded_channel();
    let d = Dispatcher::new(sm, tx);

    d.handle(regent_deacon::RpcRequest {
        jsonrpc: "2.0".into(),
        method: "commands.list".into(),
        params: json!({}),
        id: Some(json!(1)),
    })
    .await;

    let v: Value = serde_json::from_str(&out_rx.recv().await.unwrap()).unwrap();
    let items = v["result"].as_array().unwrap();
    assert!(!items.is_empty());

    // Full surface, not just the five chat controls: /learn (skills.create) is
    // present and marked executable over RPC, while a terminal-only command
    // (doctor) is present but marked non-executable so the UI can explain it.
    let find = |name: &str| items.iter().find(|c| c["name"] == name);
    let learn = find("learn").expect("learn command present");
    assert_eq!(
        learn["executable"], true,
        "learn runs via RPC (skills.create)"
    );
    assert_eq!(
        find("doctor").expect("doctor present")["executable"],
        false,
        "doctor has no RPC path"
    );
    // Every row carries name + description + the additive executable flag.
    for c in items {
        assert!(c["name"].is_string(), "name: {c}");
        assert!(c["description"].is_string(), "description: {c}");
        assert!(c["executable"].is_boolean(), "executable flag: {c}");
    }
}
