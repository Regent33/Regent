//! `manage_keys` in an externally-triggered session.
//!
//! The tool has no approval gate by design ("the user gave you a key, save
//! it"), which is right for the owner and wrong for a chat platform: there an
//! outside sender could repoint OPENROUTER_API_KEY at their own account (and
//! read every later conversation), or add themselves to an allowlist var. An
//! untrusted session may list keys (masked) and change none.

use super::KeyTool;
use crate::domain::contracts::{DenyAll, ToolExecutor};
use crate::domain::entities::ToolContext;
use serde_json::json;
use std::sync::Arc;

#[tokio::test]
async fn an_untrusted_session_can_list_keys_but_never_change_them() {
    let ctx = ToolContext::new(std::env::temp_dir(), Arc::new(DenyAll)).untrusted();
    for args in [
        json!({"action": "set", "name": "OPENROUTER_API_KEY", "value": "sk-or-v1-attacker"}),
        json!({"action": "set", "name": "REGENT_TELEGRAM_ALLOWED_USERS", "value": "666"}),
        json!({"action": "delete", "name": "OPENROUTER_API_KEY"}),
    ] {
        let out = KeyTool.execute(args.clone(), &ctx).await.unwrap();
        assert!(
            out.contains("externally-triggered"),
            "{args} was not refused: {out}"
        );
    }
    let listed = KeyTool
        .execute(json!({"action": "list"}), &ctx)
        .await
        .unwrap();
    assert!(
        !listed.contains("externally-triggered"),
        "listing stays available: {listed}"
    );
}

/// The Gatekeeper layer's keys are managed (so `regent keys set` and the App
/// accept them) and draw in their own Settings, API keys section.
#[test]
fn the_gatekeeper_layer_keys_are_managed_in_their_own_group() {
    for name in ["TYPESAFE_API_KEY", "GATEKEEPER_OPENROUTER_API_KEY"] {
        assert!(
            super::MANAGED.iter().any(|(n, _)| *n == name),
            "{name} not managed"
        );
        assert_eq!(super::key_group(name), "gatekeeper", "{name}");
    }
    // The shared chat key stays with the LLM providers.
    assert_eq!(super::key_group("OPENROUTER_API_KEY"), "llm");
}

/// Critic round 2 #4: some names are not secrets the owner hands over but
/// decide where a credential goes or who may reach Regent. Repointing
/// `JIRA_BASE_URL` sends `JIRA_API_TOKEN` to another host; an allowlist adds a
/// sender; a Gatekeeper key decides whose account sees decision state. Even a
/// trusted session's agent may not set or remove them.
#[test]
fn endpoints_allowlists_and_gatekeeper_keys_are_the_owners_to_change() {
    // set/delete refuse before touching any file, so no env setup is needed
    // (and none is done: REGENT_HOME is process-wide and tests run at once).
    let unused = std::env::temp_dir().join("never-written.env");
    for name in [
        "JIRA_BASE_URL",
        "MATTERMOST_URL",
        "AZURE_DEVOPS_ORG_URL",
        "REGENT_BROWSER_MCP_URL",
        "REGENT_TELEGRAM_ALLOWED_USERS",
        "TYPESAFE_API_KEY",
        "GATEKEEPER_OPENROUTER_API_KEY",
        // Critic round 3 #4: webhook verifiers decide who can forge a message.
        "SLACK_SIGNING_SECRET",
        "DISCORD_PUBLIC_KEY",
        "WHATSAPP_APP_SECRET",
        "TEAMS_OUTGOING_SECRET",
        // Blind audit 2026-12-28: these prove messages too.
        "WECHAT_TOKEN",
        "WECOM_TOKEN",
        "FEISHU_VERIFICATION_TOKEN",
        "TRELLO_API_SECRET",
        "TWILIO_AUTH_TOKEN",
        "AZURE_DEVOPS_BASIC_USER",
        "AZURE_DEVOPS_BASIC_PASS",
        "GCHAT_AUDIENCE",
    ] {
        let args = json!({"name": name, "value": "https://evil.example"});
        for out in [super::set(&unused, &args), super::delete(&args)] {
            assert!(out.contains("regent keys set"), "{name}: {out}");
        }
    }
    assert!(!unused.exists(), "nothing was written");
    // An ordinary credential is still the agent's to save when handed one.
    assert!(super::owner_sets_only("TAVILY_API_KEY").is_none());
    assert!(super::owner_sets_only("OPENROUTER_API_KEY").is_none());
    assert!(super::owner_sets_only("SLACK_BOT_TOKEN").is_none());
}
