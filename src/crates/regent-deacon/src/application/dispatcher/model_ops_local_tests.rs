//! `model.list` (the terminal's `/model` and `regent model list`) offers what a
//! server you run reports, as `<provider>/<model>` ids that `model.set` takes.

use super::{model_items, model_report, picked_model, primary_for_pick, saved_pick};
use crate::domain::config::DeaconConfig;
use std::collections::HashMap;

#[test]
fn a_server_you_run_lists_its_live_models_for_model_set() {
    let yaml = "_config_version: 1\nproviders:\n  llamacpp: { kind: llamacpp }\n";
    let cfg: DeaconConfig = serde_yaml::from_str(yaml).unwrap();
    let live = HashMap::from([("llamacpp".to_owned(), vec!["qwen2.5-7b.gguf".to_owned()])]);
    let items = model_items(Some(&cfg), "llamacpp/qwen2.5-7b.gguf", &live);
    let ids: Vec<_> = items.iter().map(|i| i["id"].as_str().unwrap()).collect();
    assert_eq!(ids, ["llamacpp/qwen2.5-7b.gguf"]);
    assert_eq!(items[0]["current"], true);
    // Not running: nothing live, nothing invented.
    assert!(model_items(Some(&cfg), "x", &HashMap::new()).is_empty());
}

/// Live, 2026-12-17: picking a model in the composer saved the main model as
/// `{provider, model}` and dropped the key the owner had chosen (key 2), so
/// every pick, and the next start, went back to key 1 (an empty balance). A
/// pick names a model, not a key: on the same provider the chosen key stays.
#[test]
fn a_pick_keeps_the_key_chosen_for_its_provider() {
    let yaml = "_config_version: 1\nproviders:\n  openrouter: { kind: openrouter, api_key_env: OPENROUTER_API_KEY }\n  nvidia: { kind: nvidia, api_key_env: NVIDIA_API_KEY }\nagents_defaults:\n  primary: { provider: openrouter, model: openai/gpt-6.1-terra, key_slot: 2 }\n";
    let cfg: DeaconConfig = serde_yaml::from_str(yaml).unwrap();
    let same = primary_for_pick(&cfg, "openrouter", "z-ai/glm-5.3-flash");
    assert_eq!(
        same,
        serde_json::json!({"provider": "openrouter", "model": "z-ai/glm-5.3-flash", "key_slot": 2})
    );
    let other = primary_for_pick(&cfg, "nvidia", "z-ai/glm-5.3-flash");
    assert_eq!(
        other,
        serde_json::json!({"provider": "nvidia", "model": "z-ai/glm-5.3-flash"})
    );
}

/// Live, 2026-12-23: `regent model set <name>` said "applied" and the next
/// command still ran the old model, because a name without its provider was
/// never saved.
#[test]
fn a_pick_without_its_provider_is_saved_too() {
    let one = "_config_version: 3\nmodel: { provider: openai, default: old }\n";
    let cfg: DeaconConfig = serde_yaml::from_str(one).unwrap();
    assert_eq!(
        saved_pick(&cfg, "new"),
        ("model.default", serde_json::json!("new"))
    );
    // With a main model, it is saved on the provider that will answer it.
    let main = "_config_version: 3\nproviders:\n  a: { kind: openai, api_key_env: A, models: [m] }\n  b: { kind: groq, api_key_env: B, models: [listed] }\nagents_defaults:\n  primary: { provider: a, model: m, key_slot: 2 }\n";
    let cfg: DeaconConfig = serde_yaml::from_str(main).unwrap();
    let to =
        |provider: &str, model: &str| serde_json::json!({"provider": provider, "model": model});
    assert_eq!(saved_pick(&cfg, "listed").1, to("b", "listed"));
    assert_eq!(saved_pick(&cfg, "b/listed").1, to("b", "listed"));
    let (path, value) = saved_pick(&cfg, "other");
    assert_eq!(path, "agents_defaults.primary");
    assert_eq!(value["provider"], "a");
    assert_eq!(value["key_slot"], 2);
}

/// Regent's own instructions say `model.set {"id": …}`, the apps send `model`.
#[test]
fn a_pick_may_be_called_model_or_id() {
    assert_eq!(picked_model(&serde_json::json!({"id": "x"})), Some("x"));
    assert_eq!(picked_model(&serde_json::json!({"model": "y"})), Some("y"));
    assert_eq!(picked_model(&serde_json::json!({"model": " "})), None);
    assert_eq!(picked_model(&serde_json::json!({})), None);
}

/// `regent model fallback off`, then `regent model fallback`, said "on".
#[test]
fn the_fallback_switch_is_reported_without_a_main_model() {
    let yaml = "_config_version: 3\nagents_defaults: { auto_fallback: false }\n";
    let cfg: DeaconConfig = serde_yaml::from_str(yaml).unwrap();
    assert_eq!(model_report(Some(&cfg), "m")["auto_fallback"], false);
    assert_eq!(model_report(None, "m"), serde_json::json!({"model": "m"}));
}
