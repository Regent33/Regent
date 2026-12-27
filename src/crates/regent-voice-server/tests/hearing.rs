//! How long local recognition takes and what it gets wrong. Every recognizer
//! hears the same clips. Whisper runs once per tail padding (silence after the
//! last word, encoded on every turn). Needs the local models:
//! `REGENT_MODELS_DIR=… cargo test --release -p regent-voice-server
//! --test hearing -- --ignored --nocapture`.
//! `SET=short` measures one-word answers, `TAILS=1000,300` picks the paddings,
//! `PARAKEET_DIR=…` adds a sherpa-onnx Parakeet TDT folder. `CLIPS=…` hears a
//! folder of 16 kHz recordings instead, listed in its `trans.txt` as
//! `name.wav words`. `PAUSE_MS=100` is the pause early recognition runs on.
#![cfg(feature = "local-onnx")]

use regent_kernel::AudioBuffer;
use regent_voice_server::domain::wav::parse_pcm16_mono;
use regent_voice_server::infra::engines::{AsrEngine, probe_whisper};
use regent_voice_server::infra::onnx::{self, Kokoro};
use regent_voice_server::infra::parakeet::Parakeet;
use std::path::{Path, PathBuf};
use std::time::Instant;

/// What answers a permission card. Too little silence makes these repeat.
const SHORT: [&str; 8] = [
    "Yes.",
    "No.",
    "Stop.",
    "Okay.",
    "Cancel.",
    "Yes, please.",
    "Not now.",
    "Go ahead.",
];
const LINES: [&str; 8] = [
    "What time is it?",
    "Can you hear me clearly today?",
    "What time does my next meeting start?",
    "Please read the last paragraph on this page.",
    "Open the notes app and write down milk, eggs and bread.",
    "Where did I save the report from last Thursday?",
    "Remind me to call the dentist tomorrow at half past nine.",
    "I was reading about the history of the printing press, and I wondered how long it took to spread across Europe.",
];
const SPEAKERS: [i32; 3] = [1, 6, 9];
const SHORT_SPEAKERS: [i32; 6] = [1, 3, 4, 5, 7, 9];

fn models() -> PathBuf {
    PathBuf::from(std::env::var("REGENT_MODELS_DIR").expect("REGENT_MODELS_DIR"))
}

fn whisper(tail: i32) -> onnx::Ear {
    let files = probe_whisper(&models().join("sherpa-onnx-whisper-small")).expect("whisper");
    onnx::Ear::whisper(&files, "en", 8, tail).expect("whisper")
}

type Ear = Box<dyn FnMut(&[f32]) -> String>;

fn words(text: &str) -> Vec<String> {
    let keep = |c: char| if c.is_alphanumeric() { c } else { ' ' };
    let text = text.to_lowercase().replace('\'', "");
    let text: String = text.chars().map(keep).collect();
    let spelled = |w: &str| match w {
        "mr" => "mister".to_owned(),
        "mrs" => "missus".to_owned(),
        "ok" => "okay".to_owned(),
        w => w.to_owned(),
    };
    // Some transcripts write hesitations down, and Whisper leaves them out.
    let said = |w: &&str| !["uh", "um", "mm", "hmm", "mhm", "ah", "eh", "er"].contains(w);
    text.split_whitespace().filter(said).map(spelled).collect()
}

/// Words added, dropped or changed.
fn errors(want: &[String], got: &[String]) -> usize {
    let mut row: Vec<usize> = (0..=got.len()).collect();
    for (i, w) in want.iter().enumerate() {
        let mut left = i + 1;
        let mut corner = row[0];
        row[0] = left;
        for (j, g) in got.iter().enumerate() {
            let cost = corner + usize::from(w != g);
            corner = row[j + 1];
            left = cost.min(left + 1).min(corner + 1);
            row[j + 1] = left;
        }
    }
    row[got.len()]
}

/// A turn as the App sends it: 16 kHz with its closing pause of room tone.
fn capture(audio: &[f32], rate: u32, noise: f32) -> Vec<f32> {
    let step = f64::from(rate) / 16000.0;
    let len = (audio.len() as f64 / step) as usize;
    let mut seed = 7u32;
    let mut room = || {
        seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (seed as f32 / u32::MAX as f32 - 0.5) * 2.0 * noise
    };
    let pause = std::env::var("PAUSE_MS").map_or(340, |ms| ms.parse().expect("pause"));
    let voiced = (0..len).map(|i| audio[(i as f64 * step) as usize]);
    let mut out: Vec<f32> = voiced.chain(std::iter::repeat_n(0.0, pause * 16)).collect();
    out.iter_mut().for_each(|s| *s += room());
    out
}

type Clips = Vec<(Vec<String>, Vec<f32>)>;

/// The recordings a folder's `trans.txt` lists.
fn recorded(dir: &Path) -> Clips {
    let list = std::fs::read_to_string(dir.join("trans.txt")).expect("trans");
    let clip = |line: &str| {
        let (name, text) = line.split_once(' ').expect("name");
        // 16 kHz only; one that ships with Whisper is 8 kHz.
        let (rate, samples) = parse_pcm16_mono(&std::fs::read(dir.join(name)).ok()?).ok()?;
        if rate != 16_000 {
            return None;
        }
        Some((words(text), capture(&samples, rate, 0.0002)))
    };
    list.lines().filter_map(clip).collect()
}

/// Kokoro reading the lines above, plus the recordings that ship with Whisper.
fn spoken() -> Clips {
    let dir = models().join("kokoro-en-v0_19");
    let voice = Kokoro::open(&dir, &dir.join("model.onnx"), 6).expect("kokoro");
    let short = std::env::var("SET").is_ok_and(|set| set == "short");
    let (lines, speakers) = if short {
        (&SHORT, &SHORT_SPEAKERS[..])
    } else {
        (&LINES, &SPEAKERS[..])
    };
    let mut clips = Vec::new();
    for (i, line) in lines.iter().enumerate() {
        for (k, speaker) in speakers.iter().enumerate() {
            let (sound, rate) = voice.say(line, *speaker, 1.0).expect("speech");
            let noise = [0.0002, 0.004][(i + k) % 2];
            clips.push((words(line), capture(&sound, rate, noise)));
        }
    }
    clips.extend(recorded(
        &models().join("sherpa-onnx-whisper-small/test_wavs"),
    ));
    clips
}

#[test]
#[ignore = "needs the local speech models"]
fn measure_what_is_heard() {
    let clips = std::env::var("CLIPS").map_or_else(|_| spoken(), |dir| recorded(Path::new(&dir)));
    let total: usize = clips.iter().map(|(w, _)| w.len()).sum();
    let tails = std::env::var("TAILS").unwrap_or_else(|_| "500".into());
    let mut ears: Vec<(String, Ear)> = Vec::new();
    for tail in tails
        .split(',')
        .filter(|t| !t.is_empty())
        .map(|t| t.parse::<i32>().expect("tail"))
    {
        let ear = whisper(tail);
        let hear: Ear = Box::new(move |audio| ear.hear(16_000, audio));
        ears.push((format!("whisper tail {tail}"), hear));
    }
    if let Ok(dir) = std::env::var("PARAKEET_DIR") {
        let ear = Parakeet::load(Path::new(&dir)).expect("parakeet");
        let hear: Ear = Box::new(move |audio| {
            let pcm = audio.iter().map(|s| (s * 32767.0) as i16).collect();
            let wav = regent_speech::wav::encode(&AudioBuffer::new(pcm, 16_000, 1));
            ear.transcribe(&wav, None).expect("heard")
        });
        ears.push(("parakeet".into(), hear));
    }
    for (name, mut hear) in ears {
        hear(&clips[4].1); // the first run builds the graph
        let (mut wrong, mut exact, mut ms) = (0, 0, Vec::new());
        for (want, audio) in &clips {
            let from = Instant::now();
            let got = hear(audio);
            ms.push(from.elapsed().as_millis());
            let e = errors(want, &words(&got));
            wrong += e;
            exact += usize::from(e == 0);
            if e > 0 {
                println!("  {name}: {e} off: {got:?} for {:?}", want.join(" "));
            }
        }
        ms.sort_unstable();
        println!(
            "{name}: {exact}/{} exact, {wrong}/{total} words off, p50 {} ms, p95 {} ms",
            clips.len(),
            ms[ms.len() / 2],
            ms[ms.len() * 95 / 100]
        );
    }
}
