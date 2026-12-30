//! `model.effort: ultra`, `model.thinking` and `chat.show_thinking`.

use crate::domain::config::DeaconConfig;
use regent_providers::Effort;

#[test]
fn both_are_on_by_default_and_not_written_until_changed() {
    let mut c = DeaconConfig::default();
    assert!(c.model.thinking && c.chat.show_thinking);
    // Older builds refuse unknown keys: untouched, these stay unwritten.
    let yaml = serde_yaml::to_string(&c).unwrap();
    assert!(!yaml.contains("thinking"), "{yaml}");

    c.model.effort = Effort::Ultra;
    c.model.thinking = false;
    c.chat.show_thinking = false;
    let yaml = serde_yaml::to_string(&c).unwrap();
    assert!(yaml.contains("effort: ultra"), "{yaml}");
    let back: DeaconConfig = serde_yaml::from_str(&yaml).unwrap();
    assert!(!back.model.thinking && !back.chat.show_thinking);
    assert_eq!(
        back.model.effort,
        Effort::Ultra,
        "kept for when it is on again"
    );
}

#[test]
fn fast_mode_is_off_and_unwritten_until_somebody_turns_it_on() {
    let mut c = DeaconConfig::default();
    assert!(!c.model.fast && !serde_yaml::to_string(&c).unwrap().contains("fast:"));
    c.model.fast = true;
    let back: DeaconConfig = serde_yaml::from_str(&serde_yaml::to_string(&c).unwrap()).unwrap();
    assert!(back.model.fast);
}

#[test]
fn what_a_message_does_meanwhile_is_each_apps_own_until_it_is_chosen() {
    let mut c = DeaconConfig::default();
    assert!(!serde_yaml::to_string(&c).unwrap().contains("while_busy"));
    c.chat.while_busy = Some(crate::domain::config::WhileBusy::Queue);
    let yaml = serde_yaml::to_string(&c).unwrap();
    assert!(yaml.contains("while_busy: queue"), "{yaml}");
    assert!(serde_yaml::from_str::<DeaconConfig>("chat:\n  while_busy: later\n").is_err());
}

#[test]
fn a_level_nobody_can_pick_is_refused() {
    for yaml in [
        "model:\n  effort: 'off'\n",
        "model:\n  effort: ultimate\n",
        "chat:\n  show_thinkin: false\n",
    ] {
        assert!(
            serde_yaml::from_str::<DeaconConfig>(yaml).is_err(),
            "{yaml}"
        );
    }
}
