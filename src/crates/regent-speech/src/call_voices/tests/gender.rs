//! A voice's gender, read off what its provider says of it.
use super::*;
use serde_json::json;

#[test]
fn a_voices_gender_comes_from_its_own_details() {
    // Cartesia's Archie, as GET /voices/{id} answered (2026-10-20).
    let archie = json!({"name": "Archie", "gender": "masculine", "language": "en"});
    assert_eq!(parse_gender("cartesia", &archie), Some(Gender::Male));
    let eleven = json!({"labels": {"gender": "female", "accent": "british"}});
    assert_eq!(parse_gender("elevenlabs", &eleven), Some(Gender::Female));
    assert_eq!(
        parse_gender("cartesia", &json!({"gender": "neutral"})),
        None
    );
    assert_eq!(parse_gender("cartesia", &json!({})), None);
}

#[test]
fn a_voice_its_provider_says_nothing_of_is_known_by_name() {
    for (provider, voice, gender) in [
        ("openai", "cedar", Some(Gender::Male)),
        ("openai", "marin", Some(Gender::Female)),
        (
            "nvidia",
            "Magpie-Multilingual.EN-US.Jason",
            Some(Gender::Male),
        ),
        (
            "nvidia",
            "Magpie-Multilingual.EN-US.Aria.Happy",
            Some(Gender::Female),
        ),
        ("nvidia", "Magpie-Multilingual.EN-US.Someone", None),
        ("deepgram", "aura-2-orion-en", Some(Gender::Male)),
        ("deepgram", "aura-2-thalia-en", Some(Gender::Female)),
        ("deepgram", "aura-2-someone-es", None),
        ("fish", "54a5170264694bfc8e9ad98df7bd89c3", None),
    ] {
        assert_eq!(named_gender(provider, voice), gender, "{provider} {voice}");
    }
    // The stand-ins are listed as [a woman's, a man's].
    for (id, [woman, man]) in CALL_VOICES
        .iter()
        .filter(|p| p.stands_in)
        .filter_map(|p| Some((p.id, p.stock_voices?)))
    {
        assert_eq!(named_gender(id, woman), Some(Gender::Female), "{woman}");
        assert_eq!(named_gender(id, man), Some(Gender::Male), "{man}");
    }
}

#[test]
fn kokoros_men_are_its_am_and_bm_speakers() {
    for (speaker, gender) in [
        ("9", Gender::Male),
        ("5", Gender::Male),
        ("0", Gender::Female),
        ("7", Gender::Female),
    ] {
        assert_eq!(kokoro_gender(Some(speaker)), gender, "{speaker}");
    }
    // None picked: a man's, the same one that speaks.
    assert_eq!(kokoro_speaker(None), DEFAULT_KOKORO_SPEAKER);
    assert_eq!(kokoro_gender(None), Gender::Male);
    assert_eq!(kokoro_gender(Some("")), Gender::Male);
}

#[test]
fn only_a_safe_voice_id_is_looked_up_and_only_where_it_can_be() {
    let req = voice_info_request("cartesia", "k", "ef191366-f52f-447a-a398-ed8c0f2943a1").unwrap();
    assert_eq!(
        req.url,
        "https://api.cartesia.ai/voices/ef191366-f52f-447a-a398-ed8c0f2943a1"
    );
    assert!(req.headers.iter().any(|(n, _)| *n == "cartesia-version"));
    assert!(voice_info_request("cartesia", "k", "../v1/me").is_none());
    assert!(voice_info_request("nvidia", "k", "Magpie-Multilingual.EN-US.Aria").is_none());
}

#[test]
fn a_face_gets_a_voice_like_it() {
    for gender in [Gender::Female, Gender::Male] {
        let speaker = kokoro_like(gender).to_string();
        assert_eq!(kokoro_gender(Some(&speaker)), gender);
    }
    let voice = |id: &str, detail: &str| VoiceInfo {
        id: id.into(),
        name: String::new(),
        detail: detail.into(),
    };
    let list = [
        voice("a", "american · female · young"),
        voice("b", "british · Male"),
    ];
    assert_eq!(
        like("elevenlabs", &list, Gender::Male).as_deref(),
        Some("b")
    );
    assert_eq!(
        like("elevenlabs", &list, Gender::Female).as_deref(),
        Some("a")
    );
    assert_eq!(like("fish", &[voice("c", "calm")], Gender::Male), None);
}
