//! Which voice a call speaks with, without the network: nothing picked or a
//! hosted voice that can't be used speaks with Kokoro; a ready one is used.
use super::*;
use std::collections::HashMap;

/// Kokoro, as far as these tests care: one sample at 16 kHz.
pub(super) struct Local;

impl TtsEngine for Local {
    fn synthesize(&self, _text: &str) -> Result<AudioBuffer, String> {
        Ok(AudioBuffer::new(vec![7], 16_000, 1))
    }
    fn cache_key(&self) -> String {
        "kokoro:0:1.000".to_owned()
    }
}

fn tts(pairs: &[(&str, &str)]) -> CallTts {
    CallTts::with_env(Some(Arc::new(Local)), lookup(pairs))
}

#[test]
fn with_nothing_picked_kokoro_speaks() {
    let t = tts(&[]);
    assert_eq!(t.synthesize("hi").unwrap().sample_rate, 16_000);
    assert_eq!(t.cache_key(), "kokoro:0:1.000");
}

#[test]
fn a_hosted_voice_without_its_key_or_voice_falls_back_to_kokoro() {
    let no_key = tts(&[
        ("REGENT_CALL_TTS", "elevenlabs"),
        ("REGENT_CALL_TTS_VOICE", "v1"),
    ]);
    assert_eq!(no_key.synthesize("hi").unwrap().sample_rate, 16_000);
    assert!(
        no_key
            .ring
            .last_failure
            .lock()
            .unwrap()
            .contains("no ElevenLabs key yet")
    );

    let no_voice = tts(&[("REGENT_CALL_TTS", "fish"), ("FISH_API_KEY", "k")]);
    assert_eq!(no_voice.synthesize("hi").unwrap().sample_rate, 16_000);
    assert!(
        no_voice
            .ring
            .last_failure
            .lock()
            .unwrap()
            .contains("no Fish Audio voice picked")
    );
}

#[test]
fn an_unsafe_voice_id_never_reaches_the_network() {
    let t = tts(&[
        ("REGENT_CALL_TTS", "elevenlabs"),
        ("ELEVENLABS_API_KEY", "k"),
        ("REGENT_CALL_TTS_VOICE", "../v1/user"),
    ]);
    assert_eq!(t.synthesize("hi").unwrap().sample_rate, 16_000);
    assert!(
        t.ring
            .last_failure
            .lock()
            .unwrap()
            .contains("isn't a voice id")
    );
}

#[test]
fn a_ready_hosted_voice_names_its_own_cache_and_defaults_its_model() {
    let t = tts(&[
        ("REGENT_CALL_TTS", "cartesia"),
        ("CARTESIA_API_KEY", "k"),
        ("REGENT_CALL_TTS_VOICE", "v1"),
    ]);
    assert_eq!(t.cache_key(), "cartesia:v1:sonic-3.6");
    let selected = plan(&t.env, |_| panic!("no stand-in needs voice metadata"));
    assert_eq!(order(&selected), ["cartesia"]);
}

pub(super) fn lookup(pairs: &[(&str, &str)]) -> Lookup {
    let map: HashMap<String, String> = pairs
        .iter()
        .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
        .collect();
    Box::new(move |k| map.get(k).cloned())
}

fn order(plan: &Plan) -> Vec<&'static str> {
    plan.hosted.iter().map(|h| h.provider.id).collect()
}

/// Owner, 2026-10-20: when a provider or key isn't available, switch; local
/// is the last resort, unless local is the choice.
#[test]
fn the_chosen_voice_then_every_hosted_one_with_a_key_then_kokoro() {
    let plan = plan_of(&[
        ("REGENT_CALL_TTS", "cartesia"),
        ("REGENT_CALL_TTS_VOICE", "v1"),
        ("CARTESIA_API_KEY", "c"),
        ("NVIDIA_API_KEY", "n1"),
        ("NVIDIA_API_KEY_2", "n2"),
        ("OPENAI_API_KEY", "o"),
        ("ELEVENLABS_API_KEY", "e"), // its voices are the account's own
    ]);
    assert!(!plan.local_first, "Kokoro only after them all");
    assert_eq!(order(&plan), ["cartesia", "openai", "nvidia"]);
    let nvidia = &plan.hosted[2];
    assert_eq!(nvidia.voice, "Magpie-Multilingual.EN-US.Aria");
    assert_eq!(
        nvidia
            .keys
            .order
            .iter()
            .map(|(s, _)| *s)
            .collect::<Vec<_>>(),
        [1, 2]
    );

    let broken = plan_of(&[("REGENT_CALL_TTS", "cartesia"), ("NVIDIA_API_KEY", "n")]);
    assert_eq!(
        order(&broken),
        ["nvidia"],
        "no Cartesia key: NVIDIA stands in"
    );
    assert!(broken.unusable.unwrap().contains("no Cartesia key yet"));
    assert!(!broken.local_first);
}

/// Owner, 2026-10-20: NVIDIA chosen in Settings without a voice picked was
/// passed over ("Nvidia voice don't work"). It speaks with its stock voice,
/// a man's for a man's Kokoro voice.
#[test]
fn a_provider_chosen_with_no_voice_picked_speaks_with_its_stock_voice() {
    let env = lookup(&[
        ("REGENT_CALL_TTS", "nvidia"),
        ("REGENT_CALL_TTS_VOICE", ""),
        ("NVIDIA_API_KEY", "n"),
        ("REGENT_KOKORO_SPEAKER", "9"),
    ]);
    let h = hosted(&env).unwrap().unwrap();
    assert_eq!(h.voice, "Magpie-Multilingual.EN-US.Jason");
    // Fish has no stock voice: still asks for one to be picked.
    let fish = lookup(&[("REGENT_CALL_TTS", "fish"), ("FISH_API_KEY", "f")]);
    let why = hosted(&fish).err().unwrap_or_default(); // Hosted holds keys: no Debug
    assert!(why.contains("no Fish Audio voice picked"), "{why}");
}

/// A plan for a woman's voice chosen (no network: the gender is given).
fn plan_of(pairs: &[(&str, &str)]) -> Plan {
    plan(&lookup(pairs), |_| Gender::Female)
}

/// Owner, 2026-10-20: Archie (Cartesia, a British man) was out of credit and
/// Aria, a woman's voice, spoke instead. A stand-in sounds like the choice.
#[test]
fn a_stand_in_speaks_with_a_voice_like_the_one_chosen() {
    let env = lookup(&[
        ("REGENT_CALL_TTS", "cartesia"),
        ("REGENT_CALL_TTS_VOICE", "archie"),
        ("CARTESIA_API_KEY", "c"),
        ("NVIDIA_API_KEY", "n"),
        ("OPENAI_API_KEY", "o"),
    ]);
    let mut asked = None;
    let plan = plan(&env, |chosen| {
        asked = chosen.map(|h| h.voice.clone());
        Gender::Male
    });
    assert_eq!(
        asked.as_deref(),
        Some("archie"),
        "the chosen voice is asked about"
    );
    let voices: Vec<&str> = plan.hosted[1..].iter().map(|h| h.voice.as_str()).collect();
    assert_eq!(voices, ["onyx", "Magpie-Multilingual.EN-US.Jason"]);
}

/// With no hosted voice chosen, the Kokoro speaker picked says which: 1 is
/// af_bella, a woman's voice.
#[test]
fn kokoro_chosen_lends_its_speakers_gender_to_a_stand_in() {
    let t = tts(&[("REGENT_KOKORO_SPEAKER", "1")]);
    assert_eq!(t.gender(None), Gender::Female);
    assert_eq!(tts(&[]).gender(None), Gender::Male, "the default");
}

#[test]
fn kokoro_chosen_speaks_first_and_hosted_voices_stand_in_for_it() {
    for choice in [None, Some("kokoro")] {
        let mut pairs = vec![("NVIDIA_API_KEY", "n")];
        pairs.extend(choice.map(|c| ("REGENT_CALL_TTS", c)));
        let plan = plan_of(&pairs);
        assert!(plan.local_first);
        assert_eq!(order(&plan), ["nvidia"]);
    }
    assert!(order(&plan_of(&[])).is_empty(), "no keys: Kokoro alone");
}

#[test]
fn a_provider_that_failed_rests_while_another_can_speak() {
    let ring = KeyRing::new("tts");
    let all = || vec!["cartesia", "nvidia"];
    ring.rest("cartesia");
    assert_eq!(ring.awake(all(), |p| p, true), ["nvidia"]);
    ring.rest("nvidia");
    assert!(
        ring.awake(all(), |p| p, true).is_empty(),
        "Kokoro is after them"
    );
    assert_eq!(
        ring.awake(all(), |p| p, false),
        all(),
        "nothing after: try them anyway"
    );
    ring.wake("cartesia");
    assert_eq!(ring.awake(all(), |p| p, true), ["cartesia"]);
}

#[test]
fn the_chosen_key_goes_first_then_the_others_unless_switching_is_off() {
    let order = |extra: &[(&str, &str)]| {
        let mut pairs = vec![
            ("REGENT_CALL_TTS", "fish"),
            ("REGENT_CALL_TTS_VOICE", "v1"),
            ("FISH_API_KEY", "one"),
            ("FISH_API_KEY_3", "three"),
        ];
        pairs.extend_from_slice(extra);
        let h = hosted(&lookup(&pairs)).unwrap().unwrap();
        h.keys
            .order
            .into_iter()
            .map(|(slot, _)| slot)
            .collect::<Vec<_>>()
    };
    assert_eq!(order(&[]), [1, 3]);
    assert_eq!(order(&[("REGENT_CALL_TTS_KEY", "3")]), [3, 1]);
    let off = ("REGENT_CALL_TTS_KEY_SWITCH", "off");
    assert_eq!(order(&[("REGENT_CALL_TTS_KEY", "3"), off]), [3]);
    // Slot 2 is empty: the first key there is speaks.
    assert_eq!(order(&[("REGENT_CALL_TTS_KEY", "2"), off]), [1]);
}
#[path = "call_tts/latency_tests.rs"]
mod latency_tests;
