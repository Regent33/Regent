use super::{introduction, key_var_for_host};

#[test]
fn hosted_providers_map_to_their_own_var() {
    for (url, var) in [
        ("https://openrouter.ai/api/v1", "OPENROUTER_API_KEY"),
        ("https://api.groq.com/openai", "GROQ_API_KEY"),
        ("https://integrate.api.nvidia.com/v1", "NVIDIA_API_KEY"),
        ("https://api.openai.com/v1", "OPENAI_API_KEY"),
        ("https://api.higgsfield.ai", "HIGGSFIELD_API_KEY"),
        ("HTTPS://OpenRouter.AI:443/api", "OPENROUTER_API_KEY"),
        ("https://openrouter.ai./api", "OPENROUTER_API_KEY"),
    ] {
        assert_eq!(key_var_for_host(url), Some(var), "{url}");
    }
}

#[test]
fn local_unknown_and_lookalike_hosts_have_no_key() {
    for url in [
        "http://localhost:11434",
        "http://127.0.0.1:8000/v1",
        "http://192.168.1.5:1234",
        "https://my-proxy.example.com/v1",
        "https://openrouter.ai.evil.example/api",
        "https://evil.example/openrouter.ai",
        "https://openrouter.ai@evil.example/api",
        // A backslash ends the host for special schemes (WHATWG), so the HTTP
        // client connects to evil.example, not openrouter.ai.
        r"https://evil.example\@openrouter.ai/api/v1",
        r"https://evil.example\openrouter.ai/api",
        "",
    ] {
        assert_eq!(key_var_for_host(url), None, "{url}");
    }
}

/// Without them OpenCode's plan answers 400: "Request is missing
/// x-opencode-session" (asked with a made-up key, 2026-12-30).
#[test]
fn opencode_hears_who_asks_and_for_which_chat_and_nobody_else_does() {
    let go = "https://opencode.ai/inference/go/openai";
    let [(agent, name), (session, id)] = &introduction(go, "tg:+63 917")[..] else {
        panic!("two headers");
    };
    assert_eq!((*agent, *session), ("user-agent", "x-opencode-session"));
    assert!(name.starts_with("regent/"));
    assert!(!id.contains("917"), "a chat's name may hold a phone number");
    let again = introduction(go, "tg:+63 917");
    assert_eq!(&again[1].1, id, "the same for each step of a chat");
    assert_ne!(&introduction(go, "another")[1].1, id);
    assert!(introduction("https://openrouter.ai/api", "a").is_empty());
    assert!(introduction("https://opencode.ai.evil.example", "a").is_empty());
}
