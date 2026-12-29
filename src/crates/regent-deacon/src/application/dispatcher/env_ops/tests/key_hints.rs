//! The API Keys page: every model key row says what the key looks like and
//! where to get it, and the Ollama key belongs to the cloud service only.

use super::{auto_provider, env_key_rows_with};
use crate::domain::config::{DeaconConfig, ProviderKind, ProviderSpec};

#[test]
fn every_model_key_row_carries_a_hint_from_the_one_table() {
    let rows = env_key_rows_with(None, |_| None);
    let model_rows: Vec<_> = rows
        .iter()
        .filter(|r| r["group"] == "llm" || r["group"] == "local")
        .collect();
    assert!(model_rows.len() >= 32, "one row per provider key");
    for kind in ProviderKind::ALL {
        let var = kind.key_env_var();
        let row = model_rows
            .iter()
            .find(|r| r["name"] == var)
            .unwrap_or_else(|| panic!("{var} is not listed"));
        assert!(row["hint"].is_object(), "{var} has no hint");
        if kind.needs_key() {
            assert!(
                row["hint"]["url"]
                    .as_str()
                    .is_some_and(|u| u.starts_with("https://"))
            );
        }
    }
    let ollama = model_rows
        .iter()
        .find(|r| r["name"] == "OLLAMA_API_KEY")
        .unwrap();
    assert_eq!(ollama["hint"]["url"], "https://ollama.com/settings/keys");
    let nvidia = model_rows
        .iter()
        .find(|r| r["name"] == "NVIDIA_API_KEY")
        .unwrap();
    assert_eq!(nvidia["hint"]["shape"], "nvapi-…");
    // Keys that are not a model provider's carry no hint.
    let slack = rows
        .iter()
        .find(|r| r["name"] == "SLACK_BOT_TOKEN")
        .unwrap();
    assert!(slack["hint"].is_null());
}

/// OLLAMA_API_KEY is only ever the hosted service's credential. Saving it used
/// to add a LOCAL `ollama` entry reading it: the cloud key went to localhost and
/// never reached ollama.com.
#[test]
fn saving_the_ollama_key_adds_the_cloud_service_never_a_local_daemon() {
    let cfg = DeaconConfig::default();
    let (path, value) = auto_provider(&cfg, "OLLAMA_API_KEY").expect("adds ollama-cloud");
    assert_eq!(path, "providers.ollama-cloud");
    assert_eq!(value["kind"], "ollama-cloud");
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("config.yaml"), "_config_version: 1\n").unwrap();
    let (_, parsed) = super::super::config_ops::set_config_path(dir.path(), &path, &value).unwrap();
    assert_eq!(
        parsed.providers["ollama-cloud"].kind,
        ProviderKind::OllamaCloud
    );

    // A keyless local Ollama already configured does not block the cloud one.
    let mut cfg = DeaconConfig::default();
    let local = ProviderSpec {
        kind: ProviderKind::Ollama,
        ..ProviderSpec::default()
    };
    cfg.providers.insert("ollama".to_owned(), local);
    let (path, _) = auto_provider(&cfg, "OLLAMA_API_KEY").expect("adds ollama-cloud");
    assert_eq!(path, "providers.ollama-cloud");
}
