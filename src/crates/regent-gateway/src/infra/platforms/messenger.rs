//! Facebook Messenger webhook adapter. Inbound events arrive as POSTs signed
//! with `X-Hub-Signature-256` (HMAC-SHA256 of the raw body, hex). Parse/verify/
//! build are pure — unit-testable without a token; only the send is live.

use super::when::written;
use crate::domain::contracts::{
    SendAuth, SendBody, SendRequest, WebhookAdapter, WebhookFileSender, WebhookReactor,
    WebhookRequest,
};
use crate::domain::entities::{MessageEvent, OutboundMessage};
use crate::domain::errors::GatewayError;
use crate::infra::platforms::reaction_names::messenger_name;
use crate::infra::send::{accepted, at};
use async_trait::async_trait;
use hmac::digest::KeyInit;
use hmac::{Hmac, Mac};
use serde_json::{Value, json};
use sha2::Sha256;
use std::path::Path;

type HmacSha256 = Hmac<Sha256>;

const GRAPH_SEND_URL: &str = "https://graph.facebook.com/v21.0/me/messages";

pub struct MessengerAdapter {
    app_secret: String,
    page_access_token: String,
}

impl MessengerAdapter {
    #[must_use]
    pub fn new(app_secret: impl Into<String>, page_access_token: impl Into<String>) -> Self {
        Self {
            app_secret: app_secret.into(),
            page_access_token: page_access_token.into(),
        }
    }
}

impl WebhookAdapter for MessengerAdapter {
    fn platform(&self) -> &str {
        "messenger"
    }

    fn verify(&self, body: &[u8], signature: Option<&str>, _timestamp: Option<&str>) -> bool {
        let Some(hex_part) = signature.and_then(|s| s.strip_prefix("sha256=")) else {
            return false;
        };
        let Ok(expected) = hex::decode(hex_part) else {
            return false;
        };
        let Ok(mut mac) = HmacSha256::new_from_slice(self.app_secret.as_bytes()) else {
            return false;
        };
        mac.update(body);
        mac.verify_slice(&expected).is_ok() // constant-time
    }

    fn parse_webhook(&self, body: &[u8]) -> Result<Vec<MessageEvent>, GatewayError> {
        let value: Value =
            serde_json::from_slice(body).map_err(|e| GatewayError::Parse(e.to_string()))?;
        let mut events = Vec::new();
        let entries = value.get("entry").and_then(Value::as_array);
        for entry in entries.into_iter().flatten() {
            let messaging = entry.get("messaging").and_then(Value::as_array);
            for m in messaging.into_iter().flatten() {
                // Deliveries and reads have no message; an echo is Regent's own.
                let echo = m.pointer("/message/is_echo").and_then(Value::as_bool);
                let sender = m.pointer("/sender/id").and_then(Value::as_str);
                let Some(sender) = sender.filter(|_| echo != Some(true)) else {
                    continue;
                };
                let Some(text) = m.pointer("/message/text").and_then(Value::as_str) else {
                    if m.pointer("/message/attachments/0").is_some() {
                        let (app, what) = ("messenger", "a picture or a file");
                        events.push(MessageEvent::unreadable(app, sender, sender, what, ""));
                    }
                    continue;
                };
                events.push(MessageEvent {
                    platform: "messenger".to_owned(),
                    chat_id: sender.to_owned(),
                    user_id: sender.to_owned(),
                    text: text.to_owned(),
                    private: true,
                });
            }
        }
        Ok(events)
    }

    fn send_request(&self, message: &OutboundMessage) -> SendRequest {
        SendRequest {
            url: GRAPH_SEND_URL.to_owned(),
            auth: SendAuth::Bearer(self.page_access_token.clone()),
            body: SendBody::Json(json!({
                "recipient": {"id": message.chat_id},
                "messaging_type": "RESPONSE",
                "message": {"text": message.text},
            })),
        }
    }

    /// The `mid.…` id of each inbound message, paired with its sender (the
    /// chat). Same walk as `parse_webhook`, reading a different field.
    fn inbound_message_ids(&self, body: &[u8]) -> Vec<(String, String)> {
        let Ok(value) = serde_json::from_slice::<Value>(body) else {
            return Vec::new();
        };
        let mut ids = Vec::new();
        for entry in value
            .get("entry")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
        {
            for m in entry
                .get("messaging")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
            {
                let (Some(sender), Some(mid)) = (
                    m.pointer("/sender/id").and_then(Value::as_str),
                    m.pointer("/message/mid").and_then(Value::as_str),
                ) else {
                    continue;
                };
                ids.push((sender.to_owned(), mid.to_owned()));
            }
        }
        ids
    }

    fn written_at(&self, request: &WebhookRequest<'_>) -> Option<u64> {
        written(request.body, "/entry/0/messaging/0/timestamp")
    }

    /// Meta tries again for 36 hours.
    fn tries_for(&self) -> u64 {
        60 * 60 * 36
    }

    fn signature_header(&self) -> Option<&str> {
        Some("x-hub-signature-256")
    }

    fn verify_get(&self, query: &str) -> Option<String> {
        super::meta::challenge(query)
    }

    fn max_text(&self) -> usize {
        2000
    }
}

mod outbound;
#[cfg(test)]
use outbound::messenger_reaction_body;

#[cfg(test)]
#[path = "messenger_tests.rs"]
mod tests;
