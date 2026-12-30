//! Settings of `speech` that are gone, and the files that still hold them.

use super::super::DeaconConfig;

/// Every config.yaml Regent wrote had these two, and nothing ever used them:
/// such a file still loads, and nobody is shown a setting without an effect.
#[test]
fn retired_vision_settings_load_and_are_not_offered() {
    let old = "speech:\n  vision:\n    input_mode: native\n    provider: eyes\n    model: glm\n    download_timeout: 30\n";
    let config: DeaconConfig = serde_yaml::from_str(old).unwrap();
    assert_eq!(config.speech.vision.provider, "eyes");
    let shown = serde_yaml::to_string(&config).unwrap();
    assert!(shown.contains("provider: eyes"), "{shown}");
    for gone in ["input_mode", "download_timeout"] {
        assert!(!shown.contains(gone), "{gone} is still offered");
    }
}
