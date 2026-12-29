//! What Messenger takes besides words: files and reactions. Split from
//! `messenger.rs` (file-size rule).

use super::*;

/// Messenger file send: one multipart POST to the Send API with the bytes as
/// `filedata` and an attachment message; the attachment carries no text, so a
/// non-empty caption is sent as a follow-up text message.
#[async_trait]
impl WebhookFileSender for MessengerAdapter {
    async fn send_file(
        &self,
        client: &reqwest::Client,
        chat_id: &str,
        path: &Path,
        caption: &str,
    ) -> Result<(), GatewayError> {
        let bytes = tokio::fs::read(path)
            .await
            .map_err(|e| GatewayError::Transport(format!("read {}: {e}", path.display())))?;
        let filename = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("file")
            .to_owned();
        let recipient = json!({ "id": chat_id }).to_string();
        let message = json!({
            "attachment": { "type": attachment_kind(path), "payload": { "is_reusable": false } }
        })
        .to_string();
        let part = reqwest::multipart::Part::bytes(bytes).file_name(filename);
        let form = reqwest::multipart::Form::new()
            .text("recipient", recipient)
            .text("message", message)
            .part("filedata", part);
        let sent = client
            .post(at(GRAPH_SEND_URL))
            .bearer_auth(&self.page_access_token)
            .multipart(form)
            .send()
            .await?;
        accepted(sent).await?;
        if !caption.is_empty() {
            let _ = client
                .post(at(GRAPH_SEND_URL))
                .bearer_auth(&self.page_access_token)
                .json(&json!({
                    "recipient": { "id": chat_id },
                    "messaging_type": "RESPONSE",
                    "message": { "text": caption },
                }))
                .send()
                .await;
        }
        Ok(())
    }
}

/// Messenger attachment type for a local file, by extension (it has image /
/// video / audio / file categories).
pub(super) fn attachment_kind(path: &Path) -> &'static str {
    match path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase()
        .as_str()
    {
        "png" | "jpg" | "jpeg" | "gif" | "webp" => "image",
        "mp4" | "mov" | "webm" => "video",
        "mp3" | "wav" | "ogg" | "m4a" | "aac" => "audio",
        _ => "file",
    }
}

/// Messenger reactions ride the Send API as a `sender_action`, and accept only
/// seven fixed values — so the emoji is resolved onto one at this edge (see
/// `reaction_names`) rather than being sent through to a 400.
#[async_trait]
impl WebhookReactor for MessengerAdapter {
    async fn react(
        &self,
        client: &reqwest::Client,
        chat_id: &str,
        message_id: Option<&str>,
        emoji: &str,
    ) -> Result<(), GatewayError> {
        let target = message_id.ok_or_else(|| {
            GatewayError::Transport(
                "no message to react to yet in this chat — send one first".to_owned(),
            )
        })?;
        let response = client
            .post(at(GRAPH_SEND_URL))
            .bearer_auth(&self.page_access_token)
            .json(&messenger_reaction_body(chat_id, target, emoji))
            .send()
            .await?;
        accepted(response).await.map(drop)
    }
}

/// The `sender_action: "react"` body. Pure, so the fixed-set mapping is pinned
/// by a test rather than by a live page token.
#[must_use]
pub(super) fn messenger_reaction_body(recipient: &str, message_id: &str, emoji: &str) -> Value {
    json!({
        "recipient": {"id": recipient},
        "sender_action": "react",
        "payload": {"message_id": message_id, "reaction": messenger_name(emoji)},
    })
}
