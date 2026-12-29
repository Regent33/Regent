//! Auto routing treats the vision base URL and key as one unit: it never
//! pairs the main provider's key with an endpoint the owner chose, and never
//! takes back a value the owner has since set (#[path] unit tests).

use super::tests::{ENV_LOCK, EnvSnapshot, config, export_for};
use regent_kernel::ModelRef;

fn var(name: &str) -> Option<String> {
    std::env::var(name).ok()
}

#[test]
fn a_custom_base_never_gets_the_main_providers_key() {
    let _lock = ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let _env = EnvSnapshot::isolated();
    unsafe {
        std::env::set_var("OPENROUTER_API_KEY", "main-key");
        std::env::set_var("REGENT_VISION_BASE_URL", "https://my-vision.example/v1");
    }

    export_for(&config());

    assert_eq!(
        var("REGENT_VISION_BASE_URL").as_deref(),
        Some("https://my-vision.example/v1")
    );
    assert_eq!(var("REGENT_VISION_API_KEY"), None, "no key for their host");
}

#[test]
fn the_owners_custom_endpoint_survives_a_reload_after_auto_had_routed() {
    let _lock = ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let _env = EnvSnapshot::isolated();
    unsafe { std::env::set_var("OPENROUTER_API_KEY", "main-key") };
    let cfg = config();
    export_for(&cfg);
    assert_eq!(var("REGENT_VISION_API_KEY").as_deref(), Some("main-key"));

    // Settings: the owner types their own endpoint and key (env.set), then
    // the config is re-applied.
    unsafe {
        std::env::set_var("REGENT_VISION_BASE_URL", "https://my-vision.example/v1");
        std::env::set_var("REGENT_VISION_API_KEY", "custom-key");
    }
    export_for(&cfg);

    assert_eq!(
        var("REGENT_VISION_BASE_URL").as_deref(),
        Some("https://my-vision.example/v1")
    );
    assert_eq!(var("REGENT_VISION_API_KEY").as_deref(), Some("custom-key"));
    let marker = var("REGENT_VISION_AUTO").unwrap_or_default();
    assert!(!marker.contains("API_KEY") && !marker.contains("BASE_URL"));
}

#[test]
fn the_owners_key_never_gets_the_main_providers_base() {
    let _lock = ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let _env = EnvSnapshot::isolated();
    unsafe {
        std::env::set_var("OPENROUTER_API_KEY", "main-key");
        std::env::set_var("REGENT_VISION_BASE_URL", "https://my-vision.example/v1");
        std::env::set_var("REGENT_VISION_API_KEY", "owners-custom-key");
    }
    let cfg = config();
    export_for(&cfg);

    // The owner removes the endpoint and leaves the key behind.
    unsafe { std::env::remove_var("REGENT_VISION_BASE_URL") };
    export_for(&cfg);

    assert_eq!(var("REGENT_VISION_BASE_URL"), None, "no base for their key");
    assert_eq!(
        var("REGENT_VISION_API_KEY").as_deref(),
        Some("owners-custom-key")
    );
    let marker = var("REGENT_VISION_AUTO").unwrap_or_default();
    assert!(!marker.contains("BASE_URL") && !marker.contains("API_KEY"));
}

/// No key and no address of their own: pictures go where the chat goes, and
/// the key of a provider that isn't the main one stays at home.
#[test]
fn a_main_model_on_a_chatgpt_plan_takes_its_own_pictures() {
    let _lock = ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let _env = EnvSnapshot::isolated();
    unsafe { std::env::set_var("OPENROUTER_API_KEY", "other-key") };
    let mut cfg = config();
    let plan = serde_json::json!({"kind": "chatgpt", "models": ["gpt-6-luna"]});
    let plan = serde_json::from_value(plan).unwrap();
    cfg.providers.insert("chatgpt".into(), plan);
    cfg.agents_defaults.primary = Some(ModelRef::new("chatgpt", "gpt-6-luna"));
    export_for(&cfg);
    assert_eq!(var("REGENT_VISION_BASE_URL").unwrap(), "chatgpt-plan");
    assert_eq!(var("REGENT_VISION_MODEL").unwrap(), "gpt-6-luna");
    assert_eq!(var("REGENT_VISION_API_KEY"), None);

    // Back on a key, back to its address.
    cfg.agents_defaults.primary = Some(ModelRef::new("main", "main-model"));
    export_for(&cfg);
    assert!(
        var("REGENT_VISION_BASE_URL")
            .unwrap()
            .contains("openrouter")
    );
    assert_eq!(var("REGENT_VISION_API_KEY").unwrap(), "other-key");
}
