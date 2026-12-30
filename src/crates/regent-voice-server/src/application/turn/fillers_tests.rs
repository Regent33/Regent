use super::*;
use regent_kernel::AudioBuffer;
use std::sync::atomic::{AtomicUsize, Ordering};

/// An online voice: each line is a request, and takes a while.
#[derive(Default)]
struct Online {
    asked: AtomicUsize,
    broken: bool,
}

impl TtsEngine for Online {
    fn synthesize(&self, _: &str) -> Result<AudioBuffer, String> {
        self.asked.fetch_add(1, Ordering::SeqCst);
        std::thread::sleep(Duration::from_millis(60));
        if self.broken {
            return Err("no answer".into());
        }
        Ok(AudioBuffer::new(vec![0, 1, 0], 16_000, 1))
    }
    fn cache_key(&self) -> String {
        format!("online, broken: {}", self.broken)
    }
}

fn call(tts: &Arc<Online>) -> (Synth, mpsc::Receiver<String>) {
    let (out, rx) = mpsc::channel(64);
    let engines = Engines {
        tts: Some(tts.clone()),
        ..Engines::default()
    };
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

const MADE: Duration = Duration::from_millis(250);

// With an online voice a task was silence to its end: 10 to 60 s in 18 of 25
// real turns (2026-12-26).
#[tokio::test]
async fn an_online_voice_breaks_the_silence_without_holding_up_the_turn() {
    let tts = Arc::new(Online::default());
    let (mut synth, mut rx) = call(&tts);
    warm_fillers(&synth.engines);
    assert_eq!(tts.asked.load(Ordering::SeqCst), 0, "nothing at startup");

    let began = Instant::now();
    assert!(!synth.bridge().await);
    assert!(began.elapsed() < Duration::from_millis(40), "never waits");
    assert!(rx.recv().await.unwrap().contains("keepalive"));
    assert!(synth.said.is_empty());

    for line in [FILLERS[0], FILLERS[1]] {
        tokio::time::sleep(MADE).await;
        assert!(synth.bridge().await);
        assert!(rx.recv().await.unwrap().contains(line));
        assert!(rx.recv().await.unwrap().contains("audio"));
    }
    assert_eq!(synth.first_audio, None, "not the start of an answer");
}

#[tokio::test]
async fn an_online_voice_that_fails_is_asked_once_for_each_line() {
    let tts = Arc::new(Online {
        broken: true,
        ..Online::default()
    });
    let (mut synth, _rx) = call(&tts);
    for _ in 0..FILLERS.len() + 3 {
        assert!(!synth.bridge().await);
        tokio::time::sleep(Duration::from_millis(80)).await;
    }
    assert!(tts.asked.load(Ordering::SeqCst) <= FILLERS.len());
}
