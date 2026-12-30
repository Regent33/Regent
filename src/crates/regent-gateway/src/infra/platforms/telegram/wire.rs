//! Pure Telegram wire codec: parse a `getUpdates` body into text events and
//! build a `sendMessage` payload. No I/O — unit-tested without a token.

use crate::domain::entities::{MessageEvent, OutboundMessage};
use serde_json::{Value, json};

/// The bot itself, as `getMe` tells it.
#[derive(Debug, Clone)]
pub(super) struct Me {
    pub id: i64,
    /// Without the `@`.
    pub name: String,
}

/// Extracts text-message events from a getUpdates response body.
#[must_use]
pub fn parse_updates(body: &Value) -> Vec<MessageEvent> {
    let Some(updates) = body.get("result").and_then(Value::as_array) else {
        return Vec::new();
    };
    updates
        .iter()
        .filter_map(|update| {
            let message = update.get("message")?;
            let text = message.get("text")?.as_str()?;
            event_of(
                message.pointer("/chat/id")?,
                message.pointer("/from/id")?,
                text,
            )
        })
        .collect()
}

/// What `user` said in `chat`. A private chat has the number of the person.
fn event_of(chat: &Value, user: &Value, text: &str) -> Option<MessageEvent> {
    Some(MessageEvent {
        platform: "telegram".to_owned(),
        chat_id: chat.as_i64()?.to_string(),
        user_id: user.as_i64()?.to_string(),
        text: text.to_owned(),
        private: chat == user,
    })
}

/// Whether `message` is meant for the bot. In a group people talk to each
/// other: there it is a command, the bot's name, or an answer to the bot.
pub(super) fn is_for(message: &Value, me: &Me) -> bool {
    let kind = message.pointer("/chat/type").and_then(Value::as_str);
    if !matches!(kind, Some("group" | "supergroup")) {
        return true;
    }
    let words = ["text", "caption"].map(|field| message.get(field).and_then(Value::as_str));
    let words = words.into_iter().flatten().next().unwrap_or_default();
    if let Some(command) = words
        .split_whitespace()
        .next()
        .filter(|w| w.starts_with('/'))
    {
        return command
            .split_once('@')
            .is_none_or(|(_, whose)| whose.eq_ignore_ascii_case(&me.name));
    }
    let answers = message.pointer("/reply_to_message/from/id");
    find_name(words, me).is_some() || answers.and_then(Value::as_i64) == Some(me.id)
}

/// Where `@name` stands in `text`, however it is written.
fn find_name(text: &str, me: &Me) -> Option<usize> {
    let name = format!("@{}", me.name.to_ascii_lowercase());
    (!me.name.is_empty()).then(|| text.to_ascii_lowercase().find(&name))?
}

/// `text` without the bot's name: `/stop@my_bot` is `/stop`.
pub(super) fn without_name(text: &str, me: &Me) -> String {
    match find_name(text, me) {
        Some(at) => format!("{}{}", &text[..at], &text[at + me.name.len() + 1..])
            .trim()
            .to_owned(),
        None => text.to_owned(),
    }
}

/// A button under one of the bot's questions was pressed.
pub(super) struct Pressed {
    pub event: MessageEvent,
    /// To tell Telegram that it was heard.
    pub id: String,
    /// The question, whose buttons have done their work.
    pub message_id: Option<i64>,
}

pub(super) fn pressed(update: &Value) -> Option<Pressed> {
    let query = update.get("callback_query")?;
    let text = query.get("data").and_then(Value::as_str)?;
    Some(Pressed {
        event: event_of(
            query.pointer("/message/chat/id")?,
            query.pointer("/from/id")?,
            text,
        )?,
        id: query.get("id")?.as_str()?.to_owned(),
        message_id: query.pointer("/message/message_id").and_then(Value::as_i64),
    })
}

/// The `sendMessage` JSON payload for an outbound text reply.
#[must_use]
pub fn send_payload(message: &OutboundMessage) -> Value {
    json!({"chat_id": message.chat_id, "text": message.text})
}

/// The same for a question, with Yes and No under it. Pressing one is the same
/// as writing the command.
pub(super) fn ask_payload(message: &OutboundMessage) -> Value {
    let button = |text: &str, command: &str| json!({"text": text, "callback_data": command});
    let mut payload = send_payload(message);
    payload["reply_markup"] =
        json!({"inline_keyboard": [[button("Yes", "/approve"), button("No", "/deny")]]});
    payload
}

#[cfg(test)]
#[path = "wire_tests.rs"]
mod tests;
