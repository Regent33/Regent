//! Which managed key names only the owner may change. Split from
//! `catalog.rs`, which stays the data table (ADR-045).

/// Names that decide where a credential goes or who may reach Regent, not
/// secrets the owner hands over: endpoint URLs, allowlists, and the
/// Gatekeeper layer's keys (whose account sees decision state). The agent may
/// not set or remove them, even in a trusted session (critic round 2 #4);
/// `env.set` from the CLI or the App is the owner's way.
#[must_use]
pub(super) fn is_owner_only_key(name: &str) -> bool {
    name.ends_with("_URL")
        || name.contains("ALLOWED")
        || INGRESS_VERIFIERS.contains(&name)
        || matches!(name, "TYPESAFE_API_KEY" | "GATEKEEPER_OPENROUTER_API_KEY")
}

/// Webhook verifiers: whoever knows one can forge an inbound message, so
/// setting it is choosing who may reach Regent (critic round 3 #4).
const INGRESS_VERIFIERS: &[&str] = &[
    "DISCORD_PUBLIC_KEY",
    "FEISHU_ENCRYPT_KEY",
    "JIRA_WEBHOOK_SECRET",
    "LINE_CHANNEL_SECRET",
    "MAILGUN_SIGNING_KEY",
    "MATTERMOST_VERIFY_TOKEN",
    "MESSENGER_APP_SECRET",
    "SLACK_SIGNING_SECRET",
    "TEAMS_OUTGOING_SECRET",
    "WECHAT_ENCODING_AES_KEY",
    "WECOM_ENCODING_AES_KEY",
    "WHATSAPP_APP_SECRET",
];
