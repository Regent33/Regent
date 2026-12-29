//! WhatsApp Cloud API webhook adapter. Like Messenger it's a Meta product, so
//! inbound POSTs are signed with `X-Hub-Signature-256` (HMAC-SHA256 of the raw
//! body, hex). Replies go out via the Cloud API messages endpoint. Parse/verify/
//! build are pure — unit-testable without a token.

use super::when::written;
use crate::domain::contracts::{
    SendAuth, SendBody, SendRequest, WebhookAdapter, WebhookFileSender, WebhookReactor,
    WebhookRequest,
};
use crate::domain::entities::{MessageEvent, OutboundMessage};
use crate::domain::errors::GatewayError;
use crate::infra::send::{accepted, at};
use async_trait::async_trait;
use hmac::digest::KeyInit;
use hmac::{Hmac, Mac};
use serde_json::{Value, json};
use sha2::Sha256;
use std::path::Path;

type HmacSha256 = Hmac<Sha256>;

pub struct WhatsAppAdapter {
    app_secret: String,
    access_token: String,
    phone_number_id: String,
}

impl WhatsAppAdapter {
    #[must_use]
    pub fn new(
        app_secret: impl Into<String>,
        access_token: impl Into<String>,
        phone_number_id: impl Into<String>,
    ) -> Self {
        Self {
            app_secret: app_secret.into(),
            access_token: access_token.into(),
            phone_number_id: phone_number_id.into(),
        }
    }
}

impl WebhookAdapter for WhatsAppAdapter {
    fn platform(&self) -> &str {
        "whatsapp"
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
            let changes = entry.get("changes").and_then(Value::as_array);
            for change in changes.into_iter().flatten() {
                let messages = change.pointer("/value/messages").and_then(Value::as_array);
                for msg in messages.into_iter().flatten() {
                    let Some(from) = msg.get("from").and_then(Value::as_str) else {
                        continue;
                    };
                    let Some(text) = msg.pointer("/text/body").and_then(Value::as_str) else {
                        // A sticker, a reaction and the like need no answer.
                        if let Some((what, caption)) = sent_instead(msg) {
                            let note =
                                MessageEvent::unreadable("whatsapp", from, from, what, caption);
                            events.push(note);
                        }
                        continue;
                    };
                    events.push(MessageEvent {
                        platform: "whatsapp".to_owned(),
                        chat_id: from.to_owned(),
                        user_id: from.to_owned(),
                        text: text.to_owned(),
                        private: true,
                    });
                }
            }
        }
        Ok(events)
    }

    fn send_request(&self, message: &OutboundMessage) -> SendRequest {
        SendRequest {
            url: format!(
                "https://graph.facebook.com/v21.0/{}/messages",
                self.phone_number_id
            ),
            auth: SendAuth::Bearer(self.access_token.clone()),
            body: SendBody::Json(json!({
                "messaging_product": "whatsapp",
                "to": message.chat_id,
                "type": "text",
                "text": {"body": message.text},
            })),
        }
    }

    /// The `wamid.…` id of each inbound message, paired with the sender —
    /// which is the chat, since a Cloud API conversation is one number.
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
            for change in entry
                .get("changes")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
            {
                let messages = change.pointer("/value/messages").and_then(Value::as_array);
                for message in messages.into_iter().flatten() {
                    let (Some(from), Some(id)) = (
                        message.get("from").and_then(Value::as_str),
                        message.get("id").and_then(Value::as_str),
                    ) else {
                        continue;
                    };
                    ids.push((from.to_owned(), id.to_owned()));
                }
            }
        }
        ids
    }

    fn written_at(&self, request: &WebhookRequest<'_>) -> Option<u64> {
        written(
            request.body,
            "/entry/0/changes/0/value/messages/0/timestamp",
        )
    }

    /// Meta tries again for seven days.
    fn tries_for(&self) -> u64 {
        60 * 60 * 24 * 7
    }

    fn signature_header(&self) -> Option<&str> {
        Some("x-hub-signature-256")
    }

    fn verify_get(&self, query: &str) -> Option<String> {
        super::meta::challenge(query)
    }
}

/// What somebody sent instead of words, and the words with it.
fn sent_instead(msg: &Value) -> Option<(&'static str, &str)> {
    let kind = msg.get("type").and_then(Value::as_str)?;
    let what = match kind {
        "image" => "a picture",
        "video" => "a video",
        "audio" => "a voice message",
        "document" => "a file",
        "location" => "a place on the map",
        "contacts" => "a contact",
        _ => return None,
    };
    let caption = msg.pointer(&format!("/{kind}/caption"));
    Some((what, caption.and_then(Value::as_str).unwrap_or_default()))
}

mod outbound;
#[cfg(test)]
use outbound::{wa_media_body, wa_message_type, wa_mime_for, whatsapp_reaction_body};

#[cfg(test)]
#[path = "whatsapp_tests.rs"]
mod tests;
