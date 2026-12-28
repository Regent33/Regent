//! A5: keys appear under their own provider; no generic rows.

use super::{env_key_rows_with, is_removable, is_settable};
use crate::domain::config::{DeaconConfig, ProviderKind, ProviderSpec};
use serde_json::Value;

fn no_env(_: &str) -> Option<String> {
    None
}

fn rows(cfg: Option<&DeaconConfig>, env: impl Fn(&str) -> Option<String>) -> Vec<Value> {
    env_key_rows_with(cfg, env)
}

fn row<'a>(rows: &'a [Value], name: &str) -> Option<&'a Value> {
    rows.iter().find(|r| r["name"] == name)
}

fn bound(entries: &[(&str, &str)]) -> DeaconConfig {
    let mut cfg = DeaconConfig::default();
    for (name, var) in entries {
        cfg.providers.insert(
            (*name).to_owned(),
            ProviderSpec {
                kind: ProviderKind::Openai,
                api_key_env: (*var).to_owned(),
                ..ProviderSpec::default()
            },
        );
    }
    cfg
}

#[test]
fn a_default_config_lists_no_generic_row() {
    for cfg in [None, Some(&DeaconConfig::default())] {
        let rows = rows(cfg, no_env);
        for generic in ["REGENT_API_KEY", "REGENT_SEARCH_API_KEY"] {
            assert!(
                row(&rows, generic).is_none(),
                "{generic} must not be listed"
            );
        }
        assert!(
            rows.iter()
                .all(|r| r["label"] != "Default (generic fallback)")
        );
    }
}

#[test]
fn the_generic_key_shows_under_the_provider_bound_to_it() {
    let cfg = bound(&[("custom", "REGENT_API_KEY"), ("groq", "GROQ_API_KEY")]);
    let rows = rows(Some(&cfg), no_env);
    let generic: Vec<_> = rows
        .iter()
        .filter(|r| r["name"] == "REGENT_API_KEY")
        .collect();
    assert_eq!(generic.len(), 1, "one row, not one per provider");
    assert_eq!(generic[0]["label"], "Custom key");
    assert_eq!(generic[0]["group"], "llm");
    assert!(
        is_settable("REGENT_API_KEY"),
        "a bound generic key stays writable"
    );

    let shared = bound(&[("alpha", "REGENT_API_KEY"), ("beta", "REGENT_API_KEY")]);
    let rows = rows_for(&shared);
    assert_eq!(
        row(&rows, "REGENT_API_KEY").unwrap()["label"],
        "Alpha / Beta key"
    );
}

fn rows_for(cfg: &DeaconConfig) -> Vec<Value> {
    rows(Some(cfg), no_env)
}

#[test]
fn the_speech_key_belongs_to_the_custom_speech_endpoint() {
    let rows = rows(None, no_env);
    let speech = rows
        .iter()
        .find(|r| r["name"] == "REGENT_SPEECH_API_KEY" && r["group"] == "speech")
        .expect("the custom endpoint's key row");
    assert_eq!(speech["label"], "Custom speech endpoint key");
}

#[test]
fn routing_written_keys_are_internal_unless_the_endpoint_is_custom() {
    let rows_default = rows(None, no_env);
    assert!(row(&rows_default, "REGENT_VISION_API_KEY").is_none());
    assert!(row(&rows_default, "REGENT_IMAGE_API_KEY").is_none());

    let custom = |var: &str| {
        let var = var.to_owned();
        move |name: &str| (name == var).then(|| "https://vision.example/v1".to_owned())
    };
    let vision = rows(None, custom("REGENT_VISION_BASE_URL"));
    assert_eq!(
        row(&vision, "REGENT_VISION_API_KEY").unwrap()["label"],
        "Custom vision endpoint key"
    );
    let image = rows(None, custom("REGENT_IMAGE_BASE_URL"));
    assert_eq!(
        row(&image, "REGENT_IMAGE_API_KEY").unwrap()["label"],
        "Custom image endpoint key"
    );

    let mut saved = DeaconConfig::default();
    saved.generation.image.base_url = "http://127.0.0.1:7860/v1".to_owned();
    assert!(row(&rows_for(&saved), "REGENT_IMAGE_API_KEY").is_some());
    // A server on their own computer takes no key.
    saved.generation =
        serde_json::from_str(r#"{"image": {"provider": "comfyui", "base_url": "http://pc:8188"}}"#)
            .unwrap();
    assert!(row(&rows_for(&saved), "REGENT_IMAGE_API_KEY").is_none());

    // A base URL routing wrote itself (the marker lists it) is not custom.
    let routed = rows(None, |name| match name {
        "REGENT_VISION_BASE_URL" => Some("https://openrouter.ai/api/v1".to_owned()),
        "REGENT_VISION_AUTO" => Some("REGENT_VISION_BASE_URL,REGENT_VISION_API_KEY".to_owned()),
        _ => None,
    });
    assert!(row(&routed, "REGENT_VISION_API_KEY").is_none());
}

#[test]
fn a_leftover_vision_key_is_listed_so_it_can_be_removed() {
    let owners = rows(None, |name| {
        (name == "REGENT_VISION_API_KEY").then(|| "owners-key".to_owned())
    });
    assert!(row(&owners, "REGENT_VISION_API_KEY").is_some());

    // A key routing wrote itself (the marker lists it) stays internal.
    let routed = rows(None, |name| match name {
        "REGENT_VISION_API_KEY" => Some("main-key".to_owned()),
        "REGENT_VISION_AUTO" => Some("REGENT_VISION_BASE_URL,REGENT_VISION_API_KEY".to_owned()),
        _ => None,
    });
    assert!(row(&routed, "REGENT_VISION_API_KEY").is_none());
}

/// An image key left set after its base was removed is still sent (to
/// OpenAI, the default base), so it must stay visible and removable.
#[test]
fn a_leftover_image_key_is_listed_so_it_can_be_removed() {
    let leftover = rows(None, |name| {
        (name == "REGENT_IMAGE_API_KEY").then(|| "leftover-key".to_owned())
    });
    let image = row(&leftover, "REGENT_IMAGE_API_KEY").expect("listed while set");
    assert_eq!(image["group"], "image");
}

#[test]
fn the_generic_search_key_is_gone() {
    assert!(row(&rows(None, no_env), "REGENT_SEARCH_API_KEY").is_none());
    assert!(!is_settable("REGENT_SEARCH_API_KEY"));
}

#[test]
fn a_leftover_generic_search_key_can_still_be_deleted_but_nothing_else_unmanaged_can() {
    // Retired, so not settable or listed; without this the leftover value
    // could only be removed by hand-editing the env file.
    assert!(is_removable("REGENT_SEARCH_API_KEY"));
    assert!(
        is_removable("OPENROUTER_API_KEY"),
        "managed names keep working"
    );
    assert!(!is_removable("PATH") && !is_removable("DATABASE_URL"));
}
