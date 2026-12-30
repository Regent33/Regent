//! Where a lone vision key goes (#[path] unit tests for `vision_route`).

use super::vision_endpoint;
use std::collections::HashMap;

fn env(pairs: &[(&str, &str)]) -> impl Fn(&str) -> Option<String> {
    let map: HashMap<String, String> = pairs
        .iter()
        .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
        .collect();
    move |var: &str| map.get(var).cloned()
}

/// Critic K5: a separate OpenRouter account's key set alone, with no base, was
/// a documented setup. Its `sk-or-` prefix says whose it is, so it still goes
/// to OpenRouter; any other lone key stays refused (critic N1).
#[test]
fn a_lone_openrouter_vision_key_is_used_on_the_default_base() {
    let lone = [
        ("REGENT_VISION_API_KEY", "sk-or-v1-vision-sentinel"),
        ("OPENROUTER_API_KEY", "sk-or-v1-main-sentinel"),
    ];
    let (base, key) = vision_endpoint("vision_analyze", env(&lone)).expect("not refused");
    assert_eq!(base, "https://openrouter.ai/api/v1");
    assert!(
        key == "sk-or-v1-vision-sentinel",
        "the vision key, not the main one"
    );

    for other in [
        "gw-endpoint-sentinel",
        "sk-ant-sentinel",
        "x-sk-or-sentinel",
    ] {
        let error = vision_endpoint("vision_analyze", env(&[("REGENT_VISION_API_KEY", other)]))
            .expect_err("a lone key of unknown host is refused");
        assert!(error.contains("REGENT_VISION_BASE_URL"), "{error}");
        assert!(!error.contains(other), "never echo a key");
    }
}

/// Settings offers a server you run (Ollama, LM Studio) for images, and it has
/// no key: every screen read then failed with "needs an API key" (2026-12-22).
#[test]
fn a_server_you_run_reads_images_without_a_key() {
    for base in [
        "http://127.0.0.1:11434/v1",
        "http://localhost:1234/v1",
        "http://[::1]:8080/v1",
        "http://192.168.1.20:11434/v1",
    ] {
        let vars = [
            ("REGENT_VISION_BASE_URL", base),
            ("OPENROUTER_API_KEY", "or-key"),
        ];
        let (url, key) = vision_endpoint("vision_analyze", env(&vars)).expect(base);
        assert_eq!((url.as_str(), key.as_str()), (base, ""), "no key is lent");
    }
    // One with a key set still uses it, and a public host still asks for one.
    let own = [
        ("REGENT_VISION_BASE_URL", "http://127.0.0.1:4000/v1"),
        ("REGENT_VISION_API_KEY", "own"),
    ];
    assert_eq!(
        vision_endpoint("vision_analyze", env(&own)).unwrap().1,
        "own"
    );
    for public in ["https://127.0.0.1.evil.example/v1", "https://8.8.8.8/v1"] {
        let vars = [("REGENT_VISION_BASE_URL", public)];
        vision_endpoint("vision_analyze", env(&vars)).expect_err(public);
    }
}

/// The other tools send a file to an address; a plan has none.
#[test]
fn a_chatgpt_plan_takes_pictures_without_a_key_and_nothing_else() {
    let plan = [("REGENT_VISION_BASE_URL", "chatgpt-plan")];
    let taken = vision_endpoint("vision_analyze", env(&plan)).unwrap();
    assert_eq!(taken, ("chatgpt-plan".into(), String::new()));
    let refused = vision_endpoint("video_analyze", env(&plan)).unwrap_err();
    assert!(refused.contains("an API key"), "{refused}");
}
