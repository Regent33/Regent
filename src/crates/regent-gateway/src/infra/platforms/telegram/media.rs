//! Inbound attachments: photos, documents and video sent TO the bot.
//!
//! Text and voice used to be the only shapes `next_event` understood, so a
//! photo update matched nothing and was dropped by the poll loop — the user
//! sent a screenshot and Regent never knew a message had arrived at all.
//! Here the file is downloaded into the artifacts area and handed to the agent
//! as a path in the turn text, which is exactly what `vision_analyze` /
//! `read_document` take.

use super::TelegramAdapter;
use crate::domain::entities::MessageEvent;
use crate::infra::platforms::inbox;
use serde_json::Value;

/// One inbound attachment, before download.
pub(super) struct Attachment {
    pub chat_id: String,
    pub user_id: String,
    pub file_id: String,
    /// The sender's message text alongside the file, if any.
    pub caption: String,
    /// Sender-provided name; photos have none.
    pub file_name: Option<String>,
}

impl TelegramAdapter {
    /// The turn an attachment starts. A stranger's stays where it is.
    pub(super) async fn attachment_event(&self, item: Attachment) -> MessageEvent {
        let name = item.file_name.as_deref();
        let text = match self.sender(&item.user_id) {
            Some((role, home)) => {
                let kept = async {
                    let bytes = self.download_file(&item.file_id).await?;
                    let whose = ("telegram", item.chat_id.as_str(), role);
                    inbox::keep(home, whose, (name, &item.file_id), &bytes).await
                };
                inbox::described(kept.await, name, &item.caption)
            }
            None => item.caption.clone(),
        };
        self.clear_voice(&item.chat_id);
        MessageEvent {
            platform: "telegram".to_owned(),
            private: item.chat_id == item.user_id,
            chat_id: item.chat_id,
            user_id: item.user_id,
            text,
        }
    }
}

/// Extracts every inbound photo / document / video attachment. Pure — the
/// download happens in `next_event`.
#[must_use]
pub(super) fn parse_attachments(body: &Value) -> Vec<Attachment> {
    let Some(updates) = body.get("result").and_then(Value::as_array) else {
        return Vec::new();
    };
    updates
        .iter()
        .filter_map(|update| {
            let message = update.get("message")?;
            // Photos arrive as a size ladder; the last entry is the largest,
            // which is the one worth looking at.
            let photo = message
                .get("photo")
                .and_then(Value::as_array)
                .and_then(|sizes| sizes.last());
            let file = photo
                .or_else(|| message.get("document"))
                .or_else(|| message.get("video"))?;
            Some(Attachment {
                chat_id: message.pointer("/chat/id")?.as_i64()?.to_string(),
                user_id: message.pointer("/from/id")?.as_i64()?.to_string(),
                file_id: file.get("file_id")?.as_str()?.to_owned(),
                caption: message
                    .get("caption")
                    .and_then(Value::as_str)
                    .unwrap_or_default()
                    .to_owned(),
                file_name: file
                    .get("file_name")
                    .and_then(Value::as_str)
                    .map(str::to_owned),
            })
        })
        .collect()
}

#[cfg(test)]
#[path = "media_tests.rs"]
mod tests;
