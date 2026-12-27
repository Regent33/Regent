//! Unit tests for `vision_analyze`.
use super::*;
use crate::domain::contracts::DenyAll;
use crate::infra::vision_call::vision_body;
use crate::infra::vision_route::{other_key, refused, tail, vision_endpoint};
use std::sync::Arc;

const PNG_SIG: &[u8] = b"\x89PNG\r\n\x1a\n\x00\x00";

#[test]
fn sniffs_known_image_magic_bytes() {
    assert_eq!(sniff_mime(PNG_SIG).as_deref(), Some("image/png"));
    assert_eq!(
        sniff_mime(&[0xff, 0xd8, 0xff, 0x00]).as_deref(),
        Some("image/jpeg")
    );
    assert_eq!(sniff_mime(b"GIF89a...").as_deref(), Some("image/gif"));
    assert_eq!(
        sniff_mime(b"RIFF1234WEBPxxxx").as_deref(),
        Some("image/webp")
    );
    assert_eq!(sniff_mime(b"not an image"), None);
}

#[tokio::test]
async fn resolves_a_data_url() {
    let ctx = ToolContext::new(std::env::temp_dir(), Arc::new(DenyAll));
    let data_url = format!("data:image/png;base64,{}", B64.encode(PNG_SIG));
    let (mime, bytes) = resolve_image(&data_url, &ctx).await.unwrap();
    assert_eq!(mime, "image/png");
    assert_eq!(bytes, PNG_SIG);
}

#[tokio::test]
async fn resolves_a_local_image_file() {
    let dir = tempfile::tempdir().unwrap();
    tokio::fs::write(dir.path().join("a.png"), PNG_SIG)
        .await
        .unwrap();
    let ctx = ToolContext::new(dir.path().to_path_buf(), Arc::new(DenyAll));
    let (mime, _bytes) = resolve_image("a.png", &ctx).await.unwrap();
    assert_eq!(mime, "image/png");
}

#[tokio::test]
async fn non_image_file_is_rejected_before_any_network_call() {
    let dir = tempfile::tempdir().unwrap();
    tokio::fs::write(dir.path().join("a.txt"), "hello")
        .await
        .unwrap();
    let ctx = ToolContext::new(dir.path().to_path_buf(), Arc::new(DenyAll));
    let out = VisionAnalyzeTool
        .execute(json!({"image_url": "a.txt", "question": "?"}), &ctx)
        .await
        .unwrap();
    assert!(out.contains("not a recognized image"), "got: {out}");
}

fn env(pairs: &[(&str, &str)]) -> impl Fn(&str) -> Option<String> {
    let map: std::collections::HashMap<String, String> = pairs
        .iter()
        .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
        .collect();
    move |var: &str| map.get(var).cloned()
}

#[test]
fn pointing_borrows_the_vision_route_unless_it_has_its_own() {
    let vision = [
        ("REGENT_VISION_BASE_URL", "https://vision.example/v1"),
        ("REGENT_VISION_MODEL", "glm"),
        ("REGENT_VISION_API_KEY", "vision-key"),
    ];
    let (base, model, key) = route_settings(POINTING, env(&vision)).unwrap();
    assert_eq!(
        (base.as_str(), model.as_str(), key.as_str()),
        ("https://vision.example/v1", "glm", "vision-key")
    );

    let mut own = vision.to_vec();
    own.push(("REGENT_VISION_POINT_MODEL", "grounder"));
    let (_, model, _) = route_settings(POINTING, env(&own)).unwrap();
    assert_eq!(model, "grounder", "a model alone rides the vision route");

    own.push(("REGENT_VISION_POINT_BASE_URL", "http://localhost:11434/v1"));
    let (base, model, key) = route_settings(POINTING, env(&own)).unwrap();
    assert_eq!(base, "http://localhost:11434/v1");
    assert_eq!(model, "grounder");
    assert_eq!(key, "", "the vision key never goes to another host");
}

/// Owner, 2026-10-20: a separate vision key on another OpenRouter account ran
/// dry ("HTTP 402: … can only afford 1271") while the chat key had $4.58.
/// A refused vision key gets one retry on the provider's own key.
#[test]
fn a_refused_vision_key_falls_back_to_the_providers_own_key() {
    assert!(refused("HTTP 402: This request requires more credits"));
    assert!(refused("HTTP 401: bad key") && refused("HTTP 429: slow down"));
    assert!(!refused("HTTP 500: upstream") && !refused("request failed: timeout"));
    let router = "https://openrouter.ai/api/v1";
    let keys = env(&[("OPENROUTER_API_KEY", "sk-or-main-0e86")]);
    assert_eq!(
        other_key(router, "sk-or-old-6b71", &keys).as_deref(),
        Some("sk-or-main-0e86")
    );
    assert_eq!(
        other_key(router, "sk-or-main-0e86", &keys),
        None,
        "the same key: nothing to retry"
    );
    assert_eq!(
        other_key("https://integrate.api.nvidia.com/v1", "k", &keys),
        None
    );
    // Only the real host: a lookalike or a backslash-disguised one gets no key.
    for evil in [
        "https://openrouter.ai.evil.example/api/v1",
        r"https://evil.example\@openrouter.ai/api/v1",
    ] {
        assert_eq!(other_key(evil, "sk-or-old-6b71", &keys), None, "{evil}");
    }
    assert_eq!(tail("sk-or-old-6b71"), "6b71");
    assert_eq!(tail("ab"), "ab");
}

#[test]
fn the_vision_route_still_needs_a_key() {
    let none = route_settings(VISION, env(&[("REGENT_VISION_MODEL", "glm")]));
    assert!(none.unwrap_err().contains("needs an API key"));
    // The vision key rides with the base it was set for (critic N1).
    let custom = [
        ("REGENT_VISION_BASE_URL", "https://gw.example/v1"),
        ("REGENT_VISION_API_KEY", "own"),
    ];
    let own = route_settings(VISION, env(&custom)).unwrap();
    assert_eq!(
        (own.0.as_str(), own.2.as_str()),
        ("https://gw.example/v1", "own")
    );
}

/// Critic N1, round 2: the owner removed their custom base and left its key.
/// The default base is OpenRouter, so sending that key there would hand a
/// custom endpoint's key to a host it was not issued for. All three vision
/// callers (vision_analyze, video_analyze, the direct PDF read) resolve here.
#[test]
fn a_vision_key_without_its_base_is_refused_not_sent_to_openrouter() {
    let orphan = [
        ("REGENT_VISION_API_KEY", "custom-endpoint-key"),
        ("OPENROUTER_API_KEY", "or-key"),
    ];
    let error = vision_endpoint("vision_analyze", env(&orphan)).unwrap_err();
    assert!(error.contains("REGENT_VISION_BASE_URL"), "{error}");
    assert!(
        !error.contains("custom-endpoint-key"),
        "never echo a key: {error}"
    );
    assert!(route_settings(VISION, env(&orphan)).is_err());
    // Neither set: OpenRouter on OpenRouter's own key, as before.
    let (base, key) =
        vision_endpoint("vision_analyze", env(&[("OPENROUTER_API_KEY", "or-key")])).unwrap();
    assert_eq!(
        (base.as_str(), key.as_str()),
        ("https://openrouter.ai/api/v1", "or-key")
    );
}

/// A5: the key goes only to the host it was issued for. A generic
/// `REGENT_API_KEY` is never borrowed, and another host's key is not either.
#[test]
fn the_vision_route_reads_only_its_hosts_own_key() {
    let generic = route_settings(VISION, env(&[("REGENT_API_KEY", "generic-sentinel")]));
    let error = generic.unwrap_err();
    assert!(error.contains("OPENROUTER_API_KEY"), "got: {error}");
    assert!(!error.contains("generic-sentinel"));

    let router = env(&[("OPENROUTER_API_KEY", "or-key")]);
    let (base, _, key) = route_settings(VISION, router).unwrap();
    assert_eq!(
        (base.as_str(), key.as_str()),
        ("https://openrouter.ai/api/v1", "or-key")
    );

    let nvidia = [
        (
            "REGENT_VISION_BASE_URL",
            "https://integrate.api.nvidia.com/v1",
        ),
        ("OPENROUTER_API_KEY", "or-key"),
    ];
    let error = route_settings(VISION, env(&nvidia)).unwrap_err();
    assert!(error.contains("NVIDIA_API_KEY"), "got: {error}");

    let mut hosted = nvidia.to_vec();
    hosted.push(("NVIDIA_API_KEY", "nv-key"));
    assert_eq!(route_settings(VISION, env(&hosted)).unwrap().2, "nv-key");
}

#[test]
fn a_custom_vision_endpoint_names_its_own_key() {
    let custom = [("REGENT_VISION_BASE_URL", "https://vision.example/v1")];
    let error = route_settings(VISION, env(&custom)).unwrap_err();
    assert!(error.contains("REGENT_VISION_API_KEY"), "got: {error}");
}

#[test]
fn a_pointing_route_on_a_hosted_endpoint_reads_that_hosts_key() {
    let vars = [
        (
            "REGENT_VISION_POINT_BASE_URL",
            "https://api.groq.com/openai/v1",
        ),
        ("GROQ_API_KEY", "groq-key"),
        ("OPENROUTER_API_KEY", "or-key"),
        ("REGENT_API_KEY", "generic"),
    ];
    assert_eq!(route_settings(POINTING, env(&vars)).unwrap().2, "groq-key");
}

#[test]
fn a_screen_read_never_spends_its_answer_on_thinking() {
    let body = vision_body(
        "https://openrouter.ai/api/v1",
        "z-ai/glm-5.3-flash",
        "q",
        "data:x",
        true,
    );
    assert_eq!(body["reasoning"], json!({"effort": "low"}));
    let at_once = vision_body("https://openrouter.ai/api/v1", "m", "q", "data:x", false);
    assert_eq!(at_once["reasoning"], json!({"effort": "none"}));
    assert_eq!(body["max_tokens"], 4000, "room left for the answer");
    assert_eq!(body["provider"], json!({"sort": "latency"}));
    let base = "https://integrate.api.nvidia.com/v1";
    let model = "z-ai/glm-5.3-flash";
    let nv = vision_body(base, model, "q", "data:x", true);
    assert_eq!(nv["reasoning_effort"], "low");
    assert!(nv.get("reasoning").is_none() && nv.get("provider").is_none());
    for (url, id) in [(base, "m"), ("https://other.example", model)] {
        let other = vision_body(url, id, "q", "data:x", true);
        assert!(other.get("reasoning_effort").is_none());
    }
}

#[test]
fn the_tool_text_does_not_promise_a_generic_key_fallback() {
    let text = definition().description;
    assert!(!text.contains("REGENT_API_KEY"), "{text}");
    assert!(text.contains("REGENT_VISION_API_KEY"), "{text}");
}
