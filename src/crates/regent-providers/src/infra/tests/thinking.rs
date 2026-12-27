//! Who hears a model think, from the bytes on the wire to the listener.

use crate::{
    AnthropicChat, AnthropicChatConfig, ChatProvider, ChatRequest, Effort, FallbackChat,
    OpenAiCompatChat, OpenAiCompatChatConfig, ThinkingSink, WithoutThinking,
};
use regent_kernel::ChatMessage;
use serde_json::{Value, json};
use std::sync::{Arc, Mutex};
use tokio::io::{AsyncReadExt, AsyncWriteExt};

/// A host that answers one call with `events` and gives back what it was sent.
async fn host(events: Vec<Value>) -> (String, tokio::task::JoinHandle<Value>) {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    let served = tokio::spawn(async move {
        let mut stream = loop {
            let (mut stream, _) = listener.accept().await.unwrap();
            // The Anthropic client also looks its model up.
            let mut first = [0; 4];
            stream.read_exact(&mut first).await.unwrap();
            if &first == b"POST" {
                break stream;
            }
        };
        let mut seen = Vec::new();
        let body = loop {
            let mut chunk = [0; 4096];
            let n = stream.read(&mut chunk).await.unwrap();
            seen.extend_from_slice(&chunk[..n]);
            let text = String::from_utf8_lossy(&seen).into_owned();
            if let Some((_, body)) = text.split_once("\r\n\r\n")
                && let Ok(body) = serde_json::from_str::<Value>(body)
            {
                break body;
            }
        };
        let mut reply = String::from(
            "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nConnection: close\r\n\r\n",
        );
        for event in events {
            reply += &format!("data: {event}\n\n");
        }
        stream.write_all(reply.as_bytes()).await.unwrap();
        body
    });
    (url, served)
}

type Heard = Arc<Mutex<Vec<String>>>;

fn listening() -> (ChatRequest, Heard, Heard) {
    let (thoughts, words) = (Heard::default(), Heard::default());
    let mut request = ChatRequest::new("s", vec![ChatMessage::user("hi")]);
    let heard = Arc::clone(&thoughts);
    request.on_thinking = Some(ThinkingSink::new(move |thought, ms| {
        assert!(ms > 0);
        heard.lock().unwrap().push(thought.to_owned());
    }));
    (request, thoughts, words)
}

fn openai_events() -> Vec<Value> {
    let delta = |delta: Value| json!({"choices": [{"index": 0, "delta": delta}]});
    vec![
        delta(json!({"role": "assistant", "content": ""})),
        // Some hosts say the same thing under both names.
        delta(json!({"reasoning": "let me ", "reasoning_content": "let me "})),
        delta(json!({"reasoning": "see", "content": ""})),
        delta(json!({"content": "42"})),
    ]
}

#[tokio::test]
async fn thinking_is_heard_once_and_is_not_part_of_the_reply() {
    let (url, served) = host(openai_events()).await;
    let chat = Arc::new(OpenAiCompatChat::new(OpenAiCompatChatConfig::new(
        url, "k", "m",
    )));
    let chain = FallbackChat::new(vec![chat]).unwrap();
    let (request, thoughts, words) = listening();
    let said = Arc::clone(&words);
    let on_delta = move |text: &str| said.lock().unwrap().push(text.to_owned());
    let reply = chain.complete_streaming(&request, &on_delta).await.unwrap();
    assert_eq!(*thoughts.lock().unwrap(), ["let me ", "see"]);
    assert_eq!(*words.lock().unwrap(), ["42"]);
    assert_eq!(reply.message.content.as_deref(), Some("42"));
    assert_eq!(reply.message.reasoning.as_deref(), Some("let me see"));
    assert!(request.on_thinking.unwrap().ms().is_some());
    served.await.unwrap();
}

#[tokio::test]
async fn an_anthropic_model_shows_its_thinking_only_to_a_listener() {
    let delta = |delta: Value| json!({"type": "content_block_delta", "index": 0, "delta": delta});
    let events = vec![
        delta(json!({"type": "thinking_delta", "thinking": "hmm"})),
        delta(json!({"type": "signature_delta", "signature": "sig"})),
        delta(json!({"type": "text_delta", "text": "42"})),
    ];
    for listens in [true, false] {
        let (url, served) = host(events.clone()).await;
        let chat = AnthropicChat::new(AnthropicChatConfig::new(url, "k", "claude-opus-5-6"));
        let (mut request, thoughts, _) = listening();
        if !listens {
            request.on_thinking = None;
        }
        let reply = chat.complete_streaming(&request, &|_| {}).await.unwrap();
        let sent = served.await.unwrap();
        if listens {
            assert_eq!(*thoughts.lock().unwrap(), ["hmm"]);
            assert_eq!(
                sent["thinking"],
                json!({"type": "adaptive", "display": "summarized"})
            );
        } else {
            assert!(thoughts.lock().unwrap().is_empty());
            assert!(sent.get("thinking").is_none(), "as it always was: {sent}");
        }
        // Without its signature it can't be sent back, and it isn't.
        assert_eq!(reply.message.thinking_signature, None);
    }
}

#[test]
fn a_model_says_whether_it_can_stop_thinking() {
    let openai = |model: &str| {
        let config = OpenAiCompatChatConfig::new("https://api.openai.com", "k", model);
        OpenAiCompatChat::new(config).without_thinking()
    };
    assert_eq!(openai("gpt-6-luna"), WithoutThinking::Stops);
    assert_eq!(openai("gpt-6.3-astra"), WithoutThinking::Least);
    let claude = AnthropicChatConfig::new("", "k", "claude-opus-5-6");
    let chain = FallbackChat::new(vec![Arc::new(AnthropicChat::new(claude))]).unwrap();
    assert_eq!(chain.without_thinking(), WithoutThinking::Least);
}

#[test]
fn off_is_never_undone_by_a_listener_and_the_top_levels_have_room_to_answer() {
    use crate::infra::anthropic::build_streaming_payload as payload;
    let (mut request, ..) = listening();
    request.effort = Effort::Off;
    let sent = payload("claude-opus-5", &request);
    assert_eq!(sent["thinking"], json!({"type": "disabled"}));
    assert!(
        sent.get("output_config").is_none(),
        "off goes with high or below"
    );
    // A model that doesn't think has nothing to show.
    assert!(
        payload("claude-opus-4-8", &request)
            .get("thinking")
            .is_none()
    );

    for (effort, level, room) in [
        (Effort::Ultra, "max", 64_000),
        (Effort::Max, "max", 64_000),
        (Effort::XHigh, "xhigh", 64_000),
        (Effort::High, "high", 8192),
    ] {
        request.effort = effort;
        let sent = payload("claude-opus-5-6", &request);
        assert_eq!(sent["output_config"]["effort"], level);
        assert_eq!(sent["max_tokens"], room, "{level}");
    }
}
