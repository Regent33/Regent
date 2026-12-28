//! Unit tests for `model_ops` (extracted for the file-size rule; same
//! module tree via #[path] — `use super::*` still sees the parent).

use super::{explicit_provider, first_configured_model, split_provider_model};
use crate::domain::config::{DeaconConfig, ProviderSpec};

#[test]
fn splits_on_configured_provider_names_only() {
    let cfg: DeaconConfig = serde_yaml::from_str(
        "_config_version: 1\nproviders:\n  nvidia:\n    kind: nvidia\n    api_key_env: K\n",
    )
    .unwrap();
    // A model id with its own slashes splits at the PROVIDER boundary.
    assert_eq!(
        split_provider_model(&cfg, "nvidia/z-ai/glm-5.2"),
        Some(("nvidia".into(), "z-ai/glm-5.2".into()))
    );
    // Bare catalog ids and unknown prefixes don't persist.
    assert_eq!(split_provider_model(&cfg, "claude-sonnet-4-6"), None);
    assert_eq!(
        split_provider_model(&cfg, "openrouter/minimax/minimax-m3"),
        None
    );
    assert_eq!(split_provider_model(&cfg, "nvidia/"), None);
}

/// The App and the terminal show `nvidia/nemotron-x` for NVIDIA's own model
/// `nvidia/nemotron-x` (the provider named once). Typing that label back into
/// `model.set` must save the real id, not a broken `nemotron-x`.
#[test]
fn the_shown_label_saves_the_providers_real_model_id() {
    let cfg: DeaconConfig = serde_yaml::from_str(
        "_config_version: 1\nproviders:\n  nvidia:\n    kind: nvidia\n    api_key_env: K\n    models: [nvidia/nemotron-x, z-ai/glm-5.2]\n",
    )
    .unwrap();
    assert_eq!(
        split_provider_model(&cfg, "nvidia/nemotron-x"),
        Some(("nvidia".into(), "nvidia/nemotron-x".into()))
    );
    // The full id still works, and so does an offered id without the prefix.
    assert_eq!(
        split_provider_model(&cfg, "nvidia/nvidia/nemotron-x"),
        Some(("nvidia".into(), "nvidia/nemotron-x".into()))
    );
    assert_eq!(
        split_provider_model(&cfg, "nvidia/z-ai/glm-5.2"),
        Some(("nvidia".into(), "z-ai/glm-5.2".into()))
    );
}

/// Critic I1: NVIDIA's ids come from its curated catalog, and most configs
/// list no models at all. The shown label still saves the real id, and the
/// router reads the same string to the same id: one tie rule, even when the
/// provider also lists the bare tail.
#[test]
fn a_curated_label_saves_the_real_id_with_no_models_listed() {
    use crate::application::provider_registry::ProviderRegistry;
    let yaml = "_config_version: 1\nproviders:\n  nvidia:\n    kind: nvidia\n    api_key_env: K\n";
    let cfg: DeaconConfig = serde_yaml::from_str(yaml).unwrap();
    let curated = cfg.providers["nvidia"].curated_defaults();
    let curated = *curated.iter().find(|m| m.starts_with("nvidia/")).unwrap();
    let saved = split_provider_model(&cfg, curated).unwrap();
    assert_eq!(saved, ("nvidia".into(), curated.into()));
    let routed = ProviderRegistry::from_config(&cfg.providers).resolve_model_str(curated, None);
    assert_eq!(routed.unwrap().model, curated, "the router agrees");

    let both = format!("{yaml}    models: [nemotron-x, nvidia/nemotron-x]\n");
    let cfg: DeaconConfig = serde_yaml::from_str(&both).unwrap();
    let saved = split_provider_model(&cfg, "nvidia/nemotron-x").unwrap().1;
    let routed = ProviderRegistry::from_config(&cfg.providers)
        .resolve_model_str("nvidia/nemotron-x", None)
        .unwrap();
    assert_eq!(
        (saved.as_str(), routed.model.as_str()),
        ("nvidia/nemotron-x", "nvidia/nemotron-x")
    );
}

#[test]
fn connectivity_test_skips_blank_poisoned_model_ids() {
    let spec = ProviderSpec {
        models: vec!["".to_owned(), "  ".to_owned(), "llama3.2".to_owned()],
        ..ProviderSpec::default()
    };
    assert_eq!(first_configured_model(&spec), Some("llama3.2"));
}

#[test]
fn explicit_route_fails_closed_when_its_key_is_missing() {
    let cfg: DeaconConfig = serde_yaml::from_str(
        "_config_version: 1\nproviders:\n  private:\n    kind: groq\n    api_key_env: REGENT_TEST_STRICT_ROUTE_KEY_THAT_IS_NOT_SET\n    models: [guard-model]\n",
    )
    .unwrap();
    let error = match explicit_provider(&cfg, "private/guard-model") {
        Ok(_) => panic!("an explicit route must not fall back to the default provider"),
        Err(error) => error,
    };
    assert!(error.contains("private"), "provider is named: {error}");
    assert!(error.contains("REGENT_TEST_STRICT_ROUTE_KEY_THAT_IS_NOT_SET"));
}
