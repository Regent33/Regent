use super::*;
use std::io::Cursor;
use std::sync::{Arc, Mutex};

const PIECE: &str = "data: {\"type\":\"chunk\",\"data\":\"AQD//w==\"}\r\n\r\n";

#[test]
fn packets_handle_fragmentation_and_do_not_repeat_the_first_chunk() {
    let raw = format!(": ping\n\n{PIECE}{PIECE}data: {{\"type\":\"done\",\"done\":true}}\n\n");
    let input = BufReader::with_capacity(3, Cursor::new(raw));
    let CallAudio::Stream(mut parts) = open(input).unwrap() else {
        panic!()
    };
    for _ in 0..2 {
        let p = parts.next().unwrap().unwrap();
        assert_eq!(p.samples, [1, -1]);
        assert_eq!(p.sample_rate, 24000);
    }
    assert!(parts.next().is_none());
}

#[test]
fn errors_before_first_audio_allow_fallback_and_later_errors_end_without_replaying() {
    for bad in [
        "data: {\"type\":\"error\",\"message\":\"fixture-secret\"}\n\n",
        "data: {\"type\":\"done\"}\n\n",
        "data: {\"type\":\"chunk\",\"data\":\"AQ==\"}\n\n",
        "data: not-json\n\n",
        "",
    ] {
        let err = open(Cursor::new(bad)).err().unwrap();
        assert!(!err.contains("fixture-secret"));
    }
    let CallAudio::Stream(mut parts) = open(Cursor::new(PIECE)).unwrap() else {
        panic!()
    };
    assert!(parts.next().unwrap().is_ok());
    assert!(parts.next().unwrap().is_err());
    assert!(parts.next().is_none());
}

#[test]
fn live_calls_use_the_fixed_sse_host_and_raw_mono_format() {
    let r = stream_request("cartesia", "fixture", "v1", "sonic-3.6", "Hello.").unwrap();
    assert_eq!(r.url, "https://api.cartesia.ai/tts/sse");
    assert!(!r.url.contains("fixture"));
    let body = r.body.unwrap();
    assert_eq!(body["voice"], "v1");
    assert_eq!(body["output_format"]["encoding"], "pcm_s16le");
    assert_eq!(body["output_format"]["sample_rate"], 24000);
    assert_eq!(body["output_format"]["container"], "raw");
    assert!(stream_request("cartesia", "fixture", "../v1", "sonic-3.6", "Hi").is_err());
}

/// The voice on this computer costs memory a hosted one may never need.
#[test]
fn after_a_rest_kokoro_comes_back_unless_a_hosted_voice_can_speak() {
    #[derive(Default)]
    struct Kokoro(Mutex<Vec<&'static str>>);
    impl TtsEngine for Kokoro {
        fn synthesize(&self, _: &str) -> Result<AudioBuffer, String> {
            Err("not asked".into())
        }
        fn unload(&self) {
            self.0.lock().unwrap().push("away");
        }
        fn wake(&self) {
            self.0.lock().unwrap().push("back");
        }
    }
    for (picked, key, what) in [
        ("kokoro", None, &["away", "back"][..]),
        ("cartesia", Some("made-up"), &["away"]),
        ("cartesia", None, &["away", "back"]),
    ] {
        let kokoro = Arc::new(Kokoro::default());
        let saved = move |name: &str| match name {
            "REGENT_CALL_TTS" => Some(picked.to_owned()),
            "REGENT_CALL_TTS_VOICE" => Some("made-up".to_owned()),
            "CARTESIA_API_KEY" => key.map(str::to_owned),
            _ => None,
        };
        let router = CallTts::with_env(Some(kokoro.clone()), Box::new(saved));
        router.unload();
        router.wake();
        assert_eq!(*kokoro.0.lock().unwrap(), what, "{picked} {key:?}");
    }
}
