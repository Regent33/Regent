//! Which managed key names only the owner may change. Split from
//! `catalog.rs`, which stays the data table (ADR-045).

use super::groups::key_group;
use regent_kernel::tool_error_json;

/// Names that decide where a credential goes or who may reach Regent, not
/// secrets the owner hands over: endpoint URLs, allowlists, what proves a chat
/// app's messages, and the Gatekeeper layer's keys (whose account sees decision
/// state). The agent may not set or remove them, even in a trusted session
/// (critic round 2 #4); `env.set` from the CLI or the App is the owner's way.
#[must_use]
pub fn is_owner_only_key(name: &str) -> bool {
    name.ends_with("_URL")
        || name.contains("ALLOWED")
        || (key_group(name) == "messaging" && !ONLY_SENDS.contains(&name))
        || matches!(name, "TYPESAFE_API_KEY" | "GATEKEEPER_OPENROUTER_API_KEY")
}

/// The chat apps' keys that Regent only uses to write there. Every other one is
/// the owner's: whoever knows what proves a message can write in anybody's
/// name. A new key is too, until it is put here. `platforms/verifiers.rs` in the
/// engine's tests tries each one on the apps.
const ONLY_SENDS: &[&str] = &[
    "AZURE_DEVOPS_PAT",
    "FEISHU_TENANT_TOKEN",
    "JIRA_API_TOKEN",
    "JIRA_EMAIL",
    "LINE_CHANNEL_ACCESS_TOKEN",
    "MAILGUN_API_KEY",
    "MAILGUN_DOMAIN",
    "MAILGUN_FROM",
    "MATTERMOST_BOT_TOKEN",
    "MESSENGER_PAGE_TOKEN",
    "REGENT_DISCORD_TOKEN",
    "REGENT_TELEGRAM_TOKEN",
    "SLACK_BOT_TOKEN",
    "TRELLO_API_KEY",
    "TRELLO_TOKEN",
    "TWILIO_ACCOUNT_SID",
    "TWILIO_FROM_NUMBER",
    "TWILIO_VOICE_GREETING",
    "WECHAT_ACCESS_TOKEN",
    "WECOM_ACCESS_TOKEN",
    "WECOM_AGENT_ID",
    "WHATSAPP_ACCESS_TOKEN",
    "WHATSAPP_PHONE_NUMBER_ID",
];

/// A key must be a plain UPPER_SNAKE identifier. Anything with `=`, NUL, a
/// newline, etc. would corrupt `.env` AND — via the hot-apply `std::env::set_var`
/// in `upsert_env_var`/`remove_env_var` — PANIC the process (set_var rejects a
/// key containing `=` or NUL). The name is model-controlled, so validate it.
pub(super) fn is_valid_key_name(key: &str) -> bool {
    !key.is_empty()
        && key
            .bytes()
            .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit() || b == b'_')
}

pub(super) fn owner_sets_only(key: &str) -> Option<String> {
    is_owner_only_key(key).then(|| {
        tool_error_json(format!(
            "{key} decides where a credential is sent or who may reach Regent, so only the owner changes it: `regent keys set {key} --stdin` or Settings, API keys. Ask them."
        ))
    })
}
