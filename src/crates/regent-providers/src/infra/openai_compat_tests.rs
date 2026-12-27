//! Unit tests for `openai_compat` (extracted for the file-size rule; same
//! module tree via #[path] — `use super::*` still sees the parent).

use super::*;

/// OpenRouter's default host for GLM 5.3 Flash answered a real voice turn in
/// 16-20 s, the fastest in 1.3-2.2 s (2026-10-20): ask for the fastest. Only
/// there: other endpoints may refuse an unknown field.
#[test]
fn openrouter_asks_for_its_fastest_host_and_nothing_else_changes() {
    let request = ChatRequest::new("system", vec![regent_kernel::ChatMessage::user("hi")]);
    let routed = payload_for(&OpenAiCompatChatConfig::openrouter("k", "m"), &request);
    assert_eq!(routed["provider"], serde_json::json!({"sort": "latency"}));
    for other in [
        OpenAiCompatChatConfig::openai("k", "m"),
        OpenAiCompatChatConfig::groq("k", "m"),
    ] {
        assert_eq!(payload_for(&other, &request), build_payload("m", &request));
    }
}

#[test]
fn presets_target_the_expected_base_urls() {
    assert_eq!(
        OpenAiCompatChatConfig::openai("k", "m").base_url,
        "https://api.openai.com"
    );
    assert_eq!(
        OpenAiCompatChatConfig::openrouter("k", "m").base_url,
        "https://openrouter.ai/api"
    );
    assert_eq!(
        OpenAiCompatChatConfig::groq("k", "m").base_url,
        "https://api.groq.com/openai"
    );
    assert_eq!(
        OpenAiCompatChatConfig::deepseek("k", "m").base_url,
        "https://api.deepseek.com"
    );
    assert_eq!(
        OpenAiCompatChatConfig::together("k", "m").base_url,
        "https://api.together.xyz"
    );
}

#[test]
fn ollama_is_local_and_keyless() {
    let cfg = OpenAiCompatChatConfig::ollama("llama3");
    assert_eq!(cfg.base_url, "http://localhost:11434");
    assert_eq!(cfg.api_key, "");
    assert_eq!(cfg.api_path, "/v1/chat/completions");
}
