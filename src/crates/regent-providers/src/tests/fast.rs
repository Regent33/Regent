//! Which requests ask for the fast queue, and what happens when it is refused.

use super::*;
use crate::ChatProvider;
use crate::infra::openai_compat::{OpenAiCompatChat, OpenAiCompatChatConfig, payload_for};
use std::sync::{Arc, Mutex};
use tokio::io::{AsyncReadExt, AsyncWriteExt};

fn asking(fast: bool) -> ChatRequest {
    let mut request = ChatRequest::new("s", vec![regent_kernel::ChatMessage::user("hi")]);
    request.fast = fast;
    request
}

#[test]
fn only_a_provider_that_has_it_is_asked_and_only_when_it_is_on() {
    let tier = |base: &str, model: &str, fast: bool| {
        let config = OpenAiCompatChatConfig::new(base, "", model);
        payload_for(&config, &asking(fast))
            .get("service_tier")
            .cloned()
    };
    let fast = Some(json!("fast"));
    assert_eq!(tier("https://api.openai.com", "gpt-6.1-terra", true), fast);
    assert_eq!(
        tier("https://openrouter.ai/api", "z-ai/glm-5.3-flash", true),
        fast
    );
    assert_eq!(tier("https://api.openai.com", "gpt-6.1-terra", false), None);
    assert_eq!(tier("https://api.openai.com", "gpt-6-pro", true), None);
    assert_eq!(
        tier(
            "https://integrate.api.nvidia.com",
            "z-ai/glm-5.3-flash",
            true
        ),
        None
    );
    let claude = |model| anthropic("https://api.anthropic.com", model);
    assert_eq!(claude("claude-opus-5-5"), FastMode::Yes);
    for model in ["claude-opus-5-6", "claude-sonnet-5-6", "claude-opus-5"] {
        assert_eq!(claude(model), FastMode::No, "{model}");
    }
}

/// Answers a request that wants something with `status`, and a plain one with `ok`.
async fn refusing(status: &'static str, ok: &'static str) -> (String, Arc<Mutex<Vec<String>>>) {
    let door = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let base = format!("http://{}", door.local_addr().unwrap());
    let seen: Arc<Mutex<Vec<String>>> = Arc::default();
    let kept = Arc::clone(&seen);
    tokio::spawn(async move {
        loop {
            let (mut socket, _) = door.accept().await.unwrap();
            let mut text = String::new();
            let mut chunk = [0u8; 4096];
            while !text.contains("\r\n\r\n") || !text.trim_end().ends_with('}') {
                let n = socket.read(&mut chunk).await.unwrap();
                text.push_str(&String::from_utf8_lossy(&chunk[..n]));
            }
            let (fast, effort) = (text.contains("\"fast\""), text.contains("reasoning_effort"));
            let kind = match (fast, effort) {
                (true, _) => "fast",
                (_, true) => "asked for more",
                _ => "plain",
            };
            kept.lock().unwrap().push(kind.into());
            let (head, body) = if kind != "plain" {
                (status, "{}")
            } else {
                ("200 OK", ok)
            };
            let answer = format!(
                "HTTP/1.1 {head}\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}",
                body.len()
            );
            socket.write_all(answer.as_bytes()).await.unwrap();
        }
    });
    (base, seen)
}

#[tokio::test]
async fn a_full_fast_queue_costs_a_moment_and_never_the_answer() {
    const SSE: &str =
        "data: {\"choices\":[{\"delta\":{\"content\":\"Hello\"}}]}\n\ndata: [DONE]\n\n";
    for status in ["429 Too Many Requests", "400 Bad Request", "403 Forbidden"] {
        let (base, seen) = refusing(status, SSE).await;
        let config = OpenAiCompatChatConfig::new(format!("{base}/has-fast-mode"), "", "m");
        let chat = OpenAiCompatChat::new(config);
        let answer = chat
            .complete_streaming(&asking(true), &|_| {})
            .await
            .unwrap();
        assert_eq!(answer.message.content.as_deref(), Some("Hello"));
        assert_eq!(*seen.lock().unwrap(), ["fast", "plain"], "{status}");
    }
}

#[test]
fn a_model_on_your_own_server_is_told_how_hard_to_think() {
    use crate::{Effort, ProviderKind, WithoutThinking};
    let sent = |own: Option<ProviderKind>, effort: Effort| {
        let mut config = OpenAiCompatChatConfig::new("http://localhost:11434", "", "qwen3");
        config.own = own;
        let mut request = asking(true);
        request.effort = effort;
        let body = payload_for(&config, &request);
        assert!(
            body.get("service_tier").is_none(),
            "no provider, no fast queue"
        );
        body.get("reasoning_effort").cloned()
    };
    let ollama = Some(ProviderKind::Ollama);
    assert_eq!(sent(ollama, Effort::Default), None);
    assert_eq!(sent(ollama, Effort::Off), Some(json!("none")));
    assert_eq!(sent(ollama, Effort::Low), Some(json!("low")));
    assert_eq!(sent(ollama, Effort::Ultra), Some(json!("max")));
    assert_eq!(
        sent(None, Effort::Low),
        None,
        "an unknown host is left alone"
    );
    let off = crate::own_server::without_thinking;
    assert_eq!(off(ProviderKind::LlamaCpp, "qwen3"), WithoutThinking::Stops);
    assert_eq!(
        off(ProviderKind::Ollama, "gpt-oss:20b"),
        WithoutThinking::Least
    );
    assert_eq!(
        off(ProviderKind::LmStudio, "qwen3"),
        WithoutThinking::Unknown
    );
}

#[tokio::test]
async fn a_model_that_cannot_think_still_answers() {
    const SSE: &str =
        "data: {\"choices\":[{\"delta\":{\"content\":\"Hello\"}}]}\n\ndata: [DONE]\n\n";
    let (base, seen) = refusing("400 Bad Request", SSE).await;
    let mut config = OpenAiCompatChatConfig::new(base, "", "smollm2");
    config.own = Some(crate::ProviderKind::Ollama);
    let mut request = asking(false);
    request.effort = crate::Effort::High;
    let answer = OpenAiCompatChat::new(config)
        .complete_streaming(&request, &|_| {})
        .await
        .unwrap();
    assert_eq!(answer.message.content.as_deref(), Some("Hello"));
    assert_eq!(*seen.lock().unwrap(), ["asked for more", "plain"]);
}
