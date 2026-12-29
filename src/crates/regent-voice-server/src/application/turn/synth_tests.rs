//! Filler cache + synthesizer tests. Split from `synth.rs` (file-size rule).
use super::*;
use crate::infra::engines::TtsEngine;
use regent_kernel::AudioBuffer;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

struct VoiceAwareTts {
    local: bool,
    profile: AtomicUsize,
    calls: AtomicUsize,
    spoken: Mutex<Vec<String>>,
}

impl TtsEngine for VoiceAwareTts {
    fn local_warmup(&self) -> Option<&dyn TtsEngine> {
        self.local.then_some(self)
    }
    fn synthesize(&self, text: &str) -> Result<AudioBuffer, String> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        self.spoken.lock().unwrap().push(text.to_owned());
        Ok(AudioBuffer::new(vec![0, 1, 0], 16_000, 1))
    }

    fn cache_key(&self) -> String {
        format!("test-profile-{}", self.profile.load(Ordering::SeqCst))
    }
}

// Live 2026-07-25 turns: brain_ttft 1.26–2.1s but first_audio 3.62–7.04s.
// The brain was streaming the whole time, so the silence-gap fillers never
// fired and the caller heard 2–4s of dead air after Regent had "started
// talking". The bridge must key on first AUDIO, not on the first token.
#[test]
fn dead_air_is_bridged_while_tokens_stream_but_nothing_has_been_spoken() {
    // 2.1s in, tokens flowing, no audio yet → not due yet.
    assert!(!should_bridge_dead_air(
        None,
        Duration::from_millis(2100),
        false
    ));
    // Past the wait with still no audio → speak one cached line.
    assert!(should_bridge_dead_air(
        None,
        Duration::from_millis(2600),
        false
    ));
    // Already bridged, and TTS never set first_audio → never loop on it.
    assert!(!should_bridge_dead_air(None, Duration::from_secs(9), true));
    // Real audio is playing → the bridge is irrelevant.
    assert!(!should_bridge_dead_air(
        Some(Duration::from_millis(3620)),
        Duration::from_secs(9),
        false
    ));
}

#[tokio::test]
async fn filler_cache_tracks_live_voice_profile() {
    let tts = Arc::new(VoiceAwareTts {
        local: true,
        profile: AtomicUsize::new(41_001),
        calls: AtomicUsize::new(0),
        spoken: Mutex::new(Vec::new()),
    });
    let engines = Engines {
        tts: Some(tts.clone()),
        ..Engines::default()
    };
    let (out, mut rx) = mpsc::channel(4);
    let mut synth = Synth {
        engines,
        out,
        idx: 0,
        first_audio: None,
        quiet_from: None,
        t0: Instant::now(),
        spoken_sentences: 0,
        said: String::new(),
        made: None,
    };

    // Each filler is now TWO lines: its text, then its audio. The text is
    // what lets the client's echo veto recognize these words as Regent's
    // own — a filler plays while no reply text exists, so without it the
    // veto was blind exactly when the filler could echo.
    let mut speak_filler = async |synth: &mut Synth| {
        synth.filler(0, FILLERS[0]).await;
        let text = rx.recv().await.unwrap();
        assert!(text.contains("filler"), "filler text first: {text}");
        assert!(text.contains(FILLERS[0]), "carries the words: {text}");
        assert!(rx.recv().await.unwrap().contains("audio"));
    };

    speak_filler(&mut synth).await;
    speak_filler(&mut synth).await;
    assert_eq!(tts.calls.load(Ordering::SeqCst), 1, "second use is cached");
    assert_eq!(synth.first_audio, None, "fillers do not count as answers");

    tts.profile.store(41_002, Ordering::SeqCst);
    speak_filler(&mut synth).await;
    assert_eq!(
        tts.calls.load(Ordering::SeqCst),
        2,
        "a voice change re-synthesizes"
    );
}

fn synth_with(tts: &Arc<VoiceAwareTts>, cap: usize) -> (Synth, mpsc::Receiver<String>) {
    let engines = Engines {
        tts: Some(tts.clone()),
        ..Engines::default()
    };
    let (out, rx) = mpsc::channel(cap);
    let synth = Synth {
        engines,
        out,
        idx: 0,
        first_audio: None,
        quiet_from: None,
        t0: Instant::now(),
        spoken_sentences: 0,
        said: String::new(),
        made: None,
    };
    (synth, rx)
}

// A7: a shared cache key made card 2 replay card 1. Then each card held the one
// local voice for its whole prompt, and an instant answer in the other window
// took 3.7 s instead of 1 s to start (2026-12-22).
#[tokio::test]
async fn each_card_is_spoken_fresh_and_in_short_pieces() {
    let tts = Arc::new(VoiceAwareTts {
        local: true,
        profile: AtomicUsize::new(61_001),
        calls: AtomicUsize::new(0),
        spoken: Mutex::new(Vec::new()),
    });
    let (mut synth, mut rx) = synth_with(&tts, 8);
    let first = "Regent wants to click at (1, 2). Allow it?";
    let second = "Regent wants to use terminal: git status. Allow it?";
    synth.card(first).await;
    let line = rx.recv().await.unwrap();
    assert!(
        line.contains(first),
        "the echo veto needs every word: {line}"
    );
    synth.card(second).await;
    let spoken = tts.spoken.lock().unwrap().join("|");
    assert_eq!(
        spoken,
        "Regent wants to click at (1, 2).|Allow it?|Regent wants to use terminal:|git status.|Allow it?"
    );
    for _ in 0..6 {
        rx.recv().await.unwrap();
    }
}

#[tokio::test]
async fn fixed_fillers_still_come_from_the_cache() {
    let tts = Arc::new(VoiceAwareTts {
        local: true,
        profile: AtomicUsize::new(61_002),
        calls: AtomicUsize::new(0),
        spoken: Mutex::new(Vec::new()),
    });
    let (mut synth, mut rx) = synth_with(&tts, 8);
    synth.filler(3, FILLERS[3]).await;
    synth.filler(3, FILLERS[3]).await;
    assert_eq!(
        tts.calls.load(Ordering::SeqCst),
        1,
        "a fixed line is cached"
    );
    for _ in 0..4 {
        rx.recv().await.unwrap();
    }
}

// A7: a card judges echo against everything Regent said this turn.
#[tokio::test]
async fn what_regent_says_is_remembered_for_the_card() {
    let tts = Arc::new(VoiceAwareTts {
        local: true,
        profile: AtomicUsize::new(61_003),
        calls: AtomicUsize::new(0),
        spoken: Mutex::new(Vec::new()),
    });
    let (mut synth, _rx) = synth_with(&tts, 8);
    synth.sentence("Sure, **doing** it now.").await;
    synth.filler(7, FILLERS[7]).await;
    assert_eq!(synth.said, "Sure, doing it now. Okay, hold on. ");
}

// The cap is a runaway-essay backstop (raised 3 → 12 in 7c42efd, "speak
// long explanations in full"); this asserted the pre-raise 3-sentence
// behavior and had been failing against the shipped contract ever since.
#[tokio::test]
async fn runaway_reply_speaks_the_cap_then_one_handoff() {
    let tts = Arc::new(VoiceAwareTts {
        local: true,
        profile: AtomicUsize::new(51_001),
        calls: AtomicUsize::new(0),
        spoken: Mutex::new(Vec::new()),
    });
    let (mut synth, mut rx) = synth_with(&tts, 16);

    let cap = usize::from(MAX_SPOKEN_SENTENCES);
    let sentences: Vec<String> = (1..=cap + 2).map(|i| format!("Sentence {i}.")).collect();
    for sentence in &sentences {
        synth.sentence(sentence).await;
    }

    // Every sentence up to the cap speaks, then exactly one handoff line;
    // anything past that is text-only (the transcript still carries it).
    assert_eq!(tts.calls.load(Ordering::SeqCst), cap + 1);
    // Cloned, not borrowed: `await_holding_lock` does not follow the
    // explicit `drop` this used to rely on, so `-D warnings` failed on a
    // guard that was already released. Copying six strings is cheaper than
    // the workaround.
    let spoken = tts.spoken.lock().unwrap().clone();
    assert_eq!(spoken.len(), cap + 1);
    assert_eq!(spoken[..cap], sentences[..cap]);
    assert_eq!(spoken[cap], SPOKEN_HANDOFF);
    for _ in 0..=cap {
        assert!(rx.recv().await.unwrap().contains("audio"));
    }
    assert!(rx.try_recv().is_err());
}
