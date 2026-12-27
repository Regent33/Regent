//! What Regent itself adds to a hosted voice or listener, measured against a
//! stand-in with a fixed delay. No key and no network:
//! `cargo test -p regent-voice-server --lib hosted_speed -- --ignored --nocapture`
use super::stand_in::{HERE, Provider, StandIn};
use super::warm;
use crate::infra::call_asr::listen;
use crate::infra::call_tts::CallTts;
use crate::infra::engines::{CallAudio, TtsEngine};
use base64::{Engine, engine::general_purpose::STANDARD};
use regent_speech::call_voices::{CALL_LISTENERS, CALL_VOICES, home};
use std::time::{Duration, Instant};

/// A provider 33 ms away (TCP and TLS take three trips) that starts to speak
/// after 150 ms and makes two seconds of sound at three times its speed.
const THERE: Provider = Provider {
    connect: Duration::from_millis(100),
    think: Duration::from_millis(150),
    gap: Duration::from_millis(33),
    pieces: &[&[7_u8; 4800] as &[u8]; 20],
    breaks: false,
};

fn ms(began: Instant) -> i64 {
    began.elapsed().as_millis() as i64
}

fn median(mut all: Vec<i64>) -> i64 {
    all.sort_unstable();
    all[all.len() / 2]
}

/// Cartesia's sound travels in events.
fn events() -> &'static [&'static [u8]] {
    let sound = STANDARD.encode([7; 4800]);
    let chunk = format!("data: {{\"type\":\"chunk\",\"data\":\"{sound}\"}}\n\n");
    let mut lines = vec![chunk; 20];
    lines.push("data: {\"type\":\"done\"}\n\n".into());
    let lines = lines.into_iter().map(|l| &*l.into_bytes().leak());
    lines.collect::<Vec<_>>().leak()
}

#[test]
#[ignore = "a measurement, about 40 s"]
fn first_sound_of_each_hosted_voice() {
    let think = THERE.think;
    println!("added by Regent to the voice's own {think:?}: first sentence of a call, later ones");
    for p in CALL_VOICES.iter().filter(|p| home(p.id).is_some()) {
        let env = move |name: &str| {
            let value = match name {
                "REGENT_CALL_TTS" => p.id,
                "REGENT_CALL_TTS_VOICE" => "v1",
                name if Some(name) == p.key_var => "fixture",
                _ => return None,
            };
            Some(value.to_owned())
        };
        let provider = Provider {
            pieces: if p.id == "cartesia" {
                events()
            } else {
                THERE.pieces
            },
            ..THERE
        };
        let run = |opened: bool, streamed: bool| {
            let (mut first, mut later) = (Vec::new(), Vec::new());
            for _ in 0..3 {
                let _there = StandIn::start(provider);
                let voice = CallTts::with_env(None, Box::new(env));
                if opened {
                    warm(p.id);
                }
                for turn in 0..3 {
                    let asked = Instant::now();
                    let added = match streamed {
                        false => {
                            voice.synthesize("Hello there.").unwrap();
                            ms(asked)
                        }
                        true => {
                            let CallAudio::Stream(mut sound) =
                                voice.sentence("Hello there.", true).unwrap()
                            else {
                                panic!()
                            };
                            sound.next().unwrap().unwrap();
                            let first = ms(asked);
                            sound.for_each(drop);
                            first
                        }
                    } - THERE.think.as_millis() as i64;
                    let list = if turn == 0 { &mut first } else { &mut later };
                    list.push(added);
                }
            }
            (median(first), median(later))
        };
        // Cartesia was streamed before, the others were not.
        let (before, after) = (run(false, p.id == "cartesia"), run(true, true));
        println!("{:<11} before {before:?} ms  after {after:?} ms", p.id);
    }
}

#[test]
#[ignore = "a measurement, about 20 s"]
fn each_hosted_listener() {
    println!("added by Regent to the listener's own time: each turn");
    let heard = Provider {
        pieces: Provider::QUICK.pieces,
        ..THERE
    };
    for p in CALL_LISTENERS.iter().filter(|p| home(p.id).is_some()) {
        let _there = StandIn::start(heard);
        let here = HERE.with_borrow(Clone::clone).unwrap();
        let (mut before, mut after) = (Vec::new(), Vec::new());
        for _ in 0..5 {
            // As it was: a client, and so a connection, for each turn.
            let began = Instant::now();
            let client = reqwest::blocking::Client::builder().build().unwrap();
            let form = reqwest::blocking::multipart::Form::new().text("model", "m");
            let sent = client.post(format!("{here}/a")).multipart(form).send();
            sent.unwrap().bytes().unwrap();
            before.push(ms(began) - THERE.think.as_millis() as i64);
        }
        warm(p.id);
        for _ in 0..5 {
            let began = Instant::now();
            // Deepgram's answer has another shape: refused, but as fast.
            let _ = listen(p, "fixture", "m", None, b"RIFF");
            after.push(ms(began) - THERE.think.as_millis() as i64);
        }
        let (before, after) = (median(before), median(after));
        println!("{:<11} before {before} ms  after {after} ms", p.id);
    }
}
