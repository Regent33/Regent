//! Telegram Bot API adapter (long polling). Wire parse/build are pure functions
//! (unit-testable without a token). Turn-based voice — transcribe inbound notes,
//! speak replies — lives in the [`voice`] submodule, so `MessageEvent` and the
//! runner stay text-only.

mod api;
mod media;
mod outbound;
mod reactions;
mod voice;
pub(super) mod wire;

pub use reactions::{ALLOWED as ALLOWED_REACTIONS, nearest_allowed, set_reaction_payload};
pub use wire::{parse_updates, send_payload};

use crate::domain::auth::{AuthPolicy, Role};
use crate::domain::contracts::PlatformAdapter;
use crate::domain::entities::{MessageEvent, OutboundMessage};
use crate::domain::errors::GatewayError;
use api::LONG_POLL_SECS;
use async_trait::async_trait;
use regent_kernel::{AsrProvider, TtsProvider};
use serde_json::{Value, json};
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicI64, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use wire::Me;

/// Told after every poll whether Telegram could be reached (`None`), or why not.
pub type Watch = Arc<dyn Fn(Option<&GatewayError>) + Send + Sync>;

pub struct TelegramAdapter {
    token: String,
    /// Whose servers: Telegram's, or a Bot API server of the owner's own.
    base: String,
    client: reqwest::Client,
    me: OnceLock<Me>,
    watch: Option<Watch>,
    /// Highest update_id seen; getUpdates offset = this + 1.
    offset: AtomicI64,
    /// Speech for voice notes/replies; `None` until `with_speech` (see [`voice`]).
    asr: Option<Arc<dyn AsrProvider>>,
    tts: Option<Arc<dyn TtsProvider>>,
    /// Who may have a file fetched or a note transcribed, and the Regent home
    /// files go to; `None` until `with_auth`, and then nobody may.
    people: Option<(Arc<AuthPolicy>, PathBuf)>,
    /// Chats whose last inbound was voice → reply is spoken (cleared on text).
    voice_chats: Mutex<HashSet<String>>,
    /// Newest inbound message id per chat, so `react` with no explicit id can
    /// target "the message that started this turn".
    // ponytail: adapter-local last-seen, NOT a `message_id` on `MessageEvent`.
    // Ceiling: reacting to an ARBITRARY older message needs the id plumbed
    // through the event, as replies and edits would.
    last_message: Mutex<HashMap<String, String>>,
}

impl TelegramAdapter {
    #[must_use]
    pub fn new(token: impl Into<String>) -> Self {
        Self {
            token: token.into(),
            base: api::PUBLIC.to_owned(),
            client: reqwest::Client::new(),
            me: OnceLock::new(),
            watch: None,
            offset: AtomicI64::new(0),
            asr: None,
            tts: None,
            people: None,
            voice_chats: Mutex::new(HashSet::new()),
            last_message: Mutex::new(HashMap::new()),
        }
    }

    /// Enable voice: inbound notes are transcribed by `asr`, and replies in a
    /// chat that spoke are synthesized by `tts` and sent as a voice bubble.
    #[must_use]
    pub fn with_speech(mut self, asr: Arc<dyn AsrProvider>, tts: Arc<dyn TtsProvider>) -> Self {
        self.asr = Some(asr);
        self.tts = Some(tts);
        self
    }

    /// Fetch attachments and transcribe notes for the people `auth` knows, into
    /// `home`. A stranger's file costs nothing: only their words are passed on,
    /// so that a pairing code still works.
    #[must_use]
    pub fn with_auth(mut self, auth: Arc<AuthPolicy>, home: PathBuf) -> Self {
        self.people = Some((auth, home));
        self
    }

    /// Talk to the Bot API server at `base` instead of Telegram's.
    #[must_use]
    pub fn with_server(mut self, base: &str) -> Self {
        base.trim_end_matches('/').clone_into(&mut self.base);
        self
    }

    #[must_use]
    pub fn with_watch(mut self, watch: Watch) -> Self {
        self.watch = Some(watch);
        self
    }

    /// What the sender is here, with the Regent home; `None` is a stranger.
    fn sender(&self, user_id: &str) -> Option<(Role, &Path)> {
        let (auth, home) = self.people.as_ref()?;
        Some((auth.role(&format!("telegram:{user_id}"))?, home))
    }

    /// The next update, if one came in this long poll; whoever watches is told
    /// how it went.
    async fn poll(&self) -> Result<Option<Value>, GatewayError> {
        let polled = async {
            self.hello().await?;
            let offset = self.offset.load(Ordering::Relaxed) + 1;
            // One at a time: it is handled before the next one is asked for.
            let ask = json!({"offset": offset, "timeout": LONG_POLL_SECS, "limit": 1});
            self.call("getUpdates", ask).await
        }
        .await;
        if let Some(watch) = &self.watch {
            watch(polled.as_ref().err());
        }
        let body = polled?;
        let update = body.pointer("/result/0").cloned();
        // Past it whatever it was, a message or not (e.g. an edit).
        if let Some(id) = update.as_ref().and_then(|u| u.get("update_id")?.as_i64()) {
            self.offset.fetch_max(id, Ordering::Relaxed);
        }
        Ok(update)
    }

    /// Remember what "react to that" means in the chat `message` is in.
    fn remember_message_id(&self, message: &Value) {
        let chat = message.pointer("/chat/id").and_then(Value::as_i64);
        let id = message.get("message_id").and_then(Value::as_i64);
        if let (Some(chat), Some(id)) = (chat, id) {
            let mut seen = self.last_message.lock().expect("last_message poisoned");
            seen.insert(chat.to_string(), id.to_string());
        }
    }

    /// The message a bare "react to that" means, for `chat_id`.
    fn current_message(&self, chat_id: &str) -> Option<String> {
        self.last_message
            .lock()
            .expect("last_message poisoned")
            .get(chat_id)
            .cloned()
    }

    /// The turn `update` starts, if it starts one.
    async fn event_of(&self, update: Value) -> Option<MessageEvent> {
        if let Some(pressed) = wire::pressed(&update) {
            self.put_buttons_away(&pressed).await;
            return Some(pressed.event);
        }
        let message = update.get("message")?;
        let me = self.me.get()?;
        if !wire::is_for(message, me) {
            return None;
        }
        self.remember_message_id(message);
        let body = json!({ "result": [&update] });
        // Text first; a chat that types again leaves voice mode.
        let mut event = if let Some(event) = parse_updates(&body).into_iter().next() {
            self.clear_voice(&event.chat_id);
            event
        } else if let Some(item) = media::parse_attachments(&body).into_iter().next() {
            // Downloaded, so the turn names a path the agent can look at.
            self.attachment_event(item).await
        } else {
            // Transcribed, and the chat remembered as one that spoke.
            let note = voice::parse_voice(&body).into_iter().next()?;
            self.voice_event(note).await
        };
        event.text = wire::without_name(&event.text, me);
        Some(event)
    }
}

#[async_trait]
impl PlatformAdapter for TelegramAdapter {
    fn platform(&self) -> &str {
        "telegram"
    }

    async fn next_event(&self) -> Result<MessageEvent, GatewayError> {
        loop {
            if let Some(update) = self.poll().await?
                && let Some(event) = self.event_of(update).await
            {
                return Ok(event);
            }
        }
    }

    async fn send(&self, message: OutboundMessage) -> Result<(), GatewayError> {
        self.send_text(message).await
    }

    async fn ask(&self, message: OutboundMessage) -> Result<(), GatewayError> {
        let sent = self.call("sendMessage", wire::ask_payload(&message)).await;
        sent.map(drop)
    }

    async fn react(
        &self,
        chat_id: &str,
        message_id: Option<&str>,
        emoji: &str,
    ) -> Result<(), GatewayError> {
        let target = match message_id {
            Some(id) => id.to_owned(),
            None => self.current_message(chat_id).ok_or_else(|| {
                GatewayError::Transport(
                    "no message to react to yet in this chat — send one first".to_owned(),
                )
            })?,
        };
        let payload = set_reaction_payload(chat_id, &target, emoji);
        self.call("setMessageReaction", payload).await.map(drop)
    }

    async fn send_typing(&self, chat_id: &str) -> Result<(), GatewayError> {
        // Best-effort: a failed indicator must never break the turn.
        let typing = json!({"chat_id": chat_id, "action": "typing"});
        let _ = self.call("sendChatAction", typing).await;
        Ok(())
    }

    async fn send_file(
        &self,
        chat_id: &str,
        path: &Path,
        caption: &str,
    ) -> Result<(), GatewayError> {
        self.upload(chat_id, path, caption).await
    }
}

#[cfg(test)]
#[path = "telegram/strangers_tests.rs"]
mod strangers_tests;
