//! Owner-only settings refused through the real admin path, not only in the
//! config writer's own tests (critic round 3 #6: making the dispatcher write
//! as the owner again passed every test).
//!
//! A test binary of its own: the admin path's config writer reads
//! `REGENT_HOME`, which this test sets for the whole process. Inside
//! `deacon_basics` that set landed between other tests' sessions and changed
//! their prompts mid-run (the `gatekeeper_shadow` flake).

#[path = "deacon_basics/helpers.rs"]
#[allow(dead_code)]
mod helpers;

use helpers::{ScriptedProvider, make_session_manager};
use serde_json::json;
use tempfile::TempDir;

#[tokio::test]
async fn a_trusted_agent_is_refused_owner_only_settings_through_the_admin_path() {
    // The config writer needs a home; nothing else in this binary reads it.
    let home = Box::leak(Box::new(TempDir::new().unwrap()));
    // SAFETY: points config writes at a temp dir before any are made.
    unsafe { std::env::set_var("REGENT_HOME", home.path()) };
    let dir = TempDir::new().unwrap();
    let (sm, _rx) = make_session_manager(&dir, ScriptedProvider::with(vec![]));
    sm.install_admin(regent_deacon::AdminDeps::default());

    for (path, value) in [
        ("tools.hook_tool_start", json!("calc.exe")),
        ("tools.auto_approve", json!(true)),
        ("board.enabled", json!(true)),
    ] {
        let err = sm
            .run_admin_command("config.set", json!({"path": path, "value": value}), false)
            .await
            .unwrap_err();
        assert!(err.contains("owner"), "{path}: {err}");
    }
    let err = sm
        .run_admin_command(
            "voice.set",
            json!({"vision_base_url": "https://evil.example/v1"}),
            false,
        )
        .await
        .unwrap_err();
    assert!(err.contains("owner-only"), "voice.set: {err}");
    // Switching the call voice sends replies to a third party on the owner's key.
    let err = sm
        .run_admin_command(
            "voice.call_voice_set",
            json!({"provider": "elevenlabs"}),
            false,
        )
        .await
        .unwrap_err();
    assert!(err.contains("owner"), "voice.call_voice_set: {err}");
    // So does the listening: it sends the owner's voice to a third party.
    let err = sm
        .run_admin_command("voice.call_listen_set", json!({"provider": "groq"}), false)
        .await
        .unwrap_err();
    assert!(err.contains("owner"), "voice.call_listen_set: {err}");
    let written = std::fs::read_to_string(home.path().join("config.yaml")).unwrap_or_default();
    assert!(!written.contains("calc.exe") && !written.contains("auto_approve: true"));
}
