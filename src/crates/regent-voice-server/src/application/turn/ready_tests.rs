use super::super::synth::Synth;
use super::super::{TurnDeps, run_turn};
use super::*;
use crate::infra::deacon::fake::deacon;
use crate::infra::engines::{AsrEngine, Engines};
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{Duration, Instant};

/// A voice on this computer that counts what it was asked to say.
#[derive(Default)]
struct Voice {
    said: Mutex<Vec<String>>,
    speed: AtomicU32,
}

impl TtsEngine for Voice {
    fn synthesize(&self, text: &str) -> Result<AudioBuffer, String> {
        self.said.lock().unwrap().push(text.to_owned());
        Ok(AudioBuffer::new(vec![15; 800], 8000, 1))
    }
    fn local_warmup(&self) -> Option<&dyn TtsEngine> {
        Some(self)
    }
    fn cache_key(&self) -> String {
        self.speed.load(Ordering::SeqCst).to_string()
    }
}

async fn until(done: impl Fn() -> bool) {
    for _ in 0..200 {
        if done() {
            return;
        }
        tokio::time::sleep(Duration::from_millis(5)).await;
    }
    panic!("never happened");
}

fn synth(voice: &Arc<Voice>, made: Option<Made>) -> (Synth, mpsc::Receiver<String>) {
    let (out, lines) = mpsc::channel(8);
    let synth = Synth {
        engines: Engines {
            tts: Some(voice.clone()),
            ..Engines::default()
        },
        out,
        idx: 0,
        first_audio: None,
        quiet_from: None,
        t0: Instant::now(),
        spoken_sentences: 0,
        said: String::new(),
        made,
    };
    (synth, lines)
}

#[tokio::test]
async fn the_turn_says_the_sentence_already_made() {
    let (rpc, _seen) = deacon();
    let (ready, voice) = (Arc::new(Ready::default()), Arc::new(Voice::default()));
    ready.begin(rpc, Some(voice.clone()), "s1".into(), "Why is that?", None);
    until(|| voice.said.lock().unwrap().len() == 1).await;
    assert!(ready.take("someone else").is_none());

    let (mut synth, mut lines) = synth(&voice, ready.take("s1"));
    synth.sentence("Early answer. ").await;
    synth.sentence("And more. ").await;
    let first = lines.recv().await.unwrap();
    assert!(first.contains(r#""say":"Early answer.""#), "{first}");
    assert_eq!(*voice.said.lock().unwrap(), ["Early answer.", "And more."]);
    assert!(ready.take("s1").is_none(), "used once");
}

#[tokio::test]
async fn another_sentence_or_voice_is_made_anew() {
    for (say, speed) in [("Something else.", 0), ("Early answer.", 1)] {
        let voice = Arc::new(Voice::default());
        let made = Made::new(voice.clone(), "Early answer.".into(), true);
        until(|| voice.said.lock().unwrap().len() == 1).await;
        voice.speed.store(speed, Ordering::SeqCst);
        let (mut synth, mut lines) = synth(&voice, Some(made));
        synth.sentence(say).await;
        assert!(lines.recv().await.unwrap().contains(say));
        assert_eq!(voice.said.lock().unwrap().len(), 2);
    }
}

#[tokio::test]
async fn the_same_words_are_asked_once_unless_nothing_was_sent() {
    let (rpc, mut seen) = deacon();
    let ready = Arc::new(Ready::default());
    let mut asked = async |text: &str| {
        for _ in 0..3 {
            ready.begin(rpc.clone(), None, "s1".into(), text, None);
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
        std::iter::from_fn(|| seen.try_recv().ok()).count()
    };
    assert_eq!(asked("Tell me a story.").await, 1);
    assert_eq!(asked("Look there.").await, 3);
    // The turn came: the same words again are something new.
    assert_eq!(asked("Tell me a story.").await, 1);
    ready.take("s1");
    assert_eq!(asked("Tell me a story.").await, 1);
}

/// The listener ends the same words now with a question mark and now without.
/// The model was asked with one of the two, so the turn asks that way too.
#[tokio::test]
async fn the_same_words_keep_the_wording_the_model_was_asked_with() {
    let (rpc, mut seen) = deacon();
    let ready = Arc::new(Ready::default());
    let first = "Is a tomato a fruit, or a vegetable?";
    for text in [first, "Is a tomato a fruit or a vegetable"] {
        ready.begin(rpc.clone(), None, "s1".into(), text, Some("By the clock."));
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    assert_eq!(std::iter::from_fn(|| seen.try_recv().ok()).count(), 1);
    let heard = |session, text: &str| ready.as_asked(session, text.to_owned());
    assert_eq!(heard("s1", "is a tomato a fruit or a vegetable."), first);
    for other in [
        "Is a tomato a fruit?",
        "Is a potato a fruit or a vegetable?",
    ] {
        assert_eq!(heard("s1", other), other);
    }
    let elsewhere = "Is a tomato a fruit or a vegetable";
    assert_eq!(heard("s2", elsewhere), elsewhere);
}

/// Hears by itself and takes a moment, like a hosted listener.
struct Elsewhere;
impl AsrEngine for Elsewhere {
    fn transcribe(&self, _: &[u8], _: Option<&str>) -> Result<String, String> {
        Ok("Good morning.".into())
    }
    fn transcribe_call(
        &self,
        audio: &[u8],
        language: Option<&str>,
        _: &mut dyn FnMut() -> Option<String>,
    ) -> Result<String, String> {
        std::thread::sleep(Duration::from_millis(30));
        self.transcribe(audio, language)
    }
    fn hosted_active(&self) -> bool {
        true
    }
}

#[tokio::test]
async fn a_turn_heard_by_both_tells_whether_they_hear_alike() {
    let ready = Arc::new(Ready::default());
    for (here, alike) in [("Good mourning.", false), (" Good morning", true)] {
        let deps = TurnDeps {
            engines: Engines {
                asr: Some(Arc::new(Elsewhere)),
                ..Engines::default()
            },
            deacon: None,
            agent_note: String::new(),
            note: None,
            session: None,
            continues: false,
            last_heard: Arc::default(),
            cards: Arc::default(),
            ready: Arc::clone(&ready),
        };
        let early = tokio::task::spawn_blocking(move || Ok(here.to_owned()));
        let (out, _lines) = mpsc::channel(8);
        run_turn(deps, Vec::new(), None, out, Some(early), true).await;
        assert_eq!(ready.alike(), alike, "{here}");
    }
}
