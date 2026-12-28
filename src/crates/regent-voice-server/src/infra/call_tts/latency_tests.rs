use super::*;

#[test]
fn a_working_voice_never_looks_up_backup_metadata() {
    let env = lookup(&[
        ("REGENT_CALL_TTS", "cartesia"),
        ("REGENT_CALL_TTS_VOICE", "../test"),
        ("CARTESIA_API_KEY", "c"),
        ("NVIDIA_API_KEY", "n"),
    ]);
    let t = CallTts::with_env(
        None,
        Box::new(move |key| {
            assert!(
                !key.starts_with("NVIDIA_API_KEY"),
                "read a backup before trying the selected voice"
            );
            env(key)
        }),
    );
    let mut called = Vec::new();
    let result = t.synthesize_with(
        |l| l.synthesize("hi"),
        |h| {
            called.push(h.provider.id);
            Local.synthesize("hi")
        },
    );
    assert!(result.is_ok());
    assert_eq!(called, ["cartesia"]);
    assert!(t.genders.lock().unwrap().is_empty());
}

#[test]
fn a_failed_preferred_voice_is_tried_once_then_matched_by_gender() {
    let t = tts(&[
        ("REGENT_CALL_TTS", "cartesia"),
        ("REGENT_CALL_TTS_VOICE", "archie"),
        ("CARTESIA_API_KEY", "c"),
        ("OPENAI_API_KEY", "o"),
    ]);
    t.genders
        .lock()
        .unwrap()
        .insert("cartesia:archie".into(), Some(Gender::Male));
    let mut voices = Vec::new();
    let audio = t.synthesize_with(
        |l| l.synthesize("hi"),
        |h| {
            voices.push(h.voice);
            if h.provider.id == "cartesia" {
                return Err("Unavailable".into());
            }
            Local.synthesize("hi")
        },
    );
    assert!(audio.is_ok());
    assert_eq!(voices, ["archie", "onyx"]);
}

#[test]
fn a_successful_local_turn_never_reads_keys_for_backup_providers() {
    let t = CallTts::with_env(
        Some(Arc::new(Local)),
        Box::new(|name| {
            assert!(!name.contains("API_KEY"), "unnecessary lookup of {name}");
            None
        }),
    );
    assert_eq!(t.synthesize("hello").unwrap().sample_rate, 16000);
}

#[test]
fn the_opening_phrase_reaches_the_caller_before_the_remainder_is_synthesized() {
    use crate::infra::engines::CallAudio;
    use std::sync::Mutex;
    #[derive(Default)]
    struct Record(Mutex<Vec<String>>);
    impl TtsEngine for Record {
        fn synthesize(&self, text: &str) -> Result<AudioBuffer, String> {
            self.0.lock().unwrap().push(text.into());
            Local.synthesize(text)
        }
    }
    let voice = Arc::new(Record::default());
    let t = CallTts::with_env(Some(voice.clone()), lookup(&[]));
    let sentence = "Your next appointment is on Friday.";
    let CallAudio::Stream(mut packets) = t.sentence(sentence, true).unwrap() else {
        panic!("blocked on the full sentence")
    };
    assert!(packets.next().unwrap().is_ok());
    assert_eq!(*voice.0.lock().unwrap(), ["Your next appointment"]);
    assert!(packets.next().unwrap().is_ok());
    assert!(packets.next().is_none());
    assert_eq!(voice.0.lock().unwrap().join(" "), sentence);
}
