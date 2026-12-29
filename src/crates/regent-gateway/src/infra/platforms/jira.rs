//! Jira Cloud webhook adapter. Jira posts issue/comment *events* (not chat) as
//! JSON; we flatten each relevant event into a single [`MessageEvent`] whose
//! `chat_id` is the issue key and whose `text` is a concise human summary. The
//! agent replies by posting a comment via REST v3 (Atlassian Document Format).
//!
//! Verification: Jira can sign the raw body as `X-Hub-Signature: sha256=<hex>`
//! (HMAC-SHA256), checked in constant time. Without a secret nothing is let in:
//! the adapter can then only send. Nothing here logs the secret/token.

use super::when::written;
use crate::domain::contracts::{SendAuth, SendBody, SendRequest, WebhookAdapter, WebhookRequest};
use crate::domain::entities::{MessageEvent, OutboundMessage};
use crate::domain::errors::GatewayError;
use hmac::digest::KeyInit;
use hmac::{Hmac, Mac};
use serde_json::{Value, json};
use sha2::Sha256;

type HmacSha256 = Hmac<Sha256>;

pub struct JiraAdapter {
    webhook_secret: Option<String>,
    email: String,
    api_token: String,
    base_url: String,
}

impl JiraAdapter {
    #[must_use]
    pub fn new(
        webhook_secret: Option<String>,
        email: impl Into<String>,
        api_token: impl Into<String>,
        base_url: impl Into<String>,
    ) -> Self {
        Self {
            webhook_secret: webhook_secret.filter(|s| !s.is_empty()),
            email: email.into(),
            api_token: api_token.into(),
            base_url: base_url.into(),
        }
    }
}

impl WebhookAdapter for JiraAdapter {
    fn platform(&self) -> &str {
        "jira"
    }

    fn verify(&self, body: &[u8], signature: Option<&str>, _timestamp: Option<&str>) -> bool {
        let Some(secret) = &self.webhook_secret else {
            return false;
        };
        let Some(hex_part) = signature.and_then(|s| s.strip_prefix("sha256=")) else {
            return false;
        };
        let Ok(expected) = hex::decode(hex_part) else {
            return false;
        };
        let Ok(mut mac) = HmacSha256::new_from_slice(secret.as_bytes()) else {
            return false;
        };
        mac.update(body);
        mac.verify_slice(&expected).is_ok() // constant-time
    }

    fn parse_webhook(&self, body: &[u8]) -> Result<Vec<MessageEvent>, GatewayError> {
        let value: Value =
            serde_json::from_slice(body).map_err(|e| GatewayError::Parse(e.to_string()))?;
        let event = value
            .get("webhookEvent")
            .and_then(Value::as_str)
            .unwrap_or_default();
        let has_comment = value.pointer("/comment").is_some();
        let interesting = matches!(
            event,
            "jira:issue_created" | "jira:issue_updated" | "comment_created"
        ) || has_comment;
        if !interesting {
            return Ok(Vec::new());
        }
        let key = value
            .pointer("/issue/key")
            .and_then(Value::as_str)
            .unwrap_or("jira");
        // Comment events summarize the comment body; issue events the summary.
        let detail = if has_comment {
            value.pointer("/comment/body").and_then(Value::as_str)
        } else {
            value
                .pointer("/issue/fields/summary")
                .and_then(Value::as_str)
        }
        .unwrap_or("");
        let user = value
            .pointer("/user/accountId")
            .and_then(Value::as_str)
            .unwrap_or("jira");
        Ok(vec![MessageEvent {
            platform: "jira".to_owned(),
            chat_id: key.to_owned(),
            user_id: user.to_owned(),
            text: format!("[{event}] {key}: {detail}"),
            private: false,
        }])
    }

    fn send_request(&self, message: &OutboundMessage) -> SendRequest {
        // Jira Cloud REST v3 requires the comment body in Atlassian Document
        // Format (ADF). Auth is HTTP Basic: email + API token.
        let url = format!(
            "{}/rest/api/3/issue/{}/comment",
            self.base_url.trim_end_matches('/'),
            message.chat_id
        );
        SendRequest {
            url,
            auth: SendAuth::Basic {
                username: self.email.clone(),
                password: self.api_token.clone(),
            },
            body: SendBody::Json(json!({
                "body": {
                    "type": "doc",
                    "version": 1,
                    "content": paragraphs(&message.text)
                }
            })),
        }
    }

    fn written_at(&self, request: &WebhookRequest<'_>) -> Option<u64> {
        written(request.body, "/timestamp")
    }

    fn signature_header(&self) -> Option<&str> {
        Some("x-hub-signature")
    }

    fn max_text(&self) -> usize {
        30_000
    }

    fn hears_itself(&self) -> bool {
        true
    }
}

/// One paragraph a line. Jira refuses a document that has an empty text in it.
fn paragraphs(text: &str) -> Vec<Value> {
    text.lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| json!({ "type": "paragraph", "content": [{ "type": "text", "text": line }] }))
        .collect()
}

#[cfg(test)]
#[path = "jira_tests.rs"]
mod tests;
