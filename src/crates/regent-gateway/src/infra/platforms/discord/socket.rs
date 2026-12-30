//! The connection Discord sends messages over: HELLO → IDENTIFY → heartbeats,
//! and a new connection after every drop. The payloads and the parsing are pure.

use crate::domain::entities::MessageEvent;
use crate::domain::errors::GatewayError;
use crate::infra::platforms::telegram::Watch;
use crate::infra::send::at;
use futures_util::{SinkExt, StreamExt};
use serde_json::{Value, json};
use std::time::Duration;
use tokio::sync::mpsc;
use tokio_tungstenite::tungstenite::Message;

const GATEWAY_URL: &str = "wss://gateway.discord.gg/?v=10&encoding=json";
/// GUILD_MESSAGES | DIRECT_MESSAGES | MESSAGE_CONTENT.
const INTENTS: u64 = (1 << 9) | (1 << 12) | (1 << 15);
const DEFAULT_HEARTBEAT_MS: u64 = 41_250;
const PAUSE: Duration = Duration::from_secs(5);

/// One message from a person.
#[derive(Debug)]
pub(super) struct Heard {
    pub event: MessageEvent,
    /// What a later "react to that" names.
    pub message_id: String,
    pub files: Vec<File>,
}

#[derive(Debug, PartialEq, Eq)]
pub(super) struct File {
    pub id: String,
    pub name: String,
    pub url: String,
    pub size: u64,
}

/// Connects again after every drop (no resume in v1), until nobody listens or
/// Discord won't have the bot.
pub(super) async fn run(token: String, tx: mpsc::UnboundedSender<Heard>, watch: Option<Watch>) {
    let tell = |error: Option<&GatewayError>| {
        if let Some(watch) = &watch {
            watch(error);
        }
    };
    while !tx.is_closed() {
        if let Err(error) = connect_once(&token, &tx, &tell).await {
            tracing::warn!(%error, "discord connection lost");
            tell(Some(&error));
            if matches!(error, GatewayError::Refused(_)) {
                return;
            }
        }
        tokio::time::sleep(PAUSE).await;
    }
}

async fn connect_once(
    token: &str,
    tx: &mpsc::UnboundedSender<Heard>,
    tell: &impl Fn(Option<&GatewayError>),
) -> Result<(), GatewayError> {
    let lost = |e: tokio_tungstenite::tungstenite::Error| GatewayError::Transport(e.to_string());
    let address = at(GATEWAY_URL).replacen("http://", "ws://", 1);
    let (stream, _) = tokio_tungstenite::connect_async(address)
        .await
        .map_err(lost)?;
    let (mut write, mut read) = stream.split();

    // HELLO (op 10) carries the heartbeat interval.
    let hello = match read.next().await {
        Some(Ok(Message::Text(t))) => serde_json::from_str::<Value>(t.as_str()).ok(),
        _ => None,
    };
    let every = hello
        .and_then(|v| v.pointer("/d/heartbeat_interval").and_then(Value::as_u64))
        .unwrap_or(DEFAULT_HEARTBEAT_MS);
    let identify = identify_payload(token).to_string();
    write
        .send(Message::Text(identify.into()))
        .await
        .map_err(lost)?;

    let mut heartbeat = tokio::time::interval(Duration::from_millis(every));
    heartbeat.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
    // The computer slept, or the line went quiet: Discord answers every beat.
    let mut answered = true;
    let (mut seq, mut me) = (None, String::new());
    loop {
        tokio::select! {
            _ = heartbeat.tick() => {
                if !std::mem::replace(&mut answered, false) {
                    return Err(GatewayError::Transport("Discord stopped answering".into()));
                }
                let beat = heartbeat_payload(seq).to_string();
                write.send(Message::Text(beat.into())).await.map_err(lost)?;
            }
            incoming = read.next() => {
                let Some(message) = incoming else { return Ok(()) };
                let text = match message.map_err(lost)? {
                    Message::Text(text) => text,
                    Message::Close(why) => return closed(why.map(|why| u16::from(why.code))),
                    _ => continue,
                };
                let Ok(value) = serde_json::from_str::<Value>(text.as_str()) else { continue };
                seq = value.get("s").and_then(Value::as_u64).or(seq);
                match value.get("op").and_then(Value::as_u64) {
                    Some(0) => {
                        if let Some(id) = ready(&value) {
                            me = id;
                            tell(None);
                        }
                        if let Some(heard) = message_of(&value, &me) {
                            let _ = tx.send(heard);
                        }
                    }
                    // reconnect / invalid session → drop and re-identify.
                    Some(7 | 9) => return Ok(()),
                    Some(11) => answered = true,
                    _ => {}
                }
            }
        }
    }
}

/// Why Discord hung up. Two reasons don't go away by trying again.
fn closed(code: Option<u16>) -> Result<(), GatewayError> {
    let why = match code {
        Some(4004) => "the bot token is wrong or was reset",
        Some(4013 | 4014) => {
            "turn on Message Content Intent for the bot in the Discord developer portal"
        }
        _ => return Ok(()),
    };
    Err(GatewayError::Refused(why.to_owned()))
}

fn identify_payload(token: &str) -> Value {
    json!({
        "op": 2,
        "d": {
            "token": token,
            "intents": INTENTS,
            "properties": {"os": "linux", "browser": "regent", "device": "regent"},
        }
    })
}

fn heartbeat_payload(seq: Option<u64>) -> Value {
    json!({"op": 1, "d": seq})
}

/// The bot's own id, when this is Discord saying the connection stands.
fn ready(event: &Value) -> Option<String> {
    let is = event.get("t").and_then(Value::as_str) == Some("READY");
    let id = event.pointer("/d/user/id").and_then(Value::as_str);
    id.filter(|_| is).map(str::to_owned)
}

/// A message a person meant for the bot `me`: in a direct chat all of them, on
/// a server those that name it or answer it. A bot's, Regent's own included,
/// never is.
fn message_of(event: &Value, me: &str) -> Option<Heard> {
    if event.get("t").and_then(Value::as_str) != Some("MESSAGE_CREATE") {
        return None;
    }
    let data = event.get("d")?;
    let word = |path: &str| data.pointer(path).and_then(Value::as_str);
    if data.pointer("/author/bot").and_then(Value::as_bool) == Some(true) {
        return None;
    }
    let mentions = data.get("mentions").and_then(Value::as_array);
    let named = mentions.is_some_and(|all| all.iter().any(|m| m["id"] == me));
    let answers = word("/referenced_message/author/id") == Some(me);
    if word("/guild_id").is_some() && !named && !answers {
        return None;
    }
    let text = word("/content").unwrap_or_default();
    let text = text
        .replace(&format!("<@{me}>"), "")
        .replace(&format!("<@!{me}>"), "");
    let files: Vec<File> = data
        .get("attachments")
        .and_then(Value::as_array)
        .map(|all| all.iter().filter_map(file_of).collect())
        .unwrap_or_default();
    if text.trim().is_empty() && files.is_empty() {
        return None;
    }
    let channel = word("/channel_id")?;
    Some(Heard {
        event: MessageEvent {
            platform: "discord".to_owned(),
            chat_id: channel.to_owned(),
            user_id: word("/author/id").unwrap_or(channel).to_owned(),
            text: text.trim().to_owned(),
            private: word("/guild_id").is_none(),
        },
        message_id: word("/id")?.to_owned(),
        files,
    })
}

fn file_of(file: &Value) -> Option<File> {
    let word = |name: &str| file.get(name).and_then(Value::as_str).map(str::to_owned);
    Some(File {
        id: word("id")?,
        name: word("filename")?,
        url: word("url")?,
        size: file.get("size").and_then(Value::as_u64).unwrap_or_default(),
    })
}

#[cfg(test)]
#[path = "../discord_tests.rs"]
mod tests;
