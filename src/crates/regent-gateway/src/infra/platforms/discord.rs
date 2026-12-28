//! Discord Gateway (WebSocket) adapter — real chat, not slash-command
//! interactions. [`socket`] holds the connection and pushes each message onto a
//! channel that `next_event` drains; replies post to the REST API with `Bot`
//! auth. Needs nothing but a bot token: no public address.
//!
//! `MESSAGE_CONTENT` is a privileged intent — the owner enables it for the bot
//! in the Discord developer portal, and Discord closes the connection until
//! they do.

mod socket;

use crate::application::split::split_message;
use crate::domain::auth::{AuthPolicy, Role};
use crate::domain::contracts::PlatformAdapter;
use crate::domain::entities::{MessageEvent, OutboundMessage};
use crate::domain::errors::GatewayError;
use crate::infra::platforms::inbox;
use crate::infra::platforms::reaction_names::percent_encode_path;
use crate::infra::platforms::telegram::Watch;
use crate::infra::send::{accepted, at, send};
use async_trait::async_trait;
use reqwest::{Method, RequestBuilder};
use serde_json::json;
use socket::Heard;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex as SyncMutex};
use tokio::sync::{Mutex, mpsc};

const API: &str = "https://discord.com/api/v10";
/// Discord asks every bot to say what it is.
const WHO: &str = "DiscordBot (https://github.com/Regent33/Regent, 1)";
const LONGEST_MESSAGE: usize = 2000;
/// The largest file Regent fetches from a chat.
const LARGEST_FILE: u64 = 25 * 1024 * 1024;

pub struct DiscordGateway {
    token: String,
    client: reqwest::Client,
    rx: Mutex<mpsc::UnboundedReceiver<Heard>>,
    /// Who may have a file fetched, and the Regent home files go to.
    people: Option<(Arc<AuthPolicy>, PathBuf)>,
    /// Newest inbound message id per channel, so `react` with no explicit id
    /// can target "the message that started this turn".
    // ponytail: last-seen only, same ceiling as the Telegram adapter's.
    last_message: SyncMutex<HashMap<String, String>>,
}

impl DiscordGateway {
    /// Spawns the connection loop. Must be called within a Tokio runtime.
    /// `watch` hears whether Discord could be reached.
    #[must_use]
    pub fn new(token: impl Into<String>, watch: Option<Watch>) -> Self {
        let token = token.into();
        let (tx, rx) = mpsc::unbounded_channel();
        tokio::spawn(socket::run(token.clone(), tx, watch));
        Self {
            token,
            client: reqwest::Client::new(),
            rx: Mutex::new(rx),
            people: None,
            last_message: SyncMutex::new(HashMap::new()),
        }
    }

    /// Fetch files for the people `auth` knows, into `home`.
    #[must_use]
    pub fn with_auth(mut self, auth: Arc<AuthPolicy>, home: PathBuf) -> Self {
        self.people = Some((auth, home));
        self
    }

    fn request(&self, method: Method, path: &str) -> RequestBuilder {
        self.client
            .request(method, at(&format!("{API}{path}")))
            .header(reqwest::header::USER_AGENT, WHO)
            .header(
                reqwest::header::AUTHORIZATION,
                format!("Bot {}", self.token),
            )
    }

    /// The turn `heard` starts. Its files are fetched for people Regent knows;
    /// a stranger's are left alone, and only their words are passed on.
    async fn event_of(&self, heard: Heard) -> MessageEvent {
        let mut event = heard.event;
        let known = self.people.as_ref().and_then(|(auth, home)| {
            let role = auth.role(&event.user_key())?;
            Some((role, home))
        });
        let Some((role, home)) = known else {
            return event;
        };
        for file in heard.files {
            let kept = self.keep(&event.chat_id, role, home, &file).await;
            event.text = inbox::described(kept, Some(&file.name), &event.text);
        }
        event
    }

    async fn keep(
        &self,
        chat: &str,
        role: Role,
        home: &Path,
        file: &socket::File,
    ) -> Result<PathBuf, GatewayError> {
        if file.size > LARGEST_FILE {
            let why = format!("it is larger than {} MB", LARGEST_FILE >> 20);
            return Err(GatewayError::Transport(why));
        }
        let answer = self.client.get(at(&file.url)).send().await?;
        if !answer.status().is_success() {
            let why = format!("Discord answered {}", answer.status().as_u16());
            return Err(GatewayError::Transport(why));
        }
        let bytes = answer.bytes().await?;
        inbox::keep(
            home,
            ("discord", chat, role),
            (Some(&file.name), &file.id),
            &bytes,
        )
        .await
    }
}

#[async_trait]
impl PlatformAdapter for DiscordGateway {
    fn platform(&self) -> &str {
        "discord"
    }

    fn markdown(&self) -> bool {
        true
    }

    async fn next_event(&self) -> Result<MessageEvent, GatewayError> {
        let heard = self.rx.lock().await.recv().await;
        let heard = heard.ok_or_else(|| GatewayError::Refused("Discord closed for good".into()))?;
        self.last_message
            .lock()
            .expect("last_message poisoned")
            .insert(heard.event.chat_id.clone(), heard.message_id.clone());
        Ok(self.event_of(heard).await)
    }

    /// `PUT /channels/{id}/messages/{id}/reactions/{emoji}/@me`. The emoji goes
    /// into a URL PATH, so it is percent-encoded; the tool has already refused
    /// anything that is not a single emoji.
    async fn react(
        &self,
        chat_id: &str,
        message_id: Option<&str>,
        emoji: &str,
    ) -> Result<(), GatewayError> {
        let last = || {
            let seen = self.last_message.lock().expect("last_message poisoned");
            seen.get(chat_id).cloned()
        };
        let target = message_id.map(str::to_owned).or_else(last).ok_or_else(|| {
            GatewayError::Transport(
                "no message to react to yet in this channel — send one first".to_owned(),
            )
        })?;
        let emoji = percent_encode_path(emoji);
        let path = format!("/channels/{chat_id}/messages/{target}/reactions/{emoji}/@me");
        let build = || {
            self.request(Method::PUT, &path)
                .header(reqwest::header::CONTENT_LENGTH, 0)
        };
        send(build).await.map(drop)
    }

    async fn send(&self, message: OutboundMessage) -> Result<(), GatewayError> {
        let path = format!("/channels/{}/messages", message.chat_id);
        for part in split_message(&message.text, LONGEST_MESSAGE) {
            let body = json!({"content": part});
            send(|| self.request(Method::POST, &path).json(&body)).await?;
        }
        Ok(())
    }

    async fn send_typing(&self, chat_id: &str) -> Result<(), GatewayError> {
        // Shows "typing…" for about 10 s. Best-effort.
        let path = format!("/channels/{chat_id}/typing");
        let _ = self.request(Method::POST, &path).body("").send().await;
        Ok(())
    }

    async fn send_file(
        &self,
        chat_id: &str,
        path: &Path,
        caption: &str,
    ) -> Result<(), GatewayError> {
        let bytes = tokio::fs::read(path)
            .await
            .map_err(|e| GatewayError::Transport(format!("read {}: {e}", path.display())))?;
        let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("file");
        let part = reqwest::multipart::Part::bytes(bytes).file_name(name.to_owned());
        let mut form = reqwest::multipart::Form::new().part("files[0]", part);
        if !caption.is_empty() {
            form = form.text("payload_json", json!({ "content": caption }).to_string());
        }
        let post = self.request(Method::POST, &format!("/channels/{chat_id}/messages"));
        accepted(post.multipart(form).send().await?).await.map(drop)
    }
}
