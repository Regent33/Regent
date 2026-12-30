//! ADR-038 P1: light-profile routing. The P0/P4 catalog-mechanics tests (and
//! `visible_names`) live in tiering.rs.

use crate::helpers::{ScriptedProvider, make_session_manager};
use crate::tiering::visible_names;
use regent_kernel::{ChatMessage, SessionId};
use serde_json::Value;
use tempfile::TempDir;

/// One scripted assistant turn that calls `load_tools`.
fn load_tools_call() -> regent_providers::ChatResponse {
    use or_core::TokenUsage;
    regent_providers::ChatResponse {
        message: ChatMessage::assistant(
            None,
            vec![regent_kernel::ToolCall {
                id: "call_1".into(),
                name: "load_tools".into(),
                arguments: r#"{"names":["kanban"]}"#.into(),
            }],
        ),
        usage: TokenUsage::default(),
        finish_reason: Some("tool_calls".into()),
    }
}

/// One scripted assistant turn that calls `kanban` with `args`.
fn kanban_call(id: &str, args: &str) -> regent_providers::ChatResponse {
    use or_core::TokenUsage;
    regent_providers::ChatResponse {
        message: ChatMessage::assistant(
            None,
            vec![regent_kernel::ToolCall {
                id: id.into(),
                name: "kanban".into(),
                arguments: args.into(),
            }],
        ),
        usage: TokenUsage::default(),
        finish_reason: Some("tool_calls".into()),
    }
}

async fn budget(sm: &regent_deacon::SessionManager, sid: &SessionId) -> Value {
    sm.context_budget(sid).await.expect("known session")
}

fn segment_names(budget: &Value) -> Vec<String> {
    budget["segments"]
        .as_array()
        .unwrap()
        .iter()
        .map(|s| s["name"].as_str().unwrap().to_owned())
        .collect()
}

// A plain chat runs on the light profile (header leads the prompt, rare tools
// deferred) for as long as it lives. It used to be switched to the full one
// after `load_tools`, `code_task` or `delegate_task`: five tools more, and the
// provider read the whole chat again at the full price (ADR-057).
#[tokio::test]
async fn a_chat_that_loads_a_tool_goes_on_as_it_is() {
    let dir = TempDir::new().unwrap();
    let provider = ScriptedProvider::with(vec![
        load_tools_call(),
        ScriptedProvider::text_reply("loaded"),
        ScriptedProvider::text_reply("two"),
    ]);
    let (sm, _rx) = make_session_manager(&dir, provider);
    sm.install_admin(regent_deacon::AdminDeps::default());

    let sid = sm.create_session().await.unwrap();
    let born = budget(&sm, &sid).await;
    assert!(segment_names(&born).contains(&"profile_header".to_owned()));

    for said in ["please load kanban", "second"] {
        sm.run_turn(&sid, said).await.unwrap();
        assert_eq!(sm.last_turn_cache_reset(&sid).await, None, "{said}");
    }
    let now = budget(&sm, &sid).await;
    assert_eq!(segment_names(&now), segment_names(&born));
    assert_eq!(sm.store_handle().profile_stats(30.0).unwrap(), (1, 0));
}

// The kill-switch: `tools.light_profile = false` restores pre-P1 behavior
// byte-for-byte — no header, full catalog.
#[tokio::test]
async fn kill_switch_restores_full_profile_chat() {
    let dir = TempDir::new().unwrap();
    let provider = ScriptedProvider::with(vec![]);
    let tools_cfg = regent_deacon::ToolsConfig {
        light_profile: false,
        ..regent_deacon::ToolsConfig::default()
    };
    let (sm, _rx) = crate::helpers::make_session_manager_with_tools(&dir, provider, tools_cfg);
    sm.install_admin(regent_deacon::AdminDeps::default());

    let sid = sm.create_session().await.unwrap();
    let b = budget(&sm, &sid).await;
    assert!(
        !segment_names(&b).contains(&"profile_header".to_owned()),
        "kill-switch off → full profile, byte-identical to pre-P1"
    );
    assert_eq!(
        sm.store_handle().profile_stats(30.0).unwrap(),
        (0, 0),
        "no light sessions recorded"
    );
}

// Detached background jobs are agentic — never routed light (P1 exception).
#[tokio::test]
async fn detached_background_jobs_stay_full() {
    let dir = TempDir::new().unwrap();
    let provider = ScriptedProvider::with(vec![ScriptedProvider::text_reply("done")]);
    let (sm, _rx) = make_session_manager(&dir, provider);
    sm.install_admin(regent_deacon::AdminDeps::default());

    sm.run_detached_task("do a thing", None, None, async |_| {})
        .await
        .unwrap();
    assert_eq!(
        sm.store_handle().profile_stats(30.0).unwrap(),
        (0, 0),
        "a background job is born full, not light"
    );
}

// It is opened again as it was: its stored prompt owns a cache with these tools.
// And it can still ask: a reopened chat had no `ask_user` until 2026-12-28.
#[tokio::test]
async fn a_chat_is_opened_again_as_it_was_and_can_still_ask() {
    let dir = TempDir::new().unwrap();
    let (sid, born) = {
        let (sm, _rx) = make_session_manager(&dir, ScriptedProvider::with(vec![]));
        sm.install_admin(regent_deacon::AdminDeps::default());
        let sid = sm.create_session().await.unwrap();
        let born = budget(&sm, &sid).await;
        (sid, born)
    };

    // A fresh manager over the same store — the deacon restarted.
    let (sm, _rx) = make_session_manager(&dir, ScriptedProvider::with(vec![]));
    sm.install_admin(regent_deacon::AdminDeps::default());
    sm.resume_session(sid.clone()).await.unwrap();

    let again = budget(&sm, &sid).await;
    assert!(segment_names(&again).contains(&"profile_header".to_owned()));
    assert_eq!(
        again["tool_defs"]["chars"], born["tool_defs"]["chars"],
        "the same tools, `ask_user` among them"
    );
}

#[path = "light_tools.rs"]
mod light_tools;
