//! config.yaml loader: serde-deserialise with additive defaults.
//! Secrets (API keys) must live in env vars only — this loader never reads them.

use crate::domain::config::{CURRENT_CONFIG_VERSION, DeaconConfig};
use crate::domain::errors::DeaconError;
use std::path::{Path, PathBuf};

/// Resolves `~` to the user home directory on the leading segment.
pub fn expand_tilde(path: &str) -> PathBuf {
    if let Some(rest) = path.strip_prefix("~/") {
        let home = std::env::var("USERPROFILE")
            .or_else(|_| std::env::var("HOME"))
            .unwrap_or_default();
        // Joined as it is, `~/\\host\share` would leave home for that computer.
        PathBuf::from(home).join(rest.trim_start_matches(['/', '\\']))
    } else if path == "~" {
        let home = std::env::var("USERPROFILE")
            .or_else(|_| std::env::var("HOME"))
            .unwrap_or_default();
        PathBuf::from(home)
    } else {
        PathBuf::from(path)
    }
}

/// Loads `$REGENT_HOME/config.yaml`. Creates it with defaults when absent.
/// Warn-logs when the stored version is older than the current schema version.
/// Env overrides (HTTP agent listener) are applied last, so a launcher can enable
/// `/v1/chat` without editing the user's config.yaml.
pub fn load_config(regent_home: &Path) -> Result<DeaconConfig, DeaconError> {
    let path = regent_home.join("config.yaml");
    let mut cfg = if !path.exists() {
        let cfg = DeaconConfig::default();
        save_config(&path, &cfg)?;
        cfg
    } else {
        let raw = std::fs::read_to_string(&path).map_err(DeaconError::Io)?;
        let mut cfg: DeaconConfig = serde_yaml::from_str(&raw).map_err(DeaconError::Yaml)?;
        if cfg.config_version < CURRENT_CONFIG_VERSION {
            tracing::warn!(
                stored = cfg.config_version,
                current = CURRENT_CONFIG_VERSION,
                "config.yaml version is older than current schema; \
                 missing keys filled with defaults"
            );
            migrate_config(&path, &mut cfg)?;
        }
        cfg
    };
    apply_http_env_overrides(&mut cfg);
    // The constitution is never disableable: force it on regardless of what the
    // file (or a config.set) says, so the values layer is always seeded and
    // rendered. `config.set constitution.enabled false` is thus a no-op in
    // effect — the next load overrides it back to on.
    cfg.constitution.enabled = true;
    Ok(cfg)
}

/// Schema v2 corrected the local speech labels. Butler has always executed the
/// bundled Whisper/Kokoro server; v1 accidentally exposed placeholder Qwen
/// names in status/settings. Only exact untouched v1 placeholders migrate, so
/// a user-selected/custom model is never overwritten.
fn migrate_config(path: &Path, cfg: &mut DeaconConfig) -> Result<(), DeaconError> {
    if cfg.config_version < 2 {
        if cfg.speech.asr.provider.eq_ignore_ascii_case("local")
            && cfg.speech.asr.model == "qwen3-asr-1.7b"
            && cfg.speech.asr.base_url.trim().is_empty()
            && cfg.speech.asr.weights.is_empty()
        {
            cfg.speech.asr.model = "whisper".to_owned();
        }
        if cfg.speech.tts.provider.eq_ignore_ascii_case("local")
            && cfg.speech.tts.model == "qwen3-tts-1.7b"
            && cfg.speech.tts.base_url.trim().is_empty()
            && cfg.speech.tts.weights.is_empty()
        {
            cfg.speech.tts.model = "kokoro-en-v0_19".to_owned();
        }
        cfg.config_version = 2;
    }
    // v3 added the `gatekeeper:` section. Additive: serde fills the (off)
    // default, and the default is not written back, so nothing else changes.
    if cfg.config_version < 3 {
        cfg.config_version = 3;
    }
    save_config(path, cfg)
}

/// Lets a launcher enable the HTTP agent (`/v1/chat`) via env without touching
/// config.yaml: `REGENT_HTTP_ENABLED`, `REGENT_HTTP_BIND`, `REGENT_HTTP_TOKEN`.
/// The token is a per-process value (not an API key), so env is appropriate.
fn apply_http_env_overrides(cfg: &mut DeaconConfig) {
    if let Ok(v) = std::env::var("REGENT_HTTP_ENABLED") {
        cfg.http.enabled = matches!(v.trim(), "1" | "true" | "TRUE" | "yes");
    }
    if let Ok(bind) = std::env::var("REGENT_HTTP_BIND")
        && !bind.trim().is_empty()
    {
        cfg.http.bind = bind;
    }
    if let Ok(token) = std::env::var("REGENT_HTTP_TOKEN")
        && !token.trim().is_empty()
    {
        cfg.http.token = token;
    }
}

/// Writes the whole file — seeding a fresh one, or the v1→v2 migration above.
///
/// Under the same lock and atomic replace as every other config write. Two
/// deacons starting together (a CLI one-shot alongside the desktop app) would
/// otherwise both migrate and race, and a plain `fs::write` that dies partway
/// leaves a truncated config where a working one used to be.
fn save_config(path: &Path, cfg: &DeaconConfig) -> Result<(), DeaconError> {
    let yaml = serde_yaml::to_string(cfg).map_err(DeaconError::Yaml)?;
    crate::infra::config_offline::write_config_locked(path, &yaml)
        .map_err(|e| DeaconError::Io(std::io::Error::other(e)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn missing_config_creates_default() {
        let dir = TempDir::new().unwrap();
        let cfg = load_config(dir.path()).unwrap();
        assert_eq!(cfg.config_version, CURRENT_CONFIG_VERSION);
        assert!(dir.path().join("config.yaml").exists());
    }

    #[test]
    fn partial_yaml_fills_defaults() {
        let dir = TempDir::new().unwrap();
        std::fs::write(dir.path().join("config.yaml"), "_config_version: 1\n").unwrap();
        let cfg = load_config(dir.path()).unwrap();
        assert_eq!(cfg.model.default, "claude-sonnet-5-6");
        assert_eq!(cfg.cron.tick_interval_secs, 30);
    }

    #[test]
    fn unknown_keys_are_a_hard_error_never_a_silent_default() {
        let dir = TempDir::new().unwrap();
        std::fs::write(
            dir.path().join("config.yaml"),
            "_config_version: 1\nmodel:\n  defalut: \"typo\"\n",
        )
        .unwrap();
        assert!(load_config(dir.path()).is_err());
    }

    #[test]
    fn constitution_is_forced_on_even_when_the_file_disables_it() {
        let dir = TempDir::new().unwrap();
        std::fs::write(
            dir.path().join("config.yaml"),
            "_config_version: 1\nconstitution:\n  enabled: false\n",
        )
        .unwrap();
        let cfg = load_config(dir.path()).unwrap();
        assert!(
            cfg.constitution.enabled,
            "constitution is never disableable"
        );
    }

    #[test]
    fn round_trip_preserves_values() {
        let dir = TempDir::new().unwrap();
        let mut original = DeaconConfig::default();
        original.model.default = "claude-opus-4-8".to_owned();
        original.cron.tick_interval_secs = 60;
        let yaml = serde_yaml::to_string(&original).unwrap();
        std::fs::write(dir.path().join("config.yaml"), yaml).unwrap();
        let loaded = load_config(dir.path()).unwrap();
        assert_eq!(loaded.model.default, "claude-opus-4-8");
        assert_eq!(loaded.cron.tick_interval_secs, 60);
    }

    #[test]
    fn v1_local_qwen_placeholders_migrate_to_actual_bundled_engines() {
        let dir = TempDir::new().unwrap();
        std::fs::write(
            dir.path().join("config.yaml"),
            "_config_version: 1\nspeech:\n  asr:\n    provider: local\n    model: qwen3-asr-1.7b\n  tts:\n    provider: local\n    model: qwen3-tts-1.7b\n",
        )
        .unwrap();

        let cfg = load_config(dir.path()).unwrap();
        // v1 migrates through every later step to the current schema.
        assert_eq!(cfg.config_version, CURRENT_CONFIG_VERSION);
        assert_eq!(cfg.speech.asr.model, "whisper");
        assert_eq!(cfg.speech.tts.model, "kokoro-en-v0_19");

        let saved = std::fs::read_to_string(dir.path().join("config.yaml")).unwrap();
        assert!(saved.contains(&format!("_config_version: {CURRENT_CONFIG_VERSION}")));
        assert!(saved.contains("model: whisper"));
        assert!(saved.contains("model: kokoro-en-v0_19"));
    }

    #[test]
    fn v1_custom_local_speech_models_are_preserved() {
        let dir = TempDir::new().unwrap();
        std::fs::write(
            dir.path().join("config.yaml"),
            "_config_version: 1\nspeech:\n  asr:\n    provider: local\n    model: custom-asr\n  tts:\n    provider: local\n    model: custom-tts\n",
        )
        .unwrap();

        let cfg = load_config(dir.path()).unwrap();
        assert_eq!(cfg.config_version, CURRENT_CONFIG_VERSION);
        assert_eq!(cfg.speech.asr.model, "custom-asr");
        assert_eq!(cfg.speech.tts.model, "custom-tts");
    }

    /// v2 -> v3 adds the (off) `gatekeeper:` section in memory only: the saved
    /// file gains no section, so it still loads on a build without one.
    #[test]
    fn v2_upgrades_to_v3_without_writing_a_gatekeeper_section() {
        let dir = TempDir::new().unwrap();
        std::fs::write(
            dir.path().join("config.yaml"),
            "_config_version: 2
",
        )
        .unwrap();
        let cfg = load_config(dir.path()).unwrap();
        assert_eq!(cfg.config_version, 3);
        assert_eq!(
            cfg.gatekeeper,
            crate::domain::config::GatekeeperConfig::default()
        );
        let saved = std::fs::read_to_string(dir.path().join("config.yaml")).unwrap();
        assert!(saved.contains("_config_version: 3"));
        assert!(!saved.contains("gatekeeper"), "{saved}");
    }

    #[test]
    fn a_home_path_stays_in_the_home_folder() {
        let home = expand_tilde("~");
        for path in [r"~/\\host\share", "~///host/share", "~/models"] {
            let full = expand_tilde(path);
            assert!(full.starts_with(&home), "{path}: {}", full.display());
        }
    }
}
