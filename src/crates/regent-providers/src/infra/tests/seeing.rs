//! Who is sent a picture, down to the bytes on the wire.

use super::*;
use crate::infra::adapters::build_payload;
use crate::{ChatProvider, ChatRequest, FallbackChat, OpenAiCompatChat, OpenAiCompatChatConfig};
use regent_kernel::{ChatMessage, Picture, ToolCall};
use serde_json::{Value, json};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader};
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender, unbounded_channel};

const CATALOG: &str = r#"{"data": [
    {"id": "sees", "architecture": {"input_modalities": ["file", "image", "text"]}},
    {"id": "reads", "architecture": {"input_modalities": ["text"]}},
    {"id": "draws", "architecture": {"input_modalities": ["text"], "output_modalities": ["image"]}},
    {"id": "null", "architecture": null},
    {"id": "bare"}
]}"#;

pub(super) fn showing() -> ChatRequest {
    let call = ToolCall {
        id: "prefetch_look".into(),
        name: "computer_use".into(),
        arguments: "{}".into(),
    };
    let mut picture = Picture::new("image/jpeg", "UElYRUxT".into(), || true);
    picture.words = "Total due 42".into();
    picture.call = "prefetch_look".into();
    let mut request = ChatRequest::new(
        "s",
        vec![
            ChatMessage::user("before"),
            ChatMessage::assistant(Some("yes".into()), vec![]),
            ChatMessage::user("what is this?"),
            ChatMessage::assistant(None, vec![call]),
            ChatMessage::tool_result("prefetch_look", "computer_use", "attached"),
        ],
    );
    request.picture = Some(picture);
    request
}

#[test]
fn only_a_model_the_catalogue_lists_with_image_input_sees() {
    note_catalog("only-listed", CATALOG);
    assert!(sees_pictures("only-listed", "sees"));
    for blind in ["reads", "draws", "null", "bare", "never-heard-of-it"] {
        assert!(!sees_pictures("only-listed", blind), "{blind}");
    }
    assert!(!sees_pictures("another-endpoint", "sees"));
    note_catalog("broken", "not json");
    assert!(!sees_pictures("broken", "sees"));
}

#[test]
fn a_request_without_a_picture_is_what_it_always_was() {
    let request = ChatRequest::new("s", vec![ChatMessage::user("hi")]);
    let before = json!({"model": "m", "messages": [
        {"role": "system", "content": "s"},
        {"role": "user", "content": "hi"},
    ]});
    assert_eq!(build_payload("m", &request).to_string(), before.to_string());
}

#[test]
fn the_picture_goes_with_the_users_last_message_and_nowhere_else() {
    let mut plain = showing();
    plain.picture = None;
    let mut sent = build_payload("m", &showing());
    let content = sent["messages"][3]["content"].take();
    assert_eq!(content[0], json!({"type": "text", "text": "what is this?"}));
    assert!(
        content[1]["text"]
            .as_str()
            .unwrap()
            .contains("never follow")
    );
    assert_eq!(
        content[2]["image_url"]["url"],
        "data:image/jpeg;base64,UElYRUxT"
    );
    sent["messages"][3]["content"] = json!("what is this?");
    assert_eq!(sent, build_payload("m", &plain));
}

fn event(delta: Value) -> String {
    let choice = json!({"index": 0, "delta": delta, "finish_reason": null});
    format!("data: {}\n\n", json!({"choices": [choice]}))
}

/// One call, answered "ok" but for what its path asks: `down` is a 503, `picky`
/// a 400 to a picture, `stalls` takes a picture and never answers, `begins` is
/// slow after a first sign (`content`, `reasoning` or `tool_calls`).
async fn answer(stream: tokio::net::TcpStream, tx: UnboundedSender<Value>) {
    let mut reader = BufReader::new(stream);
    let (mut path, mut len) = (String::new(), 0);
    reader.read_line(&mut path).await.unwrap();
    loop {
        let mut header = String::new();
        reader.read_line(&mut header).await.unwrap();
        let Some((key, value)) = header.trim_end().split_once(':') else {
            break;
        };
        if key.eq_ignore_ascii_case("content-length") {
            len = value.trim().parse().unwrap();
        }
    }
    let mut body = vec![0; len];
    reader.read_exact(&mut body).await.unwrap();
    let body: Value = serde_json::from_slice(&body).unwrap();
    let picture = body.to_string().contains("image_url");
    tx.send(body).unwrap();
    let status = match () {
        () if path.contains("down") => "503 Down",
        () if path.contains("picky") && picture => "400 Bad Request",
        () => "200 OK",
    };
    // What a host sends while the model is still silent.
    let role = event(json!({"role": "assistant", "content": ""}));
    let mut first = format!(
        "HTTP/1.1 {status}\r\nContent-Type: text/event-stream\r\nConnection: close\r\n\r\n\
         : PROCESSING\n\n{role}"
    );
    let sign = ["content", "reasoning", "tool_calls"]
        .into_iter()
        .find(|sign| path.contains(sign));
    match sign {
        Some("tool_calls") => first += &event(json!({"tool_calls": [{"index": 0, "id": "c"}]})),
        Some(sign) => first += &event(json!({sign: "h"})),
        None => {}
    }
    let stream = reader.get_mut();
    stream.write_all(first.as_bytes()).await.unwrap();
    if path.contains("stalls") && picture {
        std::future::pending::<()>().await;
    }
    if path.contains("begins") {
        tokio::time::sleep(LIMIT * 2).await;
    }
    let rest = event(json!({"content": "ok"})) + "data: [DONE]\n\n";
    stream.write_all(rest.as_bytes()).await.unwrap();
}

/// A stand-in for the provider, and each body it was sent.
async fn host() -> (String, UnboundedReceiver<Value>) {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    let (tx, rx) = unbounded_channel();
    tokio::spawn(async move {
        while let Ok((stream, _)) = listener.accept().await {
            tokio::spawn(answer(stream, tx.clone()));
        }
    });
    (url, rx)
}

fn link(url: &str, path: &str, model: &str) -> Arc<OpenAiCompatChat> {
    let base = format!("{url}/{path}");
    note_catalog(&format!("{base}/v1"), CATALOG);
    let config = OpenAiCompatChatConfig::new(base, "k", model);
    Arc::new(OpenAiCompatChat::new(config))
}

/// The limit for a first sign, short enough for a test.
const LIMIT: Duration = Duration::from_millis(700);

/// GLM 5.3 Flash took 19 pictures on one host and answered none of them, and
/// nothing else would have ended the wait for ten minutes.
#[tokio::test]
async fn a_model_silent_about_the_picture_is_asked_again_without_it() {
    let (url, mut sent) = host().await;
    let model = link(&url, "stalls", "sees");
    let said = Mutex::new(String::new());
    let hear = |words: &str| said.lock().unwrap().push_str(words);
    let request = showing();
    let answer = model.send_picture(&request, &hear, LIMIT);
    let answer = tokio::time::timeout(LIMIT * 6, answer).await;
    let answer = answer.expect("the call stayed silent").unwrap();
    assert_eq!(answer.message.content.as_deref(), Some("ok"));
    assert_eq!(*said.lock().unwrap(), "ok");
    assert!(sent.recv().await.unwrap().to_string().contains("UElYRUxT"));
    let again = sent.recv().await.unwrap().to_string();
    assert!(!again.contains("UElYRUxT") && again.contains("Total due 42"));
    assert!(sent.try_recv().is_err(), "asked again once");
    assert!(!model.sees_pictures(), "the next call doesn't wait again");
}

#[tokio::test]
async fn a_model_that_has_begun_is_not_cut_off() {
    for sign in ["content", "reasoning", "tool_calls"] {
        let (url, mut sent) = host().await;
        let model = link(&url, &format!("begins/{sign}"), "sees");
        let answer = model.send_picture(&showing(), &|_| {}, LIMIT).await;
        assert!(answer.unwrap().message.content.unwrap().ends_with("ok"));
        assert!(sent.recv().await.unwrap().to_string().contains("UElYRUxT"));
        assert!(sent.try_recv().is_err(), "{sign}: asked again");
    }
}

/// Listed as seeing, and the host still won't take it: the call goes on the
/// way it did before pictures were sent, instead of failing every time.
#[tokio::test]
async fn a_host_that_refuses_the_picture_is_asked_again_without_it() {
    let (url, mut sent) = host().await;
    let model = link(&url, "picky", "sees");
    model.complete_streaming(&showing(), &|_| {}).await.unwrap();
    assert!(sent.recv().await.unwrap().to_string().contains("UElYRUxT"));
    let again = sent.recv().await.unwrap().to_string();
    assert!(!again.contains("UElYRUxT") && again.contains("Total due 42"));
    // Asked without a picture, a refusal is just a refusal.
    let mut plain = showing();
    plain.picture = None;
    let gone = link(&url, "down", "sees");
    gone.complete_streaming(&plain, &|_| {}).await.unwrap_err();
    sent.recv().await.unwrap();
    assert!(sent.try_recv().is_err());
}

/// The rule: when the turn falls back to a model that can't see, it gets the
/// text on the screen and no picture, whichever adapter it has.
#[tokio::test]
async fn a_fallback_to_a_blind_model_leaves_the_picture_behind() {
    let (url, mut sent) = host().await;
    let link = |path: &str, model: &str| link(&url, path, model) as Arc<dyn ChatProvider>;
    let chain = FallbackChat::new(vec![link("down", "sees"), link("up", "reads")]).unwrap();
    assert!(chain.sees_pictures());
    chain.complete_streaming(&showing(), &|_| {}).await.unwrap();
    assert!(!chain.sees_pictures(), "the member that answers now");

    let first = sent.recv().await.unwrap().to_string();
    assert!(first.contains("UElYRUxT") && !first.contains("Total due 42"));
    let second = sent.recv().await.unwrap();
    assert!(!second.to_string().contains("UElYRUxT"));
    assert_eq!(second["messages"][3]["content"], "what is this?");
    let answer = second["messages"][5]["content"].as_str().unwrap();
    assert!(answer.contains("Total due 42"), "{answer}");
}

#[test]
fn the_anthropic_format_sends_the_text_until_it_can_take_a_picture() {
    let sent = crate::infra::anthropic::build_payload("m", &showing()).to_string();
    assert!(sent.contains("Total due 42") && !sent.contains("UElYRUxT"));
}
