//! Slack Events API webhook adapter. Slack signs the base string
//! `v0:{timestamp}:{body}` with the app signing secret (HMAC-SHA256, hex),
//! delivered as `X-Slack-Signature` with the timestamp in
//! `X-Slack-Request-Timestamp`. Verification also rejects stale timestamps (a
//! replay window). Replies go out via chat.postMessage. Parse/build are pure;
//! verify touches the wall clock only for the replay check.

use crate::domain::contracts::{
    SendAuth, SendBody, SendRequest, SyncReply, WebhookAdapter, WebhookFileSender, WebhookReactor,
};
use crate::domain::entities::{MessageEvent, OutboundMessage};
use crate::domain::errors::GatewayError;
use crate::domain::gate::sent_just_now;
use crate::infra::platforms::reaction_names::slack_name;
use crate::infra::send::{accepted, at};
use async_trait::async_trait;
use hmac::digest::KeyInit;
use hmac::{Hmac, Mac};
use serde_json::{Value, json};
use sha2::Sha256;
use std::path::Path;

type HmacSha256 = Hmac<Sha256>;

const POST_MESSAGE_URL: &str = "https://slack.com/api/chat.postMessage";
const GET_UPLOAD_URL: &str = "https://slack.com/api/files.getUploadURLExternal";
const COMPLETE_UPLOAD_URL: &str = "https://slack.com/api/files.completeUploadExternal";
const REACTIONS_ADD_URL: &str = "https://slack.com/api/reactions.add";

pub struct SlackAdapter {
    signing_secret: String,
    bot_token: String,
}

impl SlackAdapter {
    #[must_use]
    pub fn new(signing_secret: impl Into<String>, bot_token: impl Into<String>) -> Self {
        Self {
            signing_secret: signing_secret.into(),
            bot_token: bot_token.into(),
        }
    }
}

impl WebhookAdapter for SlackAdapter {
    fn platform(&self) -> &str {
        "slack"
    }

    fn verify(&self, body: &[u8], signature: Option<&str>, timestamp: Option<&str>) -> bool {
        let (Some(sig), Some(ts)) = (signature, timestamp) else {
            return false;
        };
        let Some(hex_part) = sig.strip_prefix("v0=") else {
            return false;
        };
        if !sent_just_now(ts) {
            return false; // stale or replayed
        }
        let Ok(expected) = hex::decode(hex_part) else {
            return false;
        };
        let Ok(mut mac) = HmacSha256::new_from_slice(self.signing_secret.as_bytes()) else {
            return false;
        };
        // Base string is exactly "v0:{timestamp}:{raw_body}".
        mac.update(b"v0:");
        mac.update(ts.as_bytes());
        mac.update(b":");
        mac.update(body);
        mac.verify_slice(&expected).is_ok() // constant-time
    }

    fn parse_webhook(&self, body: &[u8]) -> Result<Vec<MessageEvent>, GatewayError> {
        let value: Value =
            serde_json::from_slice(body).map_err(|e| GatewayError::Parse(e.to_string()))?;
        // The url_verification challenge is answered in `handshake`.
        if value.get("type").and_then(Value::as_str) != Some("event_callback") {
            return Ok(Vec::new());
        }
        let Some(event) = value.get("event") else {
            return Ok(Vec::new());
        };
        let kind = event.get("type").and_then(Value::as_str);
        if !matches!(kind, Some("message" | "app_mention")) {
            return Ok(Vec::new());
        }
        // Skip bot messages and edits/joins (subtype) so the agent never echoes itself.
        if event.get("bot_id").is_some() || event.get("subtype").is_some() {
            return Ok(Vec::new());
        }
        let (Some(text), Some(channel)) = (
            event.get("text").and_then(Value::as_str),
            event.get("channel").and_then(Value::as_str),
        ) else {
            return Ok(Vec::new());
        };
        // In a channel people talk to each other: Regent answers when named.
        // Slack may send that both ways; the route drops the second one.
        let me = value
            .pointer("/authorizations/0/user_id")
            .and_then(Value::as_str)
            .map(|id| format!("<@{id}>"));
        let named = kind == Some("app_mention") || me.as_ref().is_some_and(|me| text.contains(me));
        let room = event.get("channel_type").and_then(Value::as_str);
        if !named && room.is_some_and(|room| room != "im") {
            return Ok(Vec::new());
        }
        let text = me.map_or_else(|| text.to_owned(), |me| text.replace(&me, ""));
        let user = event.get("user").and_then(Value::as_str).unwrap_or(channel);
        Ok(vec![MessageEvent {
            platform: "slack".to_owned(),
            chat_id: channel.to_owned(),
            user_id: user.to_owned(),
            text: text.trim().to_owned(),
            private: room == Some("im"),
        }])
    }

    fn send_request(&self, message: &OutboundMessage) -> SendRequest {
        SendRequest {
            url: POST_MESSAGE_URL.to_owned(),
            auth: SendAuth::Bearer(self.bot_token.clone()),
            body: SendBody::Json(json!({"channel": message.chat_id, "text": message.text})),
        }
    }

    /// Slack checks a new address once: it wants the challenge back.
    fn handshake(&self, body: &[u8]) -> Option<SyncReply> {
        let value: Value = serde_json::from_slice(body).ok()?;
        let asks = value.get("type").and_then(Value::as_str) == Some("url_verification");
        asks.then(|| SyncReply::Json(json!({ "challenge": value.get("challenge") })))
    }

    /// Slack has no separate message id: `reactions.add` names a message by its
    /// `ts`, which is also what `parse_webhook` sees. Bot messages and edits are
    /// skipped for the same reason they are there — reacting to our own reply
    /// would be Regent applauding itself.
    fn inbound_message_ids(&self, body: &[u8]) -> Vec<(String, String)> {
        let Ok(value) = serde_json::from_slice::<Value>(body) else {
            return Vec::new();
        };
        let Some(event) = value.get("event") else {
            return Vec::new();
        };
        if event.get("bot_id").is_some() || event.get("subtype").is_some() {
            return Vec::new();
        }
        match (
            event.get("channel").and_then(Value::as_str),
            event.get("ts").and_then(Value::as_str),
        ) {
            (Some(channel), Some(ts)) => vec![(channel.to_owned(), ts.to_owned())],
            _ => Vec::new(),
        }
    }

    fn signature_header(&self) -> Option<&str> {
        Some("x-slack-signature")
    }

    fn timestamp_header(&self) -> Option<&str> {
        Some("x-slack-request-timestamp")
    }
}

mod outbound;
#[cfg(test)]
use outbound::{slack_complete_body, slack_reaction_body};

#[cfg(test)]
#[path = "slack_tests.rs"]
mod tests;
