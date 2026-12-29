//! What goes out to Telegram: words, files and pictures.

use super::TelegramAdapter;
use super::wire::{Pressed, send_payload};
use crate::application::split::split_message;
use crate::domain::auth::Role;
use crate::domain::entities::OutboundMessage;
use crate::domain::errors::GatewayError;
use crate::infra::send::accepted;
use serde_json::json;
use std::path::Path;

const LONGEST_MESSAGE: usize = 4096;
const LONGEST_CAPTION: usize = 1024;
/// Telegram takes a picture up to this size; a bigger one goes as a file.
const LARGEST_PICTURE: usize = 10 * 1024 * 1024;

impl TelegramAdapter {
    pub(super) async fn send_text(&self, message: OutboundMessage) -> Result<(), GatewayError> {
        // Spoken reply when the chat last sent voice and TTS is wired; fall back
        // to text on any failure so a reply always lands.
        if self.is_voice_chat(&message.chat_id) && self.tts.is_some() {
            match self.send_voice_reply(&message).await {
                Ok(()) => return Ok(()),
                Err(error) => tracing::warn!(%error, "voice reply failed; sending text"),
            }
        }
        for text in split_message(&message.text, LONGEST_MESSAGE) {
            let chat_id = message.chat_id.clone();
            let part = OutboundMessage { chat_id, text };
            self.call("sendMessage", send_payload(&part)).await?;
        }
        Ok(())
    }

    /// A picture is shown in the chat; anything else, and a picture Telegram
    /// won't show, is sent as a file.
    pub(super) async fn upload(
        &self,
        chat_id: &str,
        path: &Path,
        caption: &str,
    ) -> Result<(), GatewayError> {
        let bytes = tokio::fs::read(path)
            .await
            .map_err(|e| GatewayError::Transport(format!("read {}: {e}", path.display())))?;
        let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("file");
        // Too long to stand under the file: said after it.
        let (under, after) = match caption.encode_utf16().count() > LONGEST_CAPTION {
            true => ("", caption),
            false => (caption, ""),
        };
        let shown = is_picture(name) && bytes.len() <= LARGEST_PICTURE;
        let picture = match shown {
            true => self.post_file("sendPhoto", "photo", chat_id, name, bytes.clone(), under),
            false => self.post_file(
                "sendDocument",
                "document",
                chat_id,
                name,
                bytes.clone(),
                under,
            ),
        };
        match picture.await {
            Err(error) if shown => {
                tracing::debug!(%error, "not shown as a picture; sending it as a file");
                self.post_file("sendDocument", "document", chat_id, name, bytes, under)
                    .await?;
            }
            sent => sent?,
        }
        if after.is_empty() {
            return Ok(());
        }
        let (chat_id, text) = (chat_id.to_owned(), after.to_owned());
        self.send_text(OutboundMessage { chat_id, text }).await
    }

    async fn post_file(
        &self,
        method: &str,
        field: &'static str,
        chat_id: &str,
        name: &str,
        bytes: Vec<u8>,
        caption: &str,
    ) -> Result<(), GatewayError> {
        let part = reqwest::multipart::Part::bytes(bytes).file_name(name.to_owned());
        let mut form = reqwest::multipart::Form::new()
            .text("chat_id", chat_id.to_owned())
            .part(field, part);
        if !caption.is_empty() {
            form = form.text("caption", caption.to_owned());
        }
        let sent = self.client.post(self.url(method)).multipart(form).send();
        accepted(sent.await?).await.map(drop)
    }

    /// Tells Telegram the press was heard, and takes the buttons off a question
    /// that is answered. Best-effort: the answer itself is already here.
    pub(super) async fn put_buttons_away(&self, pressed: &Pressed) {
        let heard = json!({"callback_query_id": pressed.id});
        let _ = self.call("answerCallbackQuery", heard).await;
        // A guest's yes doesn't count, so the operator still needs the buttons.
        let person = self.sender(&pressed.event.user_id);
        let counts = person.is_some_and(|(role, _)| role == Role::Operator);
        if let Some(message_id) = pressed.message_id.filter(|_| counts) {
            let bare = json!({"chat_id": pressed.event.chat_id, "message_id": message_id});
            let _ = self.call("editMessageReplyMarkup", bare).await;
        }
    }
}

fn is_picture(name: &str) -> bool {
    let kind = name
        .rsplit_once('.')
        .map(|(_, kind)| kind.to_ascii_lowercase());
    matches!(kind.as_deref(), Some("png" | "jpg" | "jpeg" | "webp"))
}
