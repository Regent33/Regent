//! Hosted voices that send raw samples, against a stand-in on this computer.
use super::super::CallTts;
use super::super::tests::{Local, lookup};
use super::*;
use crate::infra::engines::TtsEngine;
use crate::infra::hosted::stand_in::{Provider, StandIn};
use regent_speech::call_voices::{CALL_VOICES, home};
use std::sync::Arc;
use std::time::{Duration, Instant};

/// What the first packet takes, and an odd bit of the next.
const PIECE: &[u8] = &[7; 2 * PACKET + 1];
const SLOW: Provider = Provider {
    gap: Duration::from_millis(400),
    pieces: &[PIECE, PIECE],
    ..Provider::QUICK
};

/// Every voice that sends raw samples over HTTP, chosen and with a key.
fn chosen() -> impl Iterator<Item = (&'static CallVoiceProvider, CallTts)> {
    let raw = |p: &&CallVoiceProvider| home(p.id).is_some() && p.id != "cartesia";
    CALL_VOICES.iter().filter(raw).map(|p| {
        let env = [
            ("REGENT_CALL_TTS", p.id),
            ("REGENT_CALL_TTS_VOICE", "v1"),
            (p.key_var.unwrap(), "fixture"),
        ];
        (p, CallTts::with_env(Some(Arc::new(Local)), lookup(&env)))
    })
}

#[test]
fn the_first_sound_is_heard_before_the_last_is_made() {
    for (provider, voice) in chosen() {
        let there = StandIn::start(SLOW);
        let asked = Instant::now();
        let CallAudio::Stream(mut packets) = voice.sentence("Hello there.", true).unwrap() else {
            panic!("{} waited for the whole sentence", provider.id)
        };
        let first = packets.next().unwrap().unwrap();
        assert!(asked.elapsed() < SLOW.gap, "{}", provider.id);
        assert_eq!((first.samples.len(), first.sample_rate), (PACKET, 24_000));
        let rest: usize = packets.map(|p| p.unwrap().samples.len()).sum();
        assert_eq!(
            rest,
            PIECE.len() - PACKET,
            "{}: not a sample lost",
            provider.id
        );
        voice.sentence("And again.", true).unwrap();
        assert_eq!(there.opened(), 1, "{}", provider.id);
    }
}

#[test]
fn another_voice_takes_over_only_before_the_first_sound() {
    let silent = Provider {
        pieces: &[],
        ..Provider::QUICK
    };
    let broken = Provider {
        pieces: &[PIECE],
        breaks: true,
        ..Provider::QUICK
    };
    for (provider, voice) in chosen() {
        let _there = StandIn::start(silent);
        let stood_in = voice.sentence("Hello.", true).unwrap();
        let CallAudio::Whole(audio) = stood_in else {
            panic!("{}", provider.id)
        };
        assert_eq!(audio.sample_rate, 16_000, "{}: Kokoro", provider.id);
    }
    for (provider, voice) in chosen() {
        let _there = StandIn::start(broken);
        let CallAudio::Stream(packets) = voice.sentence("Hello.", true).unwrap() else {
            panic!("{}", provider.id)
        };
        let ends: Vec<_> = packets.map(|p| p.is_ok()).collect();
        assert_eq!(ends, [true, false], "{}", provider.id);
    }
}

#[test]
fn a_wav_header_is_not_heard() {
    let mut wav = b"RIFF\0\0\0\0WAVEdata\x04\0\0\0".to_vec();
    wav.extend([1, 0, 2, 0]);
    let openai = regent_speech::call_voices::call_voice("openai").unwrap();
    let CallAudio::Stream(mut packets) = open(std::io::Cursor::new(wav), openai).unwrap() else {
        panic!()
    };
    assert_eq!(packets.next().unwrap().unwrap().samples, [1, 2]);
    assert!(packets.next().is_none());
}
