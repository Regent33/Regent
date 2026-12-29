//! Feishu / Lark event-subscription adapter. Events arrive as JSON POSTs. Two
//! modes (see [`super::feishu_crypto`]):
//!
//! - **Plaintext:** authenticity is the Verification Token carried in the body.
//! - **Encrypted** (Encrypt Key set): the body is `{"encrypt": "<base64>"}`,
//!   authenticated by `X-Lark-Signature` (SHA256 over `ts ‖ nonce ‖ key ‖ body`)
//!   and decrypted with AES-256-CBC.
//!
//! A one-time `url_verification` request is answered via `handshake` (echo the
//! challenge). Replies use the `im/v1/messages` API with a tenant access token
//! (operator-supplied; auto-refresh is future work).

use super::feishu_crypto;
use crate::domain::contracts::{
    SendAuth, SendBody, SendRequest, SyncReply, WebhookAdapter, WebhookFileSender, WebhookRequest,
};
use crate::domain::entities::{MessageEvent, OutboundMessage};
use crate::domain::errors::GatewayError;
use crate::domain::gate::sent_just_now;
use async_trait::async_trait;
use serde_json::{Value, json};
use std::path::Path;

const SEND_URL: &str = "https://open.feishu.cn/open-apis/im/v1/messages?receive_id_type=chat_id";

pub struct FeishuAdapter {
    verification_token: String,
    encrypt_key: Option<String>,
    tenant_token: Option<String>,
}

impl FeishuAdapter {
    #[must_use]
    pub fn new(
        verification_token: impl Into<String>,
        encrypt_key: Option<String>,
        tenant_token: Option<String>,
    ) -> Self {
        Self {
            verification_token: verification_token.into(),
            encrypt_key: encrypt_key.filter(|k| !k.is_empty()),
            tenant_token: tenant_token.filter(|t| !t.is_empty()),
        }
    }

    /// The event JSON, decrypting the `encrypt` envelope when a key is set.
    fn decoded(&self, body: &[u8]) -> Option<Value> {
        let raw: Value = serde_json::from_slice(body).ok()?;
        match (
            &self.encrypt_key,
            raw.get("encrypt").and_then(Value::as_str),
        ) {
            (Some(key), Some(enc)) => {
                serde_json::from_slice(&feishu_crypto::decrypt(key, enc)?).ok()
            }
            _ => Some(raw),
        }
    }

    /// The Verification Token carried by the event (top-level v1.0, or under
    /// `header` in schema 2.0).
    fn body_token(value: &Value) -> Option<&str> {
        value
            .get("token")
            .and_then(Value::as_str)
            .or_else(|| value.pointer("/header/token").and_then(Value::as_str))
    }
}

impl WebhookAdapter for FeishuAdapter {
    fn platform(&self) -> &str {
        "feishu"
    }

    /// Feishu binds the signature to the nonce header, so the body-only path
    /// can't verify it — deny (the route uses `verify_request`).
    fn verify(&self, _body: &[u8], _signature: Option<&str>, _timestamp: Option<&str>) -> bool {
        false
    }

    fn verify_request(&self, request: &WebhookRequest<'_>) -> bool {
        match &self.encrypt_key {
            // Encrypted mode: SHA256(ts ‖ nonce ‖ key ‖ body) == X-Lark-Signature.
            Some(key) => {
                let (Some(sig), Some(ts), Some(nonce)) =
                    (request.signature, request.timestamp, request.nonce)
                else {
                    return false;
                };
                if !sent_just_now(ts) {
                    return false;
                }
                let expected = feishu_crypto::sign(ts, nonce, key, request.body);
                feishu_crypto::ct_eq(expected.as_bytes(), sig.as_bytes())
            }
            // Plaintext mode: authenticity is the Verification Token in the body.
            None => {
                let Some(value) = self.decoded(request.body) else {
                    return false;
                };
                Self::body_token(&value).is_some_and(|t| {
                    feishu_crypto::ct_eq(t.as_bytes(), self.verification_token.as_bytes())
                })
            }
        }
    }

    fn handshake(&self, body: &[u8]) -> Option<SyncReply> {
        let value = self.decoded(body)?;
        if value.get("type").and_then(Value::as_str) == Some("url_verification") {
            let challenge = value
                .get("challenge")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_owned();
            return Some(SyncReply::Json(json!({ "challenge": challenge })));
        }
        None
    }

    fn parse_webhook(&self, body: &[u8]) -> Result<Vec<MessageEvent>, GatewayError> {
        let Some(value) = self.decoded(body) else {
            return Err(GatewayError::Parse(
                "feishu: undecryptable callback body".to_owned(),
            ));
        };
        // Only inbound message events; other callbacks are acked empty.
        let event_type = value
            .pointer("/header/event_type")
            .or_else(|| value.get("type"))
            .and_then(Value::as_str);
        if event_type != Some("im.message.receive_v1") {
            return Ok(Vec::new());
        }
        let event = &value["event"];
        let chat = event.pointer("/message/chat_id").and_then(Value::as_str);
        // `content` is itself a JSON string, e.g. {"text":"hi"}.
        let text = event
            .pointer("/message/content")
            .and_then(Value::as_str)
            .and_then(|raw| serde_json::from_str::<Value>(raw).ok())
            .and_then(|c| c.get("text").and_then(Value::as_str).map(ToOwned::to_owned));
        let user = event
            .pointer("/sender/sender_id/open_id")
            .or_else(|| event.pointer("/sender/sender_id/user_id"))
            .and_then(Value::as_str);
        let Some(chat) = chat else {
            return Ok(Vec::new());
        };
        let Some(text) = text else {
            let what = match event
                .pointer("/message/message_type")
                .and_then(Value::as_str)
            {
                Some("image") => "a picture",
                Some("audio") => "a voice message",
                Some("media") => "a video",
                Some("file") => "a file",
                _ => return Ok(Vec::new()),
            };
            let user = user.unwrap_or(chat);
            return Ok(vec![MessageEvent::unreadable(
                "feishu", chat, user, what, "",
            )]);
        };
        Ok(vec![MessageEvent {
            platform: "feishu".to_owned(),
            chat_id: chat.to_owned(),
            user_id: user.unwrap_or(chat).to_owned(),
            text,
            private: event["message"]["chat_type"] == "p2p",
        }])
    }

    fn send_request(&self, message: &OutboundMessage) -> SendRequest {
        SendRequest {
            url: SEND_URL.to_owned(),
            auth: self
                .tenant_token
                .clone()
                .map_or(SendAuth::None, SendAuth::Bearer),
            body: SendBody::Json(json!({
                "receive_id": message.chat_id,
                "msg_type": "text",
                "content": json!({ "text": message.text }).to_string(),
            })),
        }
    }

    fn inbound_message_ids(&self, body: &[u8]) -> Vec<(String, String)> {
        let value = self.decoded(body).unwrap_or_default();
        let id = value.pointer("/event/message/message_id");
        id.and_then(Value::as_str)
            .map(|id| ("message".to_owned(), id.to_owned()))
            .into_iter()
            .collect()
    }

    fn signature_header(&self) -> Option<&str> {
        Some("x-lark-signature")
    }

    fn max_text(&self) -> usize {
        10_000
    }

    fn timestamp_header(&self) -> Option<&str> {
        Some("x-lark-request-timestamp")
    }

    fn nonce_header(&self) -> Option<&str> {
        Some("x-lark-request-nonce")
    }
}

mod files;

#[cfg(test)]
#[path = "feishu_tests.rs"]
mod tests;
