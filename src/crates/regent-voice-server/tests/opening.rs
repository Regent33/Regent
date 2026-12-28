//! Hears an answer that was made in pieces and checks every word survived the
//! cuts. Needs the local models and an empty `REGENT_HOME`, so no hosted voice
//! is picked: `REGENT_HOME=… REGENT_MODELS_DIR=… PARAKEET_DIR=… cargo test
//! --release -p regent-voice-server --test opening -- --ignored --nocapture`.
#![cfg(feature = "local-onnx")]

use regent_kernel::AudioBuffer;
use regent_voice_server::infra::call_tts::CallTts;
use regent_voice_server::infra::engines::{AsrEngine, CallAudio, TtsEngine};
use regent_voice_server::infra::parakeet::Parakeet;
use regent_voice_server::infra::sherpa::KokoroEngine;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Instant;

const ANSWERS: [&str; 8] = [
    "Paris — it's been France's capital for a very long time, over a thousand years actually.",
    "Yes, the extra day is in February, which gets added every four years.",
    "Cut caffeine after early afternoon — it lingers in your system way longer than you'd think and quietly wrecks deep sleep.",
    "The front door is already locked, and the lights in the kitchen are off.",
    "I would take the earlier train because the later one is usually full.",
    "Honestly, I'd wait: the price drops in May, and it drops again in June, but the June stock is thin.",
    "Red, green, blue, and the other colors are all in the box.",
    "After breakfast, please call the dentist; they open at nine.",
];

fn words(text: &str) -> Vec<String> {
    let text = text.to_lowercase().replace('\'', "");
    text.split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .map(str::to_owned)
        .collect()
}

#[test]
#[ignore = "needs the local speech models"]
fn every_word_survives_the_cuts() {
    let dir = |name| PathBuf::from(std::env::var(name).expect(name));
    let kokoro = KokoroEngine::load(&dir("REGENT_MODELS_DIR").join("kokoro-en-v0_19"));
    let voice = CallTts::new(Some(Arc::new(kokoro.expect("voice"))));
    let ear = Parakeet::load(Path::new(&dir("PARAKEET_DIR"))).expect("parakeet");
    let hear = |samples: Vec<i16>, rate: u32| {
        let step = f64::from(rate) / 16_000.0;
        let len = (samples.len() as f64 / step) as usize;
        let mut pcm: Vec<i16> = (0..len)
            .map(|i| samples[(i as f64 * step) as usize])
            .collect();
        pcm.extend([0; 6_000]);
        let wav = regent_speech::wav::encode(&AudioBuffer::new(pcm, 16_000, 1));
        ear.transcribe(&wav, None).expect("heard")
    };
    voice.synthesize("Warm up, please.").expect("speech");
    let mut wrong = Vec::new();
    for text in ANSWERS {
        let from = Instant::now();
        let whole = voice.synthesize(text).expect("speech");
        let whole_ms = from.elapsed().as_millis();
        let from = Instant::now();
        let CallAudio::Stream(packets) = voice.sentence(text, true).expect("speech") else {
            panic!("not cut: {text}")
        };
        let (mut all, mut first_ms, mut lengths) = (Vec::new(), 0, Vec::new());
        for packet in packets {
            let packet = packet.expect("speech");
            if all.is_empty() {
                first_ms = from.elapsed().as_millis();
            }
            lengths.push(packet.samples.len() as f64 / f64::from(packet.sample_rate));
            all.extend(packet.samples);
        }
        let rate = whole.sample_rate;
        let (pieces, plain) = (hear(all, rate), hear(whole.samples, rate));
        println!("{first_ms} ms instead of {whole_ms} ms, pieces {lengths:.1?}\n  {pieces}");
        // The recognizer writes some words its own way, cut or not.
        if words(&pieces) != words(text) && words(&pieces) != words(&plain) {
            wrong.push(format!("{pieces:?} for {text:?} (whole: {plain:?})"));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}
