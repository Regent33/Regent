//! What `voice.call_voice_set` writes, and what it refuses.
use super::call_voice_writes;
use serde_json::json;

#[test]
fn a_new_provider_clears_the_old_voice_and_model() {
    let w = call_voice_writes(&json!({"provider": "ElevenLabs", "voice": "abc"}), None).unwrap();
    assert_eq!(
        w,
        [
            ("REGENT_CALL_TTS", "elevenlabs".to_owned()),
            ("REGENT_CALL_TTS_VOICE", "abc".to_owned()),
            ("REGENT_CALL_TTS_MODEL", String::new()),
            ("REGENT_CALL_TTS_KEY", String::new()),
        ]
    );
}

#[test]
fn a_key_slot_and_switching_are_saved_as_given() {
    let w = call_voice_writes(&json!({"key": 3, "switch": false}), None).unwrap();
    assert_eq!(
        w,
        [
            ("REGENT_CALL_TTS_KEY", "3".to_owned()),
            ("REGENT_CALL_TTS_KEY_SWITCH", "off".to_owned()),
        ]
    );
    let w = call_voice_writes(&json!({"key": "2", "switch": "on"}), None).unwrap();
    assert_eq!(w[1], ("REGENT_CALL_TTS_KEY_SWITCH", "on".to_owned()));
    assert!(
        call_voice_writes(&json!({"key": 9}), None)
            .unwrap_err()
            .contains("slot from 1 to 8")
    );
    assert!(
        call_voice_writes(&json!({"switch": "maybe"}), None)
            .unwrap_err()
            .contains("on or off")
    );
}

/// Owner, 2026-10-20: NVIDIA chosen, no voice picked, nothing spoke. A
/// provider with a stock voice gets one like the Kokoro voice; one without
/// (Fish's voices are the account's own) still waits for a pick.
#[test]
fn a_provider_chosen_alone_gets_its_stock_voice() {
    let w = call_voice_writes(&json!({"provider": "nvidia"}), Some("9")).unwrap();
    assert_eq!(
        w[1],
        (
            "REGENT_CALL_TTS_VOICE",
            "Magpie-Multilingual.EN-US.Jason".to_owned()
        )
    );
    let w = call_voice_writes(&json!({"provider": "nvidia"}), Some("1")).unwrap();
    assert_eq!(w[1].1, "Magpie-Multilingual.EN-US.Aria", "like Bella");
    let w = call_voice_writes(&json!({"provider": "cartesia"}), None).unwrap();
    assert!(
        w[1].1.starts_with("47c38ca4"),
        "Daniel, a man like the default"
    );
    let w = call_voice_writes(&json!({"provider": "fish"}), Some("9")).unwrap();
    assert_eq!(w[1], ("REGENT_CALL_TTS_VOICE", String::new()));
}

#[test]
fn a_voice_alone_keeps_the_provider() {
    let w = call_voice_writes(&json!({"voice": "v2"}), None).unwrap();
    assert_eq!(w, [("REGENT_CALL_TTS_VOICE", "v2".to_owned())]);
}

#[test]
fn unknown_providers_unsafe_ids_and_empty_asks_are_refused() {
    assert!(
        call_voice_writes(&json!({"provider": "playht"}), None)
            .unwrap_err()
            .contains("isn't a call voice")
    );
    assert!(
        call_voice_writes(&json!({"voice": "../v1/user"}), None)
            .unwrap_err()
            .contains("isn't a voice id")
    );
    assert!(
        call_voice_writes(&json!({}), None)
            .unwrap_err()
            .contains("at least one")
    );
}
