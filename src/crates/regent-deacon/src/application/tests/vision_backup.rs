//! Which model reads a picture when the chosen one is slow (owner, 2026-12-22).
use super::super::tests::{ENV_LOCK, EnvSnapshot, config, export_for};
use super::VARS;
use crate::domain::config::DeaconConfig;
use regent_kernel::ModelRef;

/// The owner's setup: pictures on one provider, calls on another.
fn owners() -> DeaconConfig {
    let mut cfg = config();
    cfg.providers.insert(
        "router".into(),
        serde_json::from_value(serde_json::json!({
            "kind": "openrouter", "api_key_env": "OPENROUTER_API_KEY", "models": ["openai/luna"]
        }))
        .unwrap(),
    );
    cfg.speech.vision.provider = "eyes".into();
    cfg.speech.vision.model = "vision-model".into();
    cfg.speech.call.fast_model = "router/openai/luna".into();
    cfg
}

fn exported(cfg: &DeaconConfig) -> [Option<String>; 3] {
    export_for(cfg);
    let found = VARS.map(|var| std::env::var(var).ok());
    super::remove(VARS);
    found
}

#[test]
fn the_calls_model_backs_up_the_picture_reader_unless_fallback_is_off() {
    let _lock = ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let _env = EnvSnapshot::isolated();
    unsafe {
        std::env::set_var("OPENROUTER_API_KEY", "router-sentinel");
        std::env::set_var("VISION_TEST_KEY", "vision-sentinel");
    }
    let mut cfg = owners();
    let some = |s: &str| Some(s.to_owned());
    let want = [
        some("https://openrouter.ai/api/v1"),
        some("openai/luna"),
        some("router-sentinel"),
    ];
    assert_eq!(exported(&cfg), want);
    export_for(&cfg);
    assert_eq!(
        std::env::var("REGENT_VISION_MODEL").unwrap(),
        "vision-model",
        "the owner's own choice still reads first"
    );

    // Off: left-overs are cleared, and a picture goes nowhere else.
    cfg.agents_defaults.auto_fallback = false;
    assert_eq!(exported(&cfg), [None, None, None]);
}

/// The owner's main model runs on their second key, as the first one's account
/// is empty. Pictures went out on the first, were refused at once (HTTP 402),
/// and every read on a call ran out of time (2026-12-23).
#[test]
fn a_picture_goes_out_on_the_key_the_main_model_is_pinned_to() {
    let _lock = ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let _env = EnvSnapshot::isolated();
    unsafe {
        std::env::set_var("OPENROUTER_API_KEY", "empty-sentinel");
        std::env::set_var("OPENROUTER_API_KEY_2", "paid-sentinel");
        std::env::set_var("VISION_TEST_KEY", "vision-sentinel");
    }
    let mut cfg = owners();
    cfg.agents_defaults.primary = Some(ModelRef::new("router", "openai/main").with_key_slot(2));
    assert_eq!(exported(&cfg)[2].as_deref(), Some("paid-sentinel"));

    // The picture model itself on that provider: the same key.
    cfg.speech.vision.provider = "router".into();
    export_for(&cfg);
    let own = std::env::var("REGENT_VISION_API_KEY").unwrap();
    assert!(own == "paid-sentinel", "the picked model's own route too");

    // No picture model picked: pictures, videos and PDFs follow the main one.
    cfg.speech.vision.provider = "auto".into();
    export_for(&cfg);
    let auto = std::env::var("REGENT_VISION_API_KEY").unwrap();
    assert!(auto == "paid-sentinel", "Auto too");

    // Another provider's key is not theirs to pin.
    cfg.agents_defaults.primary = Some(ModelRef::new("eyes", "main").with_key_slot(2));
    assert_eq!(exported(&cfg)[2].as_deref(), Some("empty-sentinel"));
}

/// Pictures, calls and the chat all ran on one plan. At its limit the chat went
/// on elsewhere, and pictures were refused twice by the same plan.
#[test]
fn a_backup_on_the_same_provider_is_none() {
    let _lock = ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let _env = EnvSnapshot::isolated();
    unsafe {
        std::env::set_var("OPENROUTER_API_KEY", "router-sentinel");
        std::env::set_var("VISION_TEST_KEY", "vision-sentinel");
    }
    let mut cfg = owners();
    cfg.speech.call.fast_model = "eyes/vision-model".into();
    assert_eq!(exported(&cfg)[1].as_deref(), Some("openai/luna"));
    // Nowhere else to go: the same provider's other model is better than none.
    cfg.providers.remove("router");
    assert_eq!(exported(&cfg)[1].as_deref(), Some("vision-model"));
}

#[test]
fn no_backup_without_a_key_or_a_model_to_run() {
    let _lock = ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let _env = EnvSnapshot::isolated();
    assert_eq!(exported(&owners()), [None, None, None], "no key for it");
    let mut cfg = owners();
    cfg.speech.call.fast_model.clear();
    assert_eq!(exported(&cfg), [None, None, None], "main is not configured");
}
