//! Hosted listening: each provider's request, and where its transcript is.
use super::*;
use serde_json::json;

fn fields(r: &ListenRequest) -> Vec<(&'static str, String)> {
    match &r.body {
        ListenBody::Form { fields, .. } => fields.clone(),
        ListenBody::Raw => Vec::new(),
    }
}

#[test]
fn whisper_is_local_and_the_hosted_ones_name_their_keys() {
    assert_eq!(call_listener("Whisper").map(|p| p.key_var), Some(None));
    assert_eq!(
        call_listener("groq").and_then(|p| p.key_var),
        Some("GROQ_API_KEY")
    );
    // NVIDIA hears over gRPC (riva_listen), never an HTTP request.
    let nvidia = call_listener("nvidia").unwrap();
    assert_eq!(nvidia.key_var, Some("NVIDIA_API_KEY"));
    assert!(listen_request("nvidia", "k", nvidia.models[0], None).is_err());
}

#[test]
fn groq_and_openai_take_a_form_with_the_language_when_pinned() {
    let r = listen_request("groq", "gk", "whisper-large-v3-turbo", Some("en-US")).unwrap();
    assert_eq!(r.url, "https://api.groq.com/openai/v1/audio/transcriptions");
    assert!(
        r.headers
            .contains(&("authorization", "Bearer gk".to_owned()))
    );
    assert!(fields(&r).contains(&("language", "en".to_owned())));
    let auto = listen_request("openai", "ok", "gpt-4o-transcribe", Some("auto")).unwrap();
    assert!(!fields(&auto).iter().any(|(k, _)| *k == "language"));
}

#[test]
fn openais_newest_listener_takes_a_list_of_languages_and_no_format() {
    let newest = call_listener("openai").unwrap().models[0];
    let r = listen_request("openai", "ok", newest, Some("fil")).unwrap();
    let sent = [
        ("model", newest.to_owned()),
        ("languages[]", "fil".to_owned()),
    ];
    assert_eq!(fields(&r), sent);
    let said = json!({"text": " Hi. ", "languages": [{"code": "en"}]});
    assert_eq!(parse_transcript("openai", &said).as_deref(), Some("Hi."));
}

#[test]
fn deepgram_takes_the_raw_wav_and_detects_the_language_unless_pinned() {
    let r = listen_request("deepgram", "dk", "nova-3", None).unwrap();
    assert_eq!(r.body, ListenBody::Raw);
    assert_eq!(
        r.url,
        "https://api.deepgram.com/v1/listen?model=nova-3&smart_format=true&detect_language=true"
    );
    assert!(
        r.headers
            .contains(&("authorization", "Token dk".to_owned()))
    );
    let pinned = listen_request("deepgram", "dk", "nova-3", Some("tl")).unwrap();
    assert!(pinned.url.ends_with("&language=tl"));
}

#[test]
fn fish_elevenlabs_and_cartesia_use_their_own_fields_and_headers() {
    let fish = listen_request("fish", "fk", "transcribe-1-pro", None).unwrap();
    assert!(
        fish.headers
            .contains(&("model", "transcribe-1-pro".to_owned()))
    );
    assert!(matches!(
        fish.body,
        ListenBody::Form {
            file_field: "audio",
            ..
        }
    ));
    let eleven = listen_request("elevenlabs", "ek", "scribe_v2", Some("en")).unwrap();
    assert!(fields(&eleven).contains(&("language_code", "en".to_owned())));
    let cartesia = listen_request("cartesia", "ck", "ink-whisper", None).unwrap();
    assert!(
        cartesia
            .headers
            .contains(&("cartesia-version", CARTESIA_VERSION.to_owned()))
    );
}

#[test]
fn a_hint_that_could_change_the_url_is_dropped() {
    let r = listen_request("deepgram", "k", "nova-3", Some("en&x=1")).unwrap();
    assert!(r.url.ends_with("detect_language=true"));
    assert!(listen_request("groq", "k", "../m", None).is_err());
}

#[test]
fn transcripts_are_read_from_each_shape() {
    let dg =
        json!({"results": {"channels": [{"alternatives": [{"transcript": " Hello there "}]}]}});
    assert_eq!(
        parse_transcript("deepgram", &dg).as_deref(),
        Some("Hello there")
    );
    assert_eq!(
        parse_transcript("groq", &json!({"text": "Hi."})).as_deref(),
        Some("Hi.")
    );
    assert_eq!(parse_transcript("fish", &json!({})), None);
}
