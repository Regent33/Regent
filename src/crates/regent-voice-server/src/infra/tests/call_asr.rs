//! Which listener hears a turn, without the network: nothing picked, or a
//! hosted one with no key, hears with Whisper; the slots order like the
//! voice's.
use super::*;
use std::collections::HashMap;

/// Whisper, as far as these tests care.
struct Local;

impl AsrEngine for Local {
    fn transcribe(&self, _audio: &[u8], language: Option<&str>) -> Result<String, String> {
        Ok(format!("local:{}", language.unwrap_or("auto")))
    }
}

fn lookup(pairs: &[(&str, &str)]) -> Lookup {
    let map: HashMap<String, String> = pairs
        .iter()
        .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
        .collect();
    Box::new(move |k| map.get(k).cloned())
}

#[test]
fn with_nothing_picked_whisper_hears() {
    let asr = CallAsr::with_env(Some(Arc::new(Local)), lookup(&[]));
    assert_eq!(asr.transcribe(b"wav", Some("en")).unwrap(), "local:en");
}

#[test]
fn a_hosted_listener_without_a_key_falls_back_and_says_why() {
    let asr = CallAsr::with_env(
        Some(Arc::new(Local)),
        lookup(&[("REGENT_CALL_ASR", "groq")]),
    );
    assert_eq!(asr.transcribe(b"wav", None).unwrap(), "local:auto");
    let why = asr.ring.last_failure.lock().unwrap().clone();
    assert!(
        why.contains("no Groq Whisper key yet (GROQ_API_KEY)"),
        "{why}"
    );
}

/// Owner, 2026-10-20: a listener or key that isn't available switches to the
/// next; Whisper is the last resort, unless Whisper is the choice.
#[test]
fn the_chosen_listener_then_every_hosted_one_with_a_key_then_whisper() {
    let ids = |hosted: &[Hosted]| hosted.iter().map(|h| h.provider.id).collect::<Vec<_>>();
    let (local_first, chain, unusable) = plan(&lookup(&[
        ("REGENT_CALL_ASR", "deepgram"),
        ("DEEPGRAM_API_KEY", "d"),
        ("GROQ_API_KEY", "g"),
        ("OPENAI_API_KEY", "o"),
    ]));
    assert!(!local_first && unusable.is_none());
    assert_eq!(ids(&chain), ["deepgram", "groq", "openai"]);
    assert_eq!(chain[1].model, "whisper-large-v3-turbo");

    let (local_first, chain, unusable) = plan(&lookup(&[
        ("REGENT_CALL_ASR", "groq"),
        ("OPENAI_API_KEY", "o"),
    ]));
    assert!(!local_first);
    assert_eq!(ids(&chain), ["openai"], "no Groq key: OpenAI stands in");
    assert!(unusable.unwrap().contains("no Groq Whisper key yet"));

    let (local_first, chain, _) = plan(&lookup(&[("GROQ_API_KEY", "g")]));
    assert!(local_first, "Whisper chosen: it hears first");
    assert_eq!(ids(&chain), ["groq"]);
}

#[test]
fn the_listening_key_follows_its_own_slot_setting() {
    let env = lookup(&[
        ("REGENT_CALL_ASR", "deepgram"),
        ("DEEPGRAM_API_KEY", "a"),
        ("DEEPGRAM_API_KEY_2", "b"),
        ("REGENT_CALL_ASR_KEY", "2"),
        // The voice's choice doesn't move the listening key.
        ("REGENT_CALL_TTS_KEY", "1"),
    ]);
    let h = hosted(&env).unwrap().unwrap();
    assert_eq!(h.model, "nova-3");
    let order: Vec<u8> = h.keys.order.iter().map(|(s, _)| *s).collect();
    assert_eq!(order, [2, 1]);
}

#[test]
fn previews_never_run_a_hosted_fallback() {
    let asr = CallAsr::with_env(
        Some(Arc::new(Local)),
        lookup(&[("REGENT_CALL_ASR", "groq")]),
    );
    assert!(asr.local_preview().is_none());
    let whisper = CallAsr::with_env(Some(Arc::new(Local)), lookup(&[]));
    let (engine, _) = whisper.local_preview().unwrap();
    assert_eq!(engine.transcribe(b"wav", None).unwrap(), "local:auto");
}

#[test]
fn an_offline_nvidia_call_can_use_only_the_matching_local_preview() {
    let asr = CallAsr::with_env(
        Some(Arc::new(Local)),
        lookup(&[("REGENT_CALL_ASR", "nvidia")]),
    );
    let (engine, _) = asr.local_preview().unwrap();
    assert_eq!(engine.transcribe(b"wav", None).unwrap(), "local:auto");
    assert_eq!(
        asr.transcribe_call(b"wav", None, &mut || Some("prepared".into()))
            .unwrap(),
        "prepared"
    );
}

#[test]
fn healthy_local_recognition_avoids_backup_keys() {
    let asr = CallAsr::with_env(
        Some(Arc::new(Local)),
        Box::new(|name| {
            assert!(!name.contains("API_KEY"), "looked up a backup key: {name}");
            None
        }),
    );
    assert_eq!(asr.transcribe(b"speech", Some("en")).unwrap(), "local:en");
}
