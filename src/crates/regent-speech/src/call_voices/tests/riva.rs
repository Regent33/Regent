//! The hand-written Riva messages match the proto's wire format.
use super::*;

#[test]
fn a_synthesize_request_encodes_with_the_proto_field_numbers() {
    let req = SynthesizeSpeechRequest {
        text: "Hi".into(),
        language_code: "en-US".into(),
        encoding: LINEAR_PCM,
        sample_rate_hz: 24_000,
        voice_name: "V".into(),
    };
    let bytes = req.encode_to_vec();
    // field 1 (len): "Hi"; field 2 (len): "en-US"; field 3 (varint): 1;
    // field 4 (varint): 24000; field 5 (len): "V".
    let expected = [
        &[0x0a, 2, b'H', b'i'][..],
        &[0x12, 5, b'e', b'n', b'-', b'U', b'S'],
        &[0x18, 1],
        &[0x20, 0xc0, 0xbb, 0x01],
        &[0x2a, 1, b'V'],
    ]
    .concat();
    assert_eq!(bytes, expected);
}

#[test]
fn voices_come_from_each_models_subvoices() {
    let reply = RivaSynthesisConfigResponse {
        model_config: vec![ModelConfig {
            model_name: "magpie".into(),
            parameters: HashMap::from([
                ("voice_name".into(), "Magpie-Multilingual.EN-US".into()),
                ("language_code".into(), "en-US".into()),
                ("subvoices".into(), "Aria:0,Mia:1,Bad/../x:2".into()),
            ]),
        }],
    };
    let ids: Vec<String> = config_voices(&reply).into_iter().map(|v| v.id).collect();
    assert_eq!(
        ids,
        [
            "Magpie-Multilingual.EN-US.Aria",
            "Magpie-Multilingual.EN-US.Mia"
        ]
    );
}

#[test]
fn the_language_comes_from_the_voice_name() {
    assert_eq!(language("Magpie-Multilingual.ES-US.Diego"), "es-US");
    assert_eq!(language("Magpie-Multilingual.EN-US.Aria"), "en-US");
    assert_eq!(language("odd"), "en-US");
}

#[test]
fn a_bad_key_reads_like_any_provider_and_switches_keys() {
    assert_eq!(as_http(tonic::Code::Unauthenticated), 401);
    assert_eq!(as_http(tonic::Code::ResourceExhausted), 429);
    assert_eq!(as_http(tonic::Code::Unavailable), 503);
}

/// Live, on a real key (`REGENT_TEST_NVIDIA_KEY`): Magpie speaks a sentence
/// and Parakeet hears it back. Proves the recognition messages, function id
/// and WAV handling against NVIDIA itself. `cargo test -p regent-speech
/// --features riva -- --ignored nvidia_round_trip`.
#[tokio::test]
#[ignore = "reaches NVIDIA on a real key"]
async fn nvidia_round_trip_speaks_then_hears() {
    let key = std::env::var("REGENT_TEST_NVIDIA_KEY").expect("REGENT_TEST_NVIDIA_KEY");
    let ch = channel().unwrap();
    let pcm = speak(
        &ch,
        &key,
        "Magpie-Multilingual.EN-US.Jason",
        "Please open the calendar for Friday.",
    )
    .await
    .unwrap();
    let mut wav = b"RIFF".to_vec();
    wav.extend_from_slice(&(36 + pcm.len() as u32).to_le_bytes());
    wav.extend_from_slice(b"WAVEfmt \x10\0\0\0\x01\0\x01\0");
    wav.extend_from_slice(&CALL_SAMPLE_RATE.to_le_bytes());
    wav.extend_from_slice(&(CALL_SAMPLE_RATE * 2).to_le_bytes());
    wav.extend_from_slice(b"\x02\0\x10\0data");
    wav.extend_from_slice(&(pcm.len() as u32).to_le_bytes());
    wav.extend_from_slice(&pcm);
    let started = std::time::Instant::now();
    let heard = crate::call_voices::riva_listen::recognize(&ch, &key, &wav)
        .await
        .unwrap();
    println!("heard {heard:?} in {} ms", started.elapsed().as_millis());
    let lower = heard.to_lowercase();
    assert!(
        lower.contains("calendar") && lower.contains("friday"),
        "{heard}"
    );
}

/// Live, and free: a made-up key is refused before anything is spoken, which
/// proves TLS, HTTP/2 and the gRPC framing reach NVIDIA. Run with
/// `cargo test -p regent-speech --features riva -- --ignored nvidia_live`.
#[tokio::test]
#[ignore = "reaches NVIDIA"]
async fn nvidia_live_refuses_a_made_up_key() {
    let (why, status) = voices(&channel().unwrap(), "nvapi-not-a-real-key")
        .await
        .unwrap_err();
    assert!(matches!(status, 401 | 403), "{status}: {why}");
    assert!(why.starts_with("NVIDIA refused the key"), "{why}");
}
