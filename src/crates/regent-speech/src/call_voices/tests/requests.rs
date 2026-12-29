//! The hosted voices' requests, voice lists and replies.
use super::*;
use serde_json::json;

#[test]
fn kokoro_is_local_and_the_hosted_two_name_their_keys() {
    assert_eq!(call_voice(" Kokoro ").map(|p| p.key_var), Some(None));
    assert_eq!(
        call_voice("elevenlabs").and_then(|p| p.key_var),
        Some("ELEVENLABS_API_KEY")
    );
    assert_eq!(
        call_voice("cartesia").map(|p| p.models[0]),
        Some("sonic-3.6")
    );
    assert!(call_voice("playht").is_none());
}

#[test]
fn ids_that_could_change_the_url_are_refused() {
    assert!(valid_id("21m00Tcm4TlvDq8ikWAM"));
    assert!(valid_id("a0e99841-438c-4a64-b679-ae501e7d6091"));
    assert!(!valid_id("../v1/user"));
    assert!(!valid_id("abc?x=1"));
    assert!(!valid_id(""));
    assert!(speak_request("elevenlabs", "k", "a/b", "m", "hi").is_err());
}

#[test]
fn elevenlabs_is_asked_for_raw_pcm_with_its_own_header() {
    let r = speak_request(
        "elevenlabs",
        "sk_1",
        "voice1",
        "eleven_flash_v2_5",
        "Hello.",
    )
    .unwrap();
    assert_eq!(
        r.url,
        "https://api.elevenlabs.io/v1/text-to-speech/voice1?output_format=pcm_24000"
    );
    assert!(r.headers.contains(&("xi-api-key", "sk_1".to_owned())));
    assert_eq!(r.body.unwrap()["model_id"], "eleven_flash_v2_5");
}

#[test]
fn cartesia_is_asked_for_raw_pcm_with_bearer_and_version() {
    let r = speak_request("cartesia", "sk_car_1", "v1", "sonic-3.6", "Hello.").unwrap();
    assert_eq!(r.url, "https://api.cartesia.ai/tts/bytes");
    assert!(
        r.headers
            .contains(&("authorization", "Bearer sk_car_1".to_owned()))
    );
    assert!(
        r.headers
            .contains(&("cartesia-version", CARTESIA_VERSION.to_owned()))
    );
    let body = r.body.unwrap();
    assert_eq!(body["voice"]["id"], "v1");
    assert_eq!(body["output_format"]["encoding"], "pcm_s16le");
    assert_eq!(body["output_format"]["sample_rate"], 24_000);
}

#[test]
fn voice_lists_read_from_either_shape() {
    let eleven = json!({"voices": [
        {"voice_id": "abc", "name": "Rachel", "category": "premade",
         "labels": {"accent": "american", "gender": "female"}},
        {"voice_id": "../bad", "name": "Nope"}
    ]});
    let v = parse_voices("elevenlabs", &eleven);
    assert_eq!(v.len(), 1, "an unsafe id is left out");
    assert_eq!(v[0].detail, "American · female · until 31 Dec");
    let cartesia = json!({"data": [{"id": "c1", "name": "Katie", "gender": "feminine",
                                    "language": "en", "description": "Friendly"}]});
    let c = parse_voices("cartesia", &cartesia);
    assert_eq!(c[0].name, "Katie");
    assert_eq!(c[0].detail, "feminine · en · Friendly");
}

#[test]
fn a_refusal_says_why_and_never_repeats_the_key() {
    let body = r#"{"detail": {"message": "Invalid API key sk_secret"}}"#;
    let msg = refusal("ElevenLabs", 401, body, "sk_secret");
    assert_eq!(
        msg,
        "ElevenLabs refused the key (HTTP 401): Invalid API key …"
    );
    assert_eq!(
        refusal("Cartesia", 429, "", "k"),
        "Cartesia is limiting requests (HTTP 429)"
    );
}

/// It was called "out of credit", with credit left (2026-12-28).
#[test]
fn a_voice_for_paying_customers_is_not_an_empty_account() {
    let body = r#"{"detail": {"message": "Free users cannot use library voices via the API. Please upgrade your subscription to use this voice."}}"#;
    let said = refusal("ElevenLabs", 402, body, "k");
    assert!(
        said.starts_with("ElevenLabs keeps this voice for its paid plans (HTTP 402): Free users"),
        "{said}"
    );
    let empty = r#"{"detail": {"message": "You have no credits left."}}"#;
    assert!(refusal("ElevenLabs", 402, empty, "k").contains("out of credit"));
}

#[test]
fn raw_pcm_reads_as_little_endian_samples() {
    assert_eq!(
        pcm16le(&[0x01, 0x00, 0xff, 0x7f, 0x00, 0x80, 0x09]),
        [1, 32767, -32768]
    );
}

#[test]
fn fish_deepgram_and_openai_are_asked_for_raw_24k_pcm() {
    let fish = speak_request("fish", "fk", "abc123", "s2.1-pro", "Hi.").unwrap();
    assert_eq!(fish.url, "https://api.fish.audio/v1/tts");
    assert!(fish.headers.contains(&("model", "s2.1-pro".to_owned())));
    assert!(
        fish.headers
            .contains(&("authorization", "Bearer fk".to_owned()))
    );
    let body = fish.body.unwrap();
    assert_eq!(body["reference_id"], "abc123");
    assert_eq!(body["format"], "pcm");
    assert_eq!(body["sample_rate"], 24_000);

    let dg = speak_request("deepgram", "dk", "aura-2-thalia-en", "aura-2", "Hi.").unwrap();
    assert_eq!(
        dg.url,
        "https://api.deepgram.com/v1/speak?model=aura-2-thalia-en&encoding=linear16&sample_rate=24000&container=none"
    );
    assert!(
        dg.headers
            .contains(&("authorization", "Token dk".to_owned()))
    );

    let oa = speak_request("openai", "ok", "marin", "gpt-4o-mini-tts", "Hi.").unwrap();
    assert_eq!(oa.url, "https://api.openai.com/v1/audio/speech");
    assert_eq!(oa.body.unwrap()["response_format"], "pcm");
    assert!(
        speak_request("nvidia", "k", "v", "m", "Hi.").is_err(),
        "NVIDIA speaks gRPC"
    );
}

#[test]
fn a_call_asks_for_the_sound_while_it_is_made() {
    let asked = |id, voice, model| stream_request(id, "k", voice, model, "Hi.").unwrap();
    let eleven = asked("elevenlabs", "v1", "eleven_flash_v2_5");
    assert_eq!(
        eleven.url,
        "https://api.elevenlabs.io/v1/text-to-speech/v1/stream?output_format=pcm_24000"
    );
    let cartesia = asked("cartesia", "v1", "sonic-3.6");
    assert_eq!(cartesia.url, "https://api.cartesia.ai/tts/sse");
    // These send any reply as it is made.
    for id in ["fish", "deepgram", "openai"] {
        let whole = speak_request(id, "k", "v1", "m", "Hi.").unwrap();
        assert_eq!(asked(id, "v1", "m"), whole);
    }
}

/// The connection opened early goes where the key will go, and nowhere else.
#[test]
fn a_providers_home_is_the_host_its_requests_go_to() {
    for p in CALL_VOICES.iter().filter(|p| p.key_var.is_some()) {
        let asked = speak_request(p.id, "k", "v1", "m", "Hi.").ok();
        assert_eq!(asked.is_some(), home(p.id).is_some(), "{}", p.id);
        assert!(asked.is_none_or(|r| r.url.starts_with(home(p.id).unwrap())));
    }
    for p in CALL_LISTENERS.iter().filter(|p| p.key_var.is_some()) {
        let asked = listen_request(p.id, "k", "m", None).ok();
        assert_eq!(asked.is_some(), home(p.id).is_some(), "{}", p.id);
        assert!(asked.is_none_or(|r| r.url.starts_with(home(p.id).unwrap())));
    }
}

#[test]
fn fish_lists_your_voices_then_popular_ones_and_openai_needs_no_request() {
    let fish = list_requests("fish", "k").unwrap();
    assert_eq!(fish.len(), 2);
    assert!(fish[0].url.contains("self=true"));
    assert!(list_requests("openai", "k").unwrap().is_empty());
    assert_eq!(fixed_voices("openai")[0].id, "marin");
    assert!(fixed_voices("fish").is_empty());
}

#[test]
fn fish_and_deepgram_voice_lists_read_from_their_shapes() {
    let fish = json!({"items": [{"_id": "f1", "title": "Narrator", "languages": ["en", "zh"],
                                 "visibility": "private"}]});
    let f = parse_voices("fish", &fish);
    assert_eq!((f[0].id.as_str(), f[0].name.as_str()), ("f1", "Narrator"));
    assert_eq!(f[0].detail, "en/zh · private");
    let dg = json!({"stt": [], "tts": [{"name": "thalia", "canonical_name": "aura-2-thalia-en",
                                        "languages": ["en"], "metadata": {"accent": "American"}}]});
    let d = parse_voices("deepgram", &dg);
    assert_eq!(d[0].id, "aura-2-thalia-en");
    assert_eq!(d[0].detail, "American · en");
}

#[test]
fn a_wav_wrapped_reply_still_reads_as_samples() {
    let mut wav = b"RIFF\x24\0\0\0WAVEfmt ".to_vec();
    wav.extend_from_slice(&[0; 20]);
    wav.extend_from_slice(b"data\x04\0\0\0");
    wav.extend_from_slice(&[0x01, 0x00, 0xff, 0x7f]);
    assert_eq!(pcm16le(&wav), [1, 32767]);
}
