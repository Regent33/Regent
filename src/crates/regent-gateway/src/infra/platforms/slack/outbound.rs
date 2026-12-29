//! What Slack takes besides words: files and reactions. Split from `slack.rs`
//! (file-size rule).

use super::*;

/// Slack's three-step upload (the post-`files.upload` flow): reserve an upload
/// URL → PUT the bytes there → complete, which posts the file to the channel.
/// Only the request/response shapes are pure (tested); the three calls run on
/// the injected client.
#[async_trait]
impl WebhookFileSender for SlackAdapter {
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
        let length = bytes.len().to_string();

        // 1. Reserve an upload URL + file id (form params, POST).
        let resp = client
            .post(at(GET_UPLOAD_URL))
            .bearer_auth(&self.bot_token)
            .form(&[("filename", filename.as_str()), ("length", length.as_str())])
            .send()
            .await?;
        let reserved = accepted(resp).await?;
        let (Some(upload_url), Some(file_id)) = (
            reserved.get("upload_url").and_then(Value::as_str),
            reserved.get("file_id").and_then(Value::as_str),
        ) else {
            return Err(GatewayError::Transport(format!(
                "slack getUploadURLExternal missing url/id: {reserved}"
            )));
        };

        // 2. Upload the bytes to the reserved URL.
        let part = reqwest::multipart::Part::bytes(bytes).file_name(filename);
        let form = reqwest::multipart::Form::new().part("file", part);
        accepted(client.post(upload_url).multipart(form).send().await?).await?;

        // 3. Complete → publishes the file to the channel.
        let body = slack_complete_body(file_id, chat_id, caption);
        let resp = client
            .post(at(COMPLETE_UPLOAD_URL))
            .bearer_auth(&self.bot_token)
            .json(&body)
            .send()
            .await?;
        accepted(resp).await.map(drop)
    }
}

/// Body for `files.completeUploadExternal`: the reserved file id, the target
/// channel, and the caption as the file's initial comment (omitted when empty).
pub(super) fn slack_complete_body(file_id: &str, channel: &str, comment: &str) -> Value {
    let mut body = json!({
        "files": [{ "id": file_id }],
        "channel_id": channel,
    });
    if !comment.is_empty() {
        body["initial_comment"] = json!(comment);
    }
    body
}

/// `reactions.add` takes a workspace shortcode (`thumbsup`), never the emoji
/// itself, so the character is mapped at this edge — see `reaction_names`.
/// `already_reacted` is treated as success: the desired state is what the user
/// asked for, and it is already true.
#[async_trait]
impl WebhookReactor for SlackAdapter {
    async fn react(
        &self,
        client: &reqwest::Client,
        chat_id: &str,
        message_id: Option<&str>,
        emoji: &str,
    ) -> Result<(), GatewayError> {
        let timestamp = message_id.ok_or_else(|| {
            GatewayError::Transport(
                "no message to react to yet in this channel — send one first".to_owned(),
            )
        })?;
        let response = client
            .post(at(REACTIONS_ADD_URL))
            .bearer_auth(&self.bot_token)
            .json(&slack_reaction_body(chat_id, timestamp, emoji))
            .send()
            .await?;
        let body: Value = response.json().await?;
        // Slack answers 200 with {"ok": false, "error": ...} — checking the
        // status alone would report every failure as a success.
        if body.get("ok").and_then(Value::as_bool) == Some(true) {
            return Ok(());
        }
        match body.get("error").and_then(Value::as_str) {
            Some("already_reacted") => Ok(()),
            other => Err(GatewayError::Transport(format!(
                "slack reactions.add failed: {}",
                other.unwrap_or("unknown error")
            ))),
        }
    }
}

/// The `reactions.add` body. Pure, so the shortcode mapping is testable
/// without a workspace.
#[must_use]
pub(super) fn slack_reaction_body(channel: &str, timestamp: &str, emoji: &str) -> Value {
    json!({"channel": channel, "timestamp": timestamp, "name": slack_name(emoji)})
}
