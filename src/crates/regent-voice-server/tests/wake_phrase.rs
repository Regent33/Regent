//! What the recognizers on this computer really write for "Hey Regent", and
//! what a check costs. Kokoro speaks the phrases, so no microphone is needed:
//! `REGENT_MODELS_DIR=… cargo test -p regent-voice-server --test wake_phrase
//! -- --ignored --nocapture`. `EARS=whisper` hears with Whisper instead.
//! `WAVS=…` also writes the clips there, for the App's own listening test.
#![cfg(feature = "local-onnx")]

use regent_kernel::AudioBuffer;
use regent_voice_server::domain::wake::{Wake, wake};
use regent_voice_server::infra::engines::{AsrEngine, probe_whisper};
use regent_voice_server::infra::onnx::{Ear, Kokoro};
use regent_voice_server::infra::parakeet::{EnglishFirst, Parakeet};
use regent_voice_server::infra::sherpa::WhisperAsr;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Instant;

const CALLED: [&str; 6] = [
    "Hey Regent.",
    "Hey Regent!",
    "Hey Regent, what time is it?",
    "Hey Regent, open the notes app and write down milk, eggs and bread.",
    "Okay, hey Regent, what is this button?",
    "Hey Regent, what does this page say about the price?",
];
const NOT_CALLED: [&str; 8] = [
    "A regent rules in place of a king.",
    "The Prince Regent was the king's eldest son.",
    "I walked down Regent Street yesterday afternoon.",
    "Hey Rachel, are you coming tonight?",
    "Hey, really? I had no idea.",
    "I asked Regent to open the file, and it did.",
    "Regent is a program on my computer.",
    "Can you pass me the salt, please?",
];
const SPEAKERS: [i32; 3] = [3, 4, 7];
/// The App's first look: this much sound, a little of it from before.
const FIRST_LOOK: f32 = 1.3;
const BEFORE: f32 = 0.2;

fn models() -> PathBuf {
    PathBuf::from(std::env::var("REGENT_MODELS_DIR").expect("REGENT_MODELS_DIR"))
}

fn wav(samples: &[f32], rate: u32) -> Vec<u8> {
    let pcm = samples.iter().map(|s| (s * 32767.0) as i16).collect();
    regent_speech::wav::encode(&AudioBuffer::new(pcm, rate, 1))
}

#[test]
#[ignore = "needs the local speech models"]
fn the_phrase_is_heard_and_other_talk_is_not() {
    let dir = models().join("kokoro-en-v0_19");
    let voice = Kokoro::open(&dir, &dir.join("model.onnx"), 6).expect("kokoro");
    let ears: Box<dyn AsrEngine> = if std::env::var("EARS").is_ok_and(|e| e == "whisper") {
        let files = probe_whisper(&models().join("sherpa-onnx-whisper-small")).expect("whisper");
        Box::new(WhisperAsr::new(files))
    } else {
        let dir = "sherpa-onnx-nemo-parakeet-unified-en-0.6b-int8-non-streaming";
        Box::new(Parakeet::load(&models().join(dir)).expect("parakeet"))
    };
    ears.transcribe(&wav(&[0.0; 16_000], 16_000), Some("en"))
        .expect("warm");
    let (mut early, mut missed, mut opened, mut took) = (0, Vec::new(), Vec::new(), Vec::new());
    let lines = CALLED.iter().chain(&NOT_CALLED);
    for (at, line) in lines.enumerate() {
        for speaker in SPEAKERS {
            let (sound, rate) = voice.say(line, speaker, 1.0).expect("speech");
            let quiet = vec![0.0; (rate as f32 * BEFORE) as usize];
            let whole = [quiet, sound].concat();
            if let Ok(out) = std::env::var("WAVS") {
                let name = format!("{at:02}-{speaker}.wav");
                std::fs::write(Path::new(&out).join(name), wav(&whole, rate)).expect("clip");
            }
            let first = whole.len().min((rate as f32 * FIRST_LOOK) as usize);
            let mut hear = |samples: &[f32], done| {
                let from = Instant::now();
                let text = ears.transcribe(&wav(samples, rate), Some("en"));
                let text = text.expect("heard");
                took.push((samples.len() as f32 / rate as f32, from.elapsed()));
                (wake(&text, done, false), text)
            };
            let (start, start_text) = hear(&whole[..first], false);
            let (end, end_text) = hear(&whole, true);
            let woken = matches!(start, Wake::Heard(_)) || matches!(end, Wake::Heard(_));
            let note = format!("{line} [{speaker}] heard {start_text:?} then {end_text:?}");
            if at < CALLED.len() {
                early += usize::from(matches!(start, Wake::Heard(_)));
                if !woken || start == Wake::No {
                    missed.push(note);
                }
            } else if woken {
                opened.push(note);
            }
        }
    }
    let looks: Vec<_> = took.iter().filter(|(long, _)| *long <= 1.31).collect();
    let mean = looks.iter().map(|(_, t)| t.as_millis()).sum::<u128>() / looks.len() as u128;
    let calls = CALLED.len() * SPEAKERS.len();
    println!("{early} of {calls} opened at the first look; {mean} ms a look");
    println!("missed {}:\n{}", missed.len(), missed.join("\n"));
    println!("opened wrongly {}:\n{}", opened.len(), opened.join("\n"));
    assert!(opened.is_empty(), "opened on other talk");
    assert!(missed.len() * 10 <= calls, "missed more than one in ten");
}

/// A fan, a knock, a passing car: "Hey Regent" hears those all day.
#[test]
#[ignore = "needs the local speech models"]
fn a_noise_in_the_room_costs_little() {
    let files = probe_whisper(&models().join("sherpa-onnx-whisper-small")).expect("whisper");
    let dir = "sherpa-onnx-nemo-parakeet-unified-en-0.6b-int8-non-streaming";
    let parakeet = Parakeet::load(&models().join(dir)).expect("parakeet");
    let whisper = Arc::new(WhisperAsr::new(files));
    let ears = EnglishFirst::new(whisper, Box::new(|_| None), Box::new(|| None));
    ears.ready(Arc::new(parakeet));
    let mut seed = 7u32;
    let mut hiss = || {
        seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        seed as f32 / u32::MAX as f32 - 0.5
    };
    let fan: Vec<f32> = (0..20_800).map(|_| hiss() * 0.1).collect();
    let knock = (0..20_800).map(|i| hiss() * if i % 8000 < 900 { 0.6 } else { 0.004 });
    for (name, sound) in [("fan", fan), ("knock", knock.collect())] {
        let sound = wav(&sound, 16_000);
        let time = |sure: bool| {
            let from = Instant::now();
            let heard = match sure {
                true => ears.transcribe(&sound, Some("en")),
                false => ears.glance(&sound, Some("en")),
            };
            (from.elapsed().as_millis(), heard.expect("heard"))
        };
        time(true); // both models are loaded
        time(false);
        let (before, now) = (time(true), time(false));
        println!("{name}: with a second opinion {before:?}, without {now:?}");
        assert!(now.0 * 2 < before.0, "{name}: no quicker");
    }
}

/// `THREADS=1 ROUNDS=20`: what a listen costs with so many threads. The time of
/// the processor is read from outside, with and without the rounds.
#[test]
#[ignore = "needs the local speech models"]
fn what_a_listen_costs() {
    let number = |name: &str, or: u32| std::env::var(name).map_or(or, |n| n.parse().expect(name));
    let dir = "sherpa-onnx-nemo-parakeet-unified-en-0.6b-int8-non-streaming";
    let ear = Ear::parakeet(&models().join(dir), number("THREADS", 4) as i32).expect("parakeet");
    let long = number("MS", 1300) as usize * 16;
    let voice = Kokoro::open(
        &models().join("kokoro-en-v0_19"),
        &models().join("kokoro-en-v0_19/model.onnx"),
        1,
    );
    let (said, rate) = voice
        .expect("kokoro")
        .say(
            "The parcel is under the stairs, and the key hangs next to the door of the kitchen.",
            3,
            1.0,
        )
        .expect("speech");
    let step = rate as f32 / 16_000.0;
    let sound: Vec<f32> = (0..long.min((said.len() as f32 / step) as usize))
        .map(|i| said[(i as f32 * step) as usize])
        .collect();
    let _ = ear.hear(16_000, &sound);
    let from = Instant::now();
    let rounds = number("ROUNDS", 0);
    let mut heard = None;
    for _ in 0..rounds {
        heard = Some(ear.hear(16_000, &sound));
    }
    let each = from.elapsed().as_millis() / u128::from(rounds.max(1));
    println!("{each} ms each, heard {heard:?}");
}
