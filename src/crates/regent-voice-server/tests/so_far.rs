//! What is heard of a sentence while it is still being spoken, asked at the
//! moments the App asks (`features/companion/data/ahead.ts`). Prints one line
//! of JSON a clip: when the voice stops, and what was asked, answered and
//! heard. `regent-tools` keeps a copy (`domain/tests/so_far.jsonl`) and checks
//! what would have been opened. Needs the local models: `REGENT_MODELS_DIR=…
//! PARAKEET_DIR=… OUT=so_far.jsonl cargo test --release -p regent-voice-server
//! --test so_far -- --ignored`.
#![cfg(feature = "local-onnx")]

use regent_kernel::AudioBuffer;
use regent_voice_server::infra::engines::AsrEngine;
use regent_voice_server::infra::onnx::Kokoro;
use regent_voice_server::infra::parakeet::Parakeet;
use serde_json::json;
use std::path::{Path, PathBuf};
use std::time::Instant;

/// `kind`, then what is said.
const LINES: [(&str, &str); 28] = [
    ("steps", "Open Notepad and type hello."),
    ("steps", "Open Notepad and write a short list for the shop."),
    ("steps", "Open Chrome and search for flights to Tokyo."),
    (
        "steps",
        "Hey Regent, open Chrome and go to the news, then read me the first story.",
    ),
    (
        "steps",
        "Open the calculator, then work out twelve times nineteen.",
    ),
    ("steps", "Can you open Spotify and play some jazz?"),
    ("steps", "Launch Paint and draw a red circle in the middle."),
    ("steps", "Open Edge, then find the weather for tomorrow."),
    (
        "steps",
        "Please open File Explorer and go to my downloads folder.",
    ),
    ("steps", "Open Notepad. Type today's date at the top."),
    ("steps", "Okay, open Chrome and then open my email."),
    ("steps", "Start Spotify and turn the volume down a little."),
    ("changes", "Open Notepad, no wait, open Chrome."),
    ("changes", "Open Chrome, actually, open Edge."),
    ("changes", "Open Notepad, sorry, I meant Paint."),
    ("changes", "Open Spotify, never mind."),
    (
        "changes",
        "Open Chrome, or rather Edge, and find the weather.",
    ),
    ("changes", "Don't open Notepad, and don't type anything."),
    ("other", "What is this and why is it red?"),
    ("other", "Scroll down and click the sign in button."),
    ("other", "Open the second link and read it to me."),
    (
        "other",
        "Open the file I saved yesterday and check the total.",
    ),
    ("other", "How do I open Notepad and type something?"),
    ("other", "Start by explaining what this page is for."),
    ("other", "Close Notepad and open the last picture I took."),
    ("other", "Tell me a joke about cats and dogs."),
    ("other", "Open Notepad if it isn't already open."),
    ("other", "Open source software is popular, but is it safe?"),
];
const SPEAKERS: [i32; 2] = [1, 6];

/// The App's frame, first try and time between tries, in 16 kHz samples.
const FRAME: usize = 1365;
const FIRST: usize = 19_200;
const NEXT: usize = 6_400;

#[test]
#[ignore = "needs the local speech models"]
fn what_is_heard_before_a_sentence_ends() {
    let dir = |name| PathBuf::from(std::env::var(name).expect(name));
    let kokoro = dir("REGENT_MODELS_DIR").join("kokoro-en-v0_19");
    let voice = Kokoro::open(&kokoro, &kokoro.join("model.onnx"), 6).expect("kokoro");
    let ear = Parakeet::load(Path::new(&dir("PARAKEET_DIR"))).expect("parakeet");
    let mut out = String::new();
    for (kind, said) in LINES {
        for speaker in SPEAKERS {
            let (sound, rate) = voice.say(said, speaker, 1.0).expect("speech");
            let step = f64::from(rate) / 16_000.0;
            let len = (sound.len() as f64 / step) as usize;
            let pcm: Vec<i16> = (0..len)
                .map(|i| (sound[(i as f64 * step) as usize] * 32_767.0) as i16)
                .collect();
            let voiced = |frame: &[i16]| {
                let sum: f64 = frame
                    .iter()
                    .map(|s| (f64::from(*s) / 32768.0).powi(2))
                    .sum();
                (sum / frame.len() as f64).sqrt() > 0.004
            };
            let (mut spoken, mut due, mut free, mut ends) = (0, FIRST, 0, 0);
            let mut heard = Vec::new();
            for (i, frame) in pcm.chunks(FRAME).enumerate() {
                let now = i * FRAME + frame.len();
                if !voiced(frame) {
                    continue;
                }
                spoken += frame.len();
                ends = now;
                if spoken < due || now < free {
                    continue;
                }
                due = spoken + NEXT;
                let wav =
                    regent_speech::wav::encode(&AudioBuffer::new(pcm[..now].to_vec(), 16_000, 1));
                let from = Instant::now();
                let words = ear.transcribe(&wav, None).expect("heard");
                free = now + (from.elapsed().as_secs_f64() * 16_000.0) as usize;
                heard.push(json!([now / 16, free / 16, words]));
            }
            let line = json!({"kind": kind, "said": said, "ends": ends / 16, "heard": heard});
            out.push_str(&format!("{line}\n"));
        }
    }
    std::fs::write(dir("OUT"), out).expect("written");
}
