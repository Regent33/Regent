//! Discord's bot: a web socket for what people write, and requests for what
//! Regent answers.

use crate::files::PNG;
use crate::town::town;
use axum::extract::ws::{CloseFrame, Message, WebSocket};
use regent_gateway::{
    AuthPolicy, AuthSnapshot, DiscordGateway, GatewayError, OutboundMessage, PlatformAdapter, Watch,
};
use serde_json::{Value, json};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::sync::mpsc::{UnboundedSender, unbounded_channel};

/// Discord's end of the socket.
#[derive(Default)]
pub struct Line {
    /// The code Discord hangs up with instead of saying hello.
    pub hang_up_with: Mutex<Option<u16>>,
    /// The bots' hellos, one for each connection.
    hellos: Mutex<Vec<Value>>,
    open: Mutex<Option<UnboundedSender<Value>>>,
}

impl Line {
    fn says(&self, kind: &str, what: Value) {
        let open = self.open.lock().unwrap();
        let event = json!({"op": 0, "t": kind, "s": 1, "d": what});
        open.as_ref().unwrap().send(event).unwrap();
    }

    fn writes(&self, id: &str, words: &str, more: Value) {
        let mut message = json!({"id": id, "channel_id": "C1", "content": words,
            "author": {"id": "U1"}});
        let message_fields = message.as_object_mut().unwrap();
        message_fields.extend(more.as_object().unwrap().clone());
        self.says("MESSAGE_CREATE", message);
    }

    fn drops(&self) {
        self.open.lock().unwrap().take();
    }

    async fn connected(&self, times: usize) {
        for _ in 0..400 {
            if self.hellos.lock().unwrap().len() >= times && self.open.lock().unwrap().is_some() {
                return;
            }
            tokio::time::sleep(Duration::from_millis(25)).await;
        }
        panic!("the bot did not connect {times} times");
    }
}

pub async fn answer_the_phone(mut socket: WebSocket, line: Arc<Line>) {
    let text = |value: Value| Message::Text(value.to_string().into());
    let hello = json!({"op": 10, "d": {"heartbeat_interval": 100}});
    socket.send(text(hello)).await.unwrap();
    let mut told = None;
    while told.is_none() {
        let Some(Ok(Message::Text(said))) = socket.recv().await else {
            return;
        };
        let said: Value = serde_json::from_str(&said).unwrap();
        told = (said["op"] == 2).then_some(said);
    }
    let refused = *line.hang_up_with.lock().unwrap();
    if let Some(code) = refused {
        let reason = "".into();
        let bye = Message::Close(Some(CloseFrame { code, reason }));
        let _ = socket.send(bye).await;
        return;
    }
    let (tx, mut rx) = unbounded_channel();
    *line.open.lock().unwrap() = Some(tx);
    line.says("READY", json!({"user": {"id": "B1"}}));
    line.hellos.lock().unwrap().extend(told);
    loop {
        tokio::select! {
            out = rx.recv() => match out {
                Some(event) => socket.send(text(event)).await.unwrap(),
                None => return, // the line is cut, without a word
            },
            said = socket.recv() => match said {
                Some(Ok(Message::Text(said))) if said.contains("\"op\":1,") || said.contains("\"op\":1}") =>
                    socket.send(text(json!({"op": 11}))).await.unwrap(),
                Some(Ok(_)) => {}
                _ => return,
            },
        }
    }
}

/// What the App shows as the state of the bot.
fn news() -> (Watch, Arc<Mutex<Vec<String>>>) {
    let seen: Arc<Mutex<Vec<String>>> = Arc::default();
    let here = Arc::clone(&seen);
    let watch: Watch = Arc::new(move |error: Option<&GatewayError>| {
        let word = error.map_or("fine".to_owned(), ToString::to_string);
        here.lock().unwrap().push(word);
    });
    (watch, seen)
}

#[tokio::test]
async fn the_bot_hears_answers_and_comes_back() {
    let (town, _alone) = town().await;
    let line = &town.discord;
    line.hellos.lock().unwrap().clear();
    let home = tempfile::tempdir().unwrap();
    let owner = AuthPolicy::new(AuthSnapshot {
        allowlist: ["discord:U1".to_owned()].into(),
        ..Default::default()
    });
    let (watch, seen) = news();
    let bot = DiscordGateway::new("made-up-discord", Some(watch))
        .with_auth(Arc::new(owner), home.path().to_owned());
    line.connected(1).await;
    let hello = line.hellos.lock().unwrap()[0].clone();
    assert_eq!(hello["d"]["token"], "made-up-discord");

    line.writes("M1", "hello", json!({}));
    let event = bot.next_event().await.unwrap();
    assert_eq!((&*event.chat_id, &*event.text), ("C1", "hello"));

    // The answer, typing, a reaction and a long one.
    let say = |text: String| OutboundMessage {
        chat_id: "C1".into(),
        text,
    };
    bot.send_typing("C1").await.unwrap();
    bot.send(say("**hi**".into())).await.unwrap();
    bot.react("C1", None, "👍").await.unwrap();
    town.answers_next(429, json!({"retry_after": 0.01}));
    bot.send(say("word ".repeat(500))).await.unwrap();
    let calls = town.calls();
    let at = |n: usize| calls[n].to.strip_prefix("discord.com/api/v10").unwrap();
    assert_eq!(at(0), "/channels/C1/typing");
    assert_eq!(at(1), "/channels/C1/messages");
    assert_eq!(calls[1].auth, "Bot made-up-discord");
    assert!(calls[1].body.contains("**hi**"));
    assert_eq!(at(2), "/channels/C1/messages/M1/reactions/%F0%9F%91%8D/@me");
    assert_eq!(calls.len(), 6, "one of its two parts was sent twice");
    assert_eq!(calls[3].body, calls[4].body);

    // A file in, a file out.
    let file = json!({"id": "A1", "filename": "dot.png", "size": 9,
        "url": "https://cdn.discordapp.com/attachments/1/A1/dot.png"});
    line.writes("M2", "look", json!({"attachments": [file]}));
    let event = bot.next_event().await.unwrap();
    assert!(
        event.text.contains("attachment saved to") && event.text.contains("look"),
        "{}",
        event.text
    );
    let picture = home.path().join("dot.png");
    std::fs::write(&picture, PNG).unwrap();
    bot.send_file("C1", &picture, "here").await.unwrap();
    let upload = town.calls().pop().unwrap().body;
    assert!(upload.contains("IHDR") && upload.contains(r#"{"content":"here"}"#));

    // The connection breaks: Regent is back by himself.
    line.drops();
    line.connected(2).await;
    line.writes("M3", "still there?", json!({}));
    assert_eq!(bot.next_event().await.unwrap().text, "still there?");
    assert_eq!(seen.lock().unwrap().last().unwrap(), "fine");
}

#[tokio::test]
async fn a_token_discord_refuses_ends_it_with_the_reason() {
    let (town, _alone) = town().await;
    for (code, why) in [(4004, "token is wrong"), (4014, "Message Content Intent")] {
        *town.discord.hang_up_with.lock().unwrap() = Some(code);
        let (watch, seen) = news();
        let bot = DiscordGateway::new("made-up-discord", Some(watch));
        let ended = bot.next_event().await;
        *town.discord.hang_up_with.lock().unwrap() = None;
        assert!(matches!(ended, Err(GatewayError::Refused(_))), "{ended:?}");
        let seen = seen.lock().unwrap();
        assert!(seen.last().unwrap().contains(why), "{seen:?}");
    }
}
