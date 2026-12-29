//! Servers you run (local Ollama, LM Studio, llama.cpp, vLLM, LiteLLM) are
//! keyless by default: a call with no key sends NO Authorization header, not
//! an empty `Bearer `. A key, when one is set, still goes as the bearer.

use crate::ChatRequest;
use crate::factory::chat_provider;
use crate::provider_kind::ProviderKind;
use regent_kernel::ChatMessage;
use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader};
use tokio::sync::mpsc::{UnboundedReceiver, unbounded_channel};

/// A one-shot host: answers one chat call (JSON, or SSE when `sse`) and
/// reports the Authorization header it saw (`None` = no header at all).
async fn host(sse: bool) -> (String, UnboundedReceiver<Option<String>>) {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    let (tx, rx) = unbounded_channel();
    tokio::spawn(async move {
        let (stream, _) = listener.accept().await.unwrap();
        let mut reader = BufReader::new(stream);
        let (mut auth, mut len, mut line) = (None, 0, String::new());
        reader.read_line(&mut line).await.unwrap();
        loop {
            let mut header = String::new();
            reader.read_line(&mut header).await.unwrap();
            let Some((key, value)) = header.trim_end().split_once(':') else {
                break;
            };
            match key.to_ascii_lowercase().as_str() {
                "authorization" => auth = Some(value.trim().to_owned()),
                "content-length" => len = value.trim().parse().unwrap(),
                _ => {}
            }
        }
        let mut body = vec![0; len];
        reader.read_exact(&mut body).await.unwrap();
        let message = serde_json::json!({"role": "assistant", "content": "ok"});
        let (kind, reply) = if sse {
            let event = serde_json::json!({"choices": [{"index": 0,
                "delta": {"content": "ok"}, "finish_reason": "stop"}]});
            (
                "text/event-stream",
                format!("data: {event}\n\ndata: [DONE]\n\n"),
            )
        } else {
            let done = serde_json::json!({"choices": [{"index": 0,
                "message": message, "finish_reason": "stop"}]});
            ("application/json", done.to_string())
        };
        let head = format!(
            "HTTP/1.1 200 OK\r\nContent-Type: {kind}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
            reply.len()
        );
        let stream = reader.get_mut();
        stream.write_all(head.as_bytes()).await.unwrap();
        stream.write_all(reply.as_bytes()).await.unwrap();
        tx.send(auth).ok();
    });
    (url, rx)
}

fn request() -> ChatRequest {
    ChatRequest::new(String::new(), vec![ChatMessage::user("hi")])
}

#[tokio::test]
async fn every_server_you_run_is_called_with_no_authorization_header() {
    let local: Vec<ProviderKind> = ProviderKind::ALL
        .into_iter()
        .filter(|k| k.is_local())
        .collect();
    assert_eq!(local.len(), 5, "ollama, lmstudio, llamacpp, vllm, litellm");
    for kind in local {
        let (url, mut seen) = host(false).await;
        let provider = chat_provider(kind, "", Some(&url), "m");
        provider.complete(&request()).await.unwrap();
        assert_eq!(seen.recv().await.unwrap(), None, "{kind:?}: no header");
    }
}

#[tokio::test]
async fn a_streamed_turn_without_a_key_sends_no_authorization_header() {
    let (url, mut seen) = host(true).await;
    let provider = chat_provider(ProviderKind::Ollama, "", Some(&url), "llama3.2");
    let sink = |_: &str| {};
    provider
        .complete_streaming(&request(), &sink)
        .await
        .unwrap();
    assert_eq!(seen.recv().await.unwrap(), None);
}

#[tokio::test]
async fn a_key_when_set_still_goes_as_the_bearer() {
    for sse in [false, true] {
        let (url, mut seen) = host(sse).await;
        let provider = chat_provider(ProviderKind::LiteLlm, "sk-master", Some(&url), "m");
        if sse {
            let sink = |_: &str| {};
            provider
                .complete_streaming(&request(), &sink)
                .await
                .unwrap();
        } else {
            provider.complete(&request()).await.unwrap();
        }
        assert_eq!(
            seen.recv().await.unwrap().as_deref(),
            Some("Bearer sk-master")
        );
    }
}

/// OpenCode's plan refuses a request that doesn't say which chat it is from.
#[test]
fn a_request_to_opencode_names_the_chat() {
    let post = |base: &str, chat: Option<&str>| {
        let config = crate::OpenAiCompatChatConfig::new(base, "k", "glm-5.4");
        let request = ChatRequest {
            chat: chat.map(str::to_owned),
            ..request()
        };
        let sent = config.post(&reqwest::Client::new(), &request).build();
        let sent = sent.unwrap();
        let session = sent.headers().get("x-opencode-session").cloned();
        (sent.url().to_string(), session)
    };
    let go = ProviderKind::OpenCodeGo.openai_base_path().0;
    let (url, session) = post(go, Some("sess_1"));
    assert_eq!(
        url,
        "https://opencode.ai/inference/go/openai/v1/chat/completions"
    );
    assert!(session.is_some());
    assert!(
        post(go, None).1.is_some(),
        "a question outside any chat too"
    );
    assert_eq!(post("https://api.stepfun.ai/step_plan", Some("a")).1, None);
}
