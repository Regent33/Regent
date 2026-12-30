use super::*;
use serde_json::json;

pub(super) static ENV_LOCK: Mutex<()> = Mutex::new(());
const TEST_VARS: [&str; 13] = [
    MARKER,
    POINT_MODEL,
    "REGENT_VISION_POINT_BASE_URL",
    "REGENT_VISION_POINT_API_KEY",
    "REGENT_VISION_BASE_URL",
    "REGENT_VISION_API_KEY",
    "REGENT_VISION_MODEL",
    "REGENT_PROVIDER",
    "REGENT_BASE_URL",
    "REGENT_API_KEY",
    "OPENROUTER_API_KEY",
    "OPENROUTER_API_KEY_2",
    "VISION_TEST_KEY",
];

pub(super) struct EnvSnapshot(Vec<(&'static str, Option<OsString>)>);

impl EnvSnapshot {
    pub(super) fn isolated() -> Self {
        let saved = TEST_VARS
            .into_iter()
            .map(|var| (var, std::env::var_os(var)))
            .collect();
        remove(TEST_VARS);
        *EXPLICIT_STATE.lock().unwrap() = ExplicitState::default();
        WRITTEN.lock().unwrap().clear();
        Self(saved)
    }
}

impl Drop for EnvSnapshot {
    fn drop(&mut self) {
        remove(TEST_VARS);
        for (var, value) in &self.0 {
            if let Some(value) = value {
                unsafe { std::env::set_var(var, value) };
            }
        }
        *EXPLICIT_STATE.lock().unwrap() = ExplicitState::default();
    }
}

/// What the binary's routing snapshot hands the export: the kind (env wins),
/// the base URL, the primary model.
pub(super) fn export_for(cfg: &DeaconConfig) -> ProviderKind {
    let kind = ProviderKind::from_env_or(cfg.model.provider);
    let base_url = std::env::var("REGENT_BASE_URL")
        .ok()
        .or_else(|| cfg.model.base_url.clone());
    export_vision_route(
        kind,
        base_url.as_deref(),
        cfg.agents_defaults.primary.as_ref(),
        cfg,
    );
    kind
}

pub(super) fn config() -> DeaconConfig {
    serde_json::from_value(json!({
        "model": { "provider": "openrouter" },
        "providers": {
            "eyes": {
                "kind": "nvidia",
                "api_key_env": "VISION_TEST_KEY",
                "models": ["vision-model"]
            }
        },
        "agents_defaults": {
            "primary": { "provider": "main", "model": "main-model" }
        }
    }))
    .unwrap()
}

#[test]
fn explicit_provider_exports_base_key_and_model_over_manual_env() {
    let _lock = ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let _env = EnvSnapshot::isolated();
    unsafe {
        std::env::set_var("OPENROUTER_API_KEY", "main-key");
        std::env::set_var("VISION_TEST_KEY", "vision-key");
        std::env::set_var("REGENT_VISION_MODEL", "manual-model");
    }
    let mut cfg = config();
    cfg.speech.vision.provider = "eyes".into();
    cfg.speech.vision.model = "vision-model".into();

    export_for(&cfg);

    assert_eq!(
        std::env::var("REGENT_VISION_BASE_URL").unwrap(),
        "https://integrate.api.nvidia.com/v1"
    );
    assert_eq!(
        std::env::var("REGENT_VISION_API_KEY").unwrap(),
        "vision-key"
    );
    assert_eq!(
        std::env::var("REGENT_VISION_MODEL").unwrap(),
        "vision-model"
    );
}

#[test]
fn auto_derives_the_main_route() {
    let _lock = ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let _env = EnvSnapshot::isolated();
    unsafe { std::env::set_var("OPENROUTER_API_KEY", "main-key") };
    let cfg = config();

    export_for(&cfg);

    assert_eq!(
        std::env::var("REGENT_VISION_BASE_URL").unwrap(),
        "https://openrouter.ai/api/v1"
    );
    assert_eq!(std::env::var("REGENT_VISION_API_KEY").unwrap(), "main-key");
    assert_eq!(std::env::var("REGENT_VISION_MODEL").unwrap(), "main-model");
}

#[test]
fn explicit_provider_without_its_key_falls_back_to_auto() {
    let _lock = ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let _env = EnvSnapshot::isolated();
    unsafe { std::env::set_var("OPENROUTER_API_KEY", "main-key") };
    let mut cfg = config();
    cfg.speech.vision.provider = "eyes".into();
    cfg.speech.vision.model = "vision-model".into();

    let kind = export_for(&cfg);

    assert_eq!(kind, ProviderKind::OpenRouter);
    assert_eq!(std::env::var("REGENT_VISION_MODEL").unwrap(), "main-model");
    assert_eq!(std::env::var("REGENT_VISION_API_KEY").unwrap(), "main-key");
}

#[test]
fn switching_explicit_to_auto_restores_manual_env() {
    let _lock = ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let _env = EnvSnapshot::isolated();
    unsafe {
        std::env::set_var("OPENROUTER_API_KEY", "main-key");
        std::env::set_var("VISION_TEST_KEY", "vision-key");
        std::env::set_var("REGENT_VISION_BASE_URL", "https://manual.example/v1");
        std::env::set_var("REGENT_VISION_API_KEY", "manual-key");
        std::env::set_var("REGENT_VISION_MODEL", "manual-model");
    }
    let mut cfg = config();
    cfg.speech.vision.provider = "eyes".into();
    cfg.speech.vision.model = "vision-model".into();
    export_for(&cfg);

    cfg.speech.vision.provider = "auto".into();
    cfg.speech.vision.model.clear();
    export_for(&cfg);

    assert_eq!(
        std::env::var("REGENT_VISION_BASE_URL").unwrap(),
        "https://manual.example/v1"
    );
    assert_eq!(
        std::env::var("REGENT_VISION_API_KEY").unwrap(),
        "manual-key"
    );
    assert_eq!(
        std::env::var("REGENT_VISION_MODEL").unwrap(),
        "manual-model"
    );
    assert!(std::env::var(MARKER).is_err());
}

#[test]
fn the_point_model_follows_config_both_ways() {
    let _lock = ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let _env = EnvSnapshot::isolated();
    let mut cfg = config();
    cfg.speech.vision.point_model = "anthropic/claude-haiku-5.5".into();
    export_for(&cfg);
    assert_eq!(
        std::env::var(POINT_MODEL).unwrap(),
        "anthropic/claude-haiku-5.5"
    );
    cfg.speech.vision.point_model.clear();
    export_for(&cfg);
    assert!(std::env::var_os(POINT_MODEL).is_none());
}

#[test]
fn pointing_on_its_own_provider_gets_that_providers_endpoint_and_key() {
    let _lock = ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let _env = EnvSnapshot::isolated();
    unsafe {
        std::env::set_var("OPENROUTER_API_KEY", "main-key");
        std::env::set_var("VISION_TEST_KEY", "pointing-key");
    }
    let mut cfg = config();
    cfg.speech.vision.point_provider = "eyes".into();
    cfg.speech.vision.point_model = "grounder".into();
    export_for(&cfg);
    assert_eq!(
        std::env::var("REGENT_VISION_POINT_BASE_URL").unwrap(),
        "https://integrate.api.nvidia.com/v1"
    );
    assert_eq!(
        std::env::var("REGENT_VISION_POINT_API_KEY").unwrap(),
        "pointing-key"
    );
    assert_eq!(std::env::var(POINT_MODEL).unwrap(), "grounder");

    // Back to the vision route: every pointing variable goes.
    cfg.speech.vision.point_provider.clear();
    cfg.speech.vision.point_model.clear();
    export_for(&cfg);
    for var in POINT_VARS {
        assert!(std::env::var_os(var).is_none(), "{var} left behind");
    }
}

#[test]
fn a_pointing_provider_without_a_model_falls_back_to_vision() {
    let _lock = ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let _env = EnvSnapshot::isolated();
    let mut cfg = config();
    cfg.speech.vision.point_provider = "eyes".into();
    export_for(&cfg);
    assert!(std::env::var_os("REGENT_VISION_POINT_BASE_URL").is_none());
}

/// The plan chosen as the only provider, with no list of models: Regent asked
/// for an OpenRouter key to look at a picture (2026-12-28).
#[test]
fn the_plan_alone_looks_at_pictures_too() {
    let _lock = ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let _env = EnvSnapshot::isolated();
    let mut cfg = DeaconConfig::default();
    cfg.model.default = "gpt-6.1-terra".to_owned();
    export_vision_route(ProviderKind::ChatGpt, None, None, &cfg);
    let set = |var: &str| std::env::var(var).unwrap_or_default();
    assert_eq!(
        set("REGENT_VISION_BASE_URL"),
        regent_tools::infra::vision_plan::PLAN
    );
    assert_eq!(set("REGENT_VISION_MODEL"), "gpt-6.1-terra");
}
