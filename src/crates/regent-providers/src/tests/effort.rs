//! What each level is on the wire, and what turning thinking off sends.

use super::*;
use crate::{
    ChatRequest,
    WithoutThinking::{Least, Stops, Unknown},
    infra::openai_compat::{OpenAiCompatChatConfig, payload_for},
};

#[test]
fn effort_is_opt_in_and_matches_the_wire_protocol() {
    let mut request = ChatRequest::new("", vec![]);
    let body = |base: &str, name: &str, r: &ChatRequest| {
        payload_for(&OpenAiCompatChatConfig::new(base, "", name), r)
    };
    let router = "https://openrouter.ai/api";
    let nv = "https://integrate.api.nvidia.com";
    assert!(
        body(router, "openai/gpt-5", &request)
            .get("reasoning")
            .is_none()
    );
    request.effort = Effort::Medium;
    let sent = body(router, "openai/gpt-5", &request);
    assert_eq!(sent["reasoning"]["effort"], "medium");
    assert_eq!(sent["provider"]["sort"], "latency");
    assert_eq!(
        body("https://api.openai.com", "gpt-5", &request)["reasoning_effort"],
        "medium"
    );
    assert_eq!(
        body(nv, "z-ai/glm-5.3-flash", &request)["reasoning_effort"],
        "low"
    );
    request.effort = Effort::High;
    assert_eq!(
        body(nv, "z-ai/glm-5.3-flash", &request)["reasoning_effort"],
        "high"
    );
    for (base, name) in [
        ("https://api.openai.com", "gpt-4o"),
        (nv, "other"),
        ("https://custom.example", "gpt-5"),
    ] {
        assert!(body(base, name, &request).get("reasoning_effort").is_none());
    }
    assert!(serde_json::from_str::<Effort>("\"turbo\"").is_err());
}

#[test]
fn xhigh_reaches_the_models_that_have_it_and_is_high_on_the_rest() {
    let xhigh: Effort = serde_json::from_str("\"xhigh\"").unwrap();
    let openai = |model: &str| {
        let mut body = json!({});
        xhigh.apply("https://api.openai.com/v1", model, &mut body);
        body["reasoning_effort"].clone()
    };
    for model in ["gpt-6-luna", "gpt-5.2", "gpt-5.6-sol", "gpt-5.1-codex-max"] {
        assert_eq!(openai(model), "xhigh", "{model}");
    }
    for model in ["gpt-5", "gpt-5-mini", "gpt-5.1", "o3"] {
        assert_eq!(openai(model), "high", "{model}");
    }
    let claude = |model: &str| {
        let mut body = json!({});
        xhigh.anthropic(model, &mut body);
        body["output_config"]["effort"].clone()
    };
    for model in ["claude-opus-5-6", "claude-haiku-5-5", "claude-opus-4-7"] {
        assert_eq!(claude(model), "xhigh", "{model}");
    }
    for model in ["claude-opus-4-6", "claude-sonnet-4-6"] {
        assert_eq!(claude(model), "high", "{model}");
    }
    assert!(claude("claude-haiku-4-5").is_null());
    let mut nvidia = json!({});
    xhigh.apply(
        "https://integrate.api.nvidia.com",
        "z-ai/glm-5.3-flash",
        &mut nvidia,
    );
    assert_eq!(nvidia["reasoning_effort"], "high");
}

#[test]
fn max_reaches_the_models_that_have_it_and_is_the_highest_level_on_the_rest() {
    let max: Effort = serde_json::from_str("\"max\"").unwrap();
    let sent = |base: &str, model: &str| {
        let mut body = json!({});
        max.apply(base, model, &mut body);
        body
    };
    for (model, level) in [
        ("gpt-6-luna", "max"),
        ("gpt-6.1-terra", "max"),
        ("gpt-5.6-sol", "max"),
        ("gpt-5.5", "xhigh"),
        ("gpt-5.1-codex-max", "xhigh"),
        ("gpt-5.1", "high"),
        ("o3", "high"),
    ] {
        let body = sent("https://api.openai.com/v1", model);
        assert_eq!(body["reasoning_effort"], level, "{model}");
    }
    for (model, level) in [
        ("claude-opus-5-6", "max"),
        ("claude-opus-4-7", "max"),
        ("claude-sonnet-4-6", "max"),
        ("claude-opus-4-5", "high"),
    ] {
        let mut body = json!({});
        max.anthropic(model, &mut body);
        assert_eq!(body["output_config"]["effort"], level, "{model}");
    }
    // OpenRouter picks the nearest level a model has by itself.
    let router = sent("https://openrouter.ai/api", "google/gemini-3.8-flash");
    assert_eq!(router["reasoning"]["effort"], "max");
    let nvidia = sent("https://integrate.api.nvidia.com", "z-ai/glm-5.3-flash");
    assert_eq!(nvidia["reasoning_effort"], "max");
}

#[test]
fn ultra_is_the_models_own_highest_level_on_the_wire() {
    let ultra: Effort = serde_json::from_str("\"ultra\"").unwrap();
    for (base, model) in [
        ("https://openrouter.ai/api", "z-ai/glm-5.3-flash"),
        ("https://api.openai.com/v1", "gpt-6-luna"),
        ("https://api.openai.com/v1", "gpt-5.1"),
        ("https://integrate.api.nvidia.com", "z-ai/glm-5.3-flash"),
        ("https://custom.example", "gpt-6-luna"),
    ] {
        let (mut top, mut sent) = (json!({}), json!({}));
        Effort::Max.apply(base, model, &mut top);
        ultra.apply(base, model, &mut sent);
        assert_eq!(sent, top, "{model} at {base}");
        assert!(!sent.to_string().contains("ultra"), "{sent}");
    }
    for model in ["claude-opus-5-6", "claude-sonnet-4-6", "claude-opus-4-5"] {
        let (mut top, mut sent) = (json!({}), json!({}));
        Effort::Max.anthropic(model, &mut top);
        ultra.anthropic(model, &mut sent);
        assert_eq!(sent, top, "{model}");
    }
}

#[test]
fn thinking_off_keeps_the_saved_level_and_is_not_one_to_pick() {
    assert_eq!(Effort::High.when(true), Effort::High);
    assert_eq!(Effort::Ultra.when(false), Effort::Off);
    assert!(serde_json::from_str::<Effort>("\"off\"").is_err());
}

#[test]
fn thinking_off_sends_only_what_the_model_takes() {
    let openai = "https://api.openai.com/v1";
    for (model, level, does) in [
        ("gpt-6-luna", "none", Stops),
        ("gpt-6.1-terra", "none", Stops),
        ("gpt-5.4-mini", "none", Stops),
        ("gpt-5.1", "none", Stops),
        ("gpt-5.3-codex", "none", Stops),
        ("gpt-5.2-codex", "low", Least),
        ("gpt-5.1-codex-max", "low", Least),
        ("gpt-5", "minimal", Least),
        ("gpt-5-mini", "minimal", Least),
        ("gpt-5-codex", "low", Least),
        ("gpt-6.1-sol", "low", Least),
        ("gpt-6.3-astra", "low", Least),
        ("o3", "low", Least),
    ] {
        let mut body = json!({});
        Effort::Off.apply(openai, model, &mut body);
        assert_eq!(body, json!({"reasoning_effort": level}), "{model}");
        assert_eq!(without_thinking(openai, model).0, does, "{model}");
    }
    let nvidia = "https://integrate.api.nvidia.com";
    let mut body = json!({});
    Effort::Off.apply(nvidia, NVIDIA_GLM, &mut body);
    assert_eq!(body, json!({"reasoning_effort": "low"}));
    for (base, model) in [
        (openai, "gpt-4o"),
        (nvidia, "other"),
        ("https://custom.example", "gpt-5"),
    ] {
        let mut body = json!({});
        Effort::Off.apply(base, model, &mut body);
        assert_eq!(body, json!({}), "{model}");
        let does = without_thinking(base, model).0;
        assert_eq!(does, Unknown, "{model}");
    }
}

#[test]
fn thinking_off_on_openrouter_follows_its_catalogue() {
    let base = "https://openrouter.ai/api";
    let catalog = r#"{"data": [
        {"id": "off/stops", "reasoning": {"mandatory": false, "supported_efforts": ["low", "none"]}},
        {"id": "off/always", "reasoning": {"mandatory": true, "supported_efforts": ["max", "high", "low"]}},
        {"id": "off/plain"}
    ]}"#;
    unthinking::note_catalog(&openrouter_discovery_base(base), catalog);
    for (model, sent, does) in [
        ("off/stops", json!({"reasoning": {"effort": "none"}}), Stops),
        ("off/always", json!({"reasoning": {"effort": "low"}}), Least),
        ("off/plain", json!({}), Stops),
        // Not in the catalogue, or not yet: `none` could be turned down.
        (
            "off/unheard-of",
            json!({"reasoning": {"effort": "low"}}),
            Unknown,
        ),
    ] {
        let mut body = json!({});
        Effort::Off.apply(base, model, &mut body);
        assert_eq!(body, sent, "{model}");
        assert_eq!(without_thinking(base, model).0, does, "{model}");
    }
}

#[test]
fn thinking_off_on_anthropic_never_sends_a_form_the_model_refuses() {
    let disabled = json!({"thinking": {"type": "disabled"}});
    let low = json!({"output_config": {"effort": "low"}});
    for (model, sent, does) in [
        ("claude-opus-5", &disabled, Stops),
        ("claude-opus-5-20261101", &disabled, Stops),
        ("claude-sonnet-5", &disabled, Stops),
        ("claude-haiku-5-5", &disabled, Stops),
        (
            "claude-sonnet-5-5",
            &json!({"thinking": {"type": "between_tools"}}),
            Stops,
        ),
        ("claude-opus-5-5", &low, Least),
        ("claude-opus-5-6", &low, Least),
        ("claude-sonnet-5-6", &low, Least),
        ("claude-fable-5-2", &low, Least),
        // These don't think unless asked, and Regent doesn't ask.
        ("claude-opus-4-8", &json!({}), Stops),
        ("claude-sonnet-4-6", &json!({}), Stops),
        ("some-other-model", &json!({}), Unknown),
    ] {
        let mut body = json!({});
        Effort::Off.anthropic(model, &mut body);
        assert_eq!(&body, sent, "{model}");
        assert_eq!(anthropic_without_thinking(model).0, does, "{model}");
    }
}
