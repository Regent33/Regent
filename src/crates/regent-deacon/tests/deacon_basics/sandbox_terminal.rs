//! Part H Task 6: a deacon session's terminal runs in the session's sandbox.
//! Live on Windows (the native tier); a throwaway home, never the owner's.

use crate::helpers::{ScriptedProvider, make_session_manager_with_tools};
use or_core::TokenUsage;
use regent_kernel::{ChatMessage, ToolCall};
use regent_providers::ChatResponse;
use regent_sandbox::Policy;
use regent_tools::SandboxHost;
use serde_json::{Value, json};
use std::sync::Arc;
use tempfile::TempDir;

fn terminal(command: String) -> ChatResponse {
    ChatResponse {
        message: ChatMessage::assistant(
            None,
            vec![ToolCall {
                id: "call_terminal".into(),
                name: "terminal".into(),
                arguments: json!({ "command": command }).to_string(),
            }],
        ),
        usage: TokenUsage::default(),
        finish_reason: Some("tool_calls".into()),
    }
}

/// A session in `ws` whose model runs `command` once, with the sandbox
/// installed over a fake home; returns the terminal's result.
pub(crate) async fn run_in_session(dir: &TempDir, policy: Policy, command: String) -> Value {
    let ws = dir.path().join("ws");
    let home = dir.path().join("home");
    std::fs::create_dir_all(&ws).unwrap();
    std::fs::create_dir_all(home.join(".regent")).unwrap();
    let mut script = vec![terminal(command), ScriptedProvider::text_reply("done")];
    script.extend((0..4).map(|_| ScriptedProvider::text_reply("spare")));
    let tools = regent_deacon::ToolsConfig {
        light_profile: false,
        ..regent_deacon::ToolsConfig::default()
    };
    let (sm, _rx) = make_session_manager_with_tools(dir, ScriptedProvider::with(script), tools);
    let host = SandboxHost::new(home.clone(), home.join(".regent"), policy);
    sm.install_sandbox(Arc::new(host));
    let sid = sm.create_session_with_workspace(Some(ws)).await.unwrap();
    sm.run_turn(&sid, "run it").await.unwrap();
    let history = sm.session_history(&sid).unwrap();
    let result = (history.iter())
        .find(|m| m.message.tool_name.as_deref() == Some("terminal"))
        .and_then(|m| m.message.content.clone())
        .expect("the terminal answered");
    // The line about the command; what it said stands under it.
    serde_json::from_str(result.lines().next().unwrap()).unwrap()
}

#[cfg(windows)]
#[tokio::test]
async fn a_sessions_terminal_cannot_write_outside_its_workspace() {
    let dir = TempDir::new().unwrap();
    let (inside, outside) = (dir.path().join("ws/in.txt"), dir.path().join("out.txt"));
    let line = format!(
        "echo in> \"{}\" & echo out> \"{}\"",
        inside.display(),
        outside.display()
    );
    let v = run_in_session(&dir, Policy::default(), line).await;
    assert!(inside.exists(), "{v}");
    assert!(
        !outside.exists(),
        "the session's command wrote outside: {v}"
    );
    let note = v["sandbox"].as_str().unwrap_or_default();
    assert!(note.starts_with(regent_sandbox::NATIVE_LIMITS), "{v}");
}

/// The owner switched the sandbox off: their session runs on the host.
#[tokio::test]
async fn the_owner_can_switch_their_own_sandbox_off() {
    let dir = TempDir::new().unwrap();
    let outside = dir.path().join("out.txt");
    let off = Policy {
        enabled: false,
        ..Policy::default()
    };
    let line = format!("echo out> \"{}\"", outside.display());
    let v = run_in_session(&dir, off, line).await;
    assert!(outside.exists(), "{v}");
    assert!(v.get("sandbox").is_none(), "{v}");
}

/// config.yaml saved (here by "another process") reaches the running
/// sandbox: its sessions rebuild before their next command.
#[tokio::test]
async fn a_saved_sandbox_setting_reaches_the_running_sandbox() {
    use regent_deacon::{Dispatcher, RpcRequest};
    let dir = TempDir::new().unwrap();
    let (sm, _rx) = crate::helpers::make_session_manager(&dir, ScriptedProvider::with(vec![]));
    let home = dir.path().join("home");
    std::fs::create_dir_all(&home).unwrap();
    let host = Arc::new(SandboxHost::new(
        home.clone(),
        home.join(".regent"),
        Policy::default(),
    ));
    sm.install_sandbox(Arc::clone(&host));
    let (tx, _out) = tokio::sync::mpsc::unbounded_channel();
    let d = Dispatcher::new(Arc::clone(&sm), tx).with_config_file(dir.path().to_path_buf());
    let yaml = "sandbox:\n  vm: false\n  allow_domains: [crates.io]\n";
    std::fs::write(dir.path().join("config.yaml"), yaml).unwrap();
    let req: RpcRequest =
        serde_json::from_value(json!({"jsonrpc": "2.0", "id": 1, "method": "health"})).unwrap();
    d.handle(req).await;
    let policy = host.policy();
    assert!(!policy.vm, "{policy:?}");
    assert_eq!(policy.allow_domains, ["crates.io"]);
}
