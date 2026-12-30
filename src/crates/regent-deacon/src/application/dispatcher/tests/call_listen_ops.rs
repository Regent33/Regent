//! What `voice.call_listen_set` writes, and what it refuses.
use super::call_listen_writes;
use serde_json::json;

#[test]
fn a_new_listener_clears_the_old_model_and_key() {
    let w = call_listen_writes(&json!({"provider": "Groq"})).unwrap();
    assert_eq!(
        w,
        [
            ("REGENT_CALL_ASR", "groq".to_owned()),
            ("REGENT_CALL_ASR_MODEL", String::new()),
            ("REGENT_CALL_ASR_KEY", String::new()),
        ]
    );
}

#[test]
fn slot_and_switch_save_under_the_listening_names() {
    let w = call_listen_writes(&json!({"key": 2, "switch": "off"})).unwrap();
    assert_eq!(
        w,
        [
            ("REGENT_CALL_ASR_KEY", "2".to_owned()),
            ("REGENT_CALL_ASR_KEY_SWITCH", "off".to_owned()),
        ]
    );
}

#[test]
fn unknown_listeners_and_voices_are_refused() {
    let e = call_listen_writes(&json!({"provider": "playht"})).unwrap_err();
    assert!(e.contains("isn't a call listener"), "{e}");
    // NVIDIA hears now (Parakeet, 2026-10-20).
    assert!(call_listen_writes(&json!({"provider": "nvidia"})).is_ok());
    // A listener has no voice: a voice alone is nothing to save.
    let e = call_listen_writes(&json!({"voice": "v1"})).unwrap_err();
    assert_eq!(e, "give at least one of: provider, model, key, switch");
}
