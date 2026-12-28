//! What WhatsApp takes besides words: files and reactions. Split from
//! `whatsapp.rs` (file-size rule).

use super::*;

/// WhatsApp Cloud media send is two calls: upload the bytes to `/media` (returns
/// a media id), then send a message referencing that id. Both are pure to build
/// (tested below); only the two HTTP calls need the live client.
#[async_trait]
impl WebhookFileSender for WhatsAppAdapter {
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
        let mime = wa_mime_for(path);
        let msg_type = wa_message_type(mime);

        // 1. Upload the media → media id.
        let part = reqwest::multipart::Part::bytes(bytes)
            .file_name(filename.clone())
            .mime_str(mime)
            .map_err(|e| GatewayError::Transport(e.to_string()))?;
        let form = reqwest::multipart::Form::new()
            .text("messaging_product", "whatsapp")
            .text("type", mime.to_owned())
            .part("file", part);
        let upload_url = format!(
            "https://graph.facebook.com/v21.0/{}/media",
            self.phone_number_id
        );
        let resp = client
            .post(at(&upload_url))
            .bearer_auth(&self.access_token)
            .multipart(form)
            .send()
            .await?;
        let parsed = accepted(resp).await?;
        let media_id = parsed.get("id").and_then(Value::as_str).ok_or_else(|| {
            GatewayError::Transport(format!("whatsapp media upload failed: {parsed}"))
        })?;

        // 2. Send the message referencing the uploaded media id.
        let body = wa_media_body(chat_id, media_id, msg_type, &filename, caption);
        let msg_url = format!(
            "https://graph.facebook.com/v21.0/{}/messages",
            self.phone_number_id
        );
        let resp = client
            .post(at(&msg_url))
            .bearer_auth(&self.access_token)
            .json(&body)
            .send()
            .await?;
        accepted(resp).await.map(drop)
    }
}

/// Best-effort extension → MIME for the multipart upload's `Content-Type` (the
/// Cloud API rejects a wrong type). Common chat attachments only.
// ponytail: extension map; swap for the `mime_guess` crate if the long tail matters.
pub(super) fn wa_mime_for(path: &Path) -> &'static str {
    match path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase()
        .as_str()
    {
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "gif" => "image/gif",
        "webp" => "image/webp",
        "mp4" => "video/mp4",
        "3gp" => "video/3gpp",
        "mp3" => "audio/mpeg",
        "ogg" | "opus" => "audio/ogg",
        "wav" => "audio/wav",
        "amr" => "audio/amr",
        "aac" => "audio/aac",
        "pdf" => "application/pdf",
        "txt" => "text/plain",
        "csv" => "text/csv",
        "json" => "application/json",
        "zip" => "application/zip",
        "doc" => "application/msword",
        "docx" => "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
        "xls" => "application/vnd.ms-excel",
        "xlsx" => "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
        "ppt" => "application/vnd.ms-powerpoint",
        "pptx" => "application/vnd.openxmlformats-officedocument.presentationml.presentation",
        _ => "application/octet-stream",
    }
}

/// The Cloud API message `type` (and body key) for a MIME type: image/audio/
/// video get their own, everything else is a `document`.
pub(super) fn wa_message_type(mime: &str) -> &'static str {
    if mime.starts_with("image/") {
        "image"
    } else if mime.starts_with("video/") {
        "video"
    } else {
        // Everything else (incl. arbitrary audio — voice notes are a separate
        // path) rides as a document so the filename + caption survive.
        "document"
    }
}

/// Builds the `/messages` body that sends an already-uploaded media id. Captions
/// ride on image/video/document (not audio); `filename` rides on documents.
pub(super) fn wa_media_body(
    to: &str,
    media_id: &str,
    msg_type: &str,
    filename: &str,
    caption: &str,
) -> Value {
    let mut media = json!({ "id": media_id });
    if !caption.is_empty() && msg_type != "audio" {
        media["caption"] = json!(caption);
    }
    if msg_type == "document" {
        media["filename"] = json!(filename);
    }
    json!({
        "messaging_product": "whatsapp",
        "to": to,
        "type": msg_type,
        msg_type: media,
    })
}

/// WhatsApp reactions are a message of `type: "reaction"` rather than a
/// separate endpoint, and they take the emoji verbatim — no shortcode mapping.
/// An empty emoji would REMOVE a reaction, which is why `validate_emoji`
/// rejecting the empty string upstream matters here.
#[async_trait]
impl WebhookReactor for WhatsAppAdapter {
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
        let url = format!(
            "https://graph.facebook.com/v21.0/{}/messages",
            self.phone_number_id
        );
        let response = client
            .post(at(&url))
            .bearer_auth(&self.access_token)
            .json(&whatsapp_reaction_body(chat_id, target, emoji))
            .send()
            .await?;
        accepted(response).await.map(drop)
    }
}

/// The reaction message body. Pure, so the shape is pinned by a test rather
/// than by a live phone number.
#[must_use]
pub(super) fn whatsapp_reaction_body(to: &str, message_id: &str, emoji: &str) -> Value {
    json!({
        "messaging_product": "whatsapp",
        "recipient_type": "individual",
        "to": to,
        "type": "reaction",
        "reaction": {"message_id": message_id, "emoji": emoji},
    })
}
