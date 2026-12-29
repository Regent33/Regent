use super::*;
use regent_kernel::AudioBuffer;
use std::sync::atomic::{AtomicUsize, Ordering::SeqCst};
use std::time::Duration;

/// Hears the same words every time; counts its turns, unloads and returns.
struct Says(&'static str, AtomicUsize, AtomicUsize, AtomicUsize);

impl AsrEngine for Says {
    fn transcribe(&self, _: &[u8], _: Option<&str>) -> Result<String, String> {
        self.1.fetch_add(1, SeqCst);
        Ok(self.0.to_owned())
    }
    fn unload(&self) {
        self.2.fetch_add(1, SeqCst);
    }
    fn wake(&self) {
        self.3.fetch_add(1, SeqCst);
    }
}

fn says(words: &'static str) -> Arc<Says> {
    let none = || AtomicUsize::new(0);
    Arc::new(Says(words, none(), none(), none()))
}

type Set = &'static [(&'static str, &'static str)];

fn settings(set: Set) -> Lookup {
    Box::new(move |name| {
        let found = set.iter().find(|(key, _)| *key == name)?;
        Some(found.1.to_owned())
    })
}

fn ears(parakeet: &Arc<Says>, whisper: &Arc<Says>, set: Set) -> EnglishFirst {
    let ears = EnglishFirst::new(whisper.clone(), settings(set), Box::new(|| None));
    ears.ready(parakeet.clone());
    ears
}

fn wav(sample: i16) -> Vec<u8> {
    regent_speech::wav::encode(&AudioBuffer::new(vec![sample; 8000], 16_000, 1))
}

fn hears(ears: &EnglishFirst, hint: Option<&str>) -> String {
    ears.transcribe(&wav(3000), hint).unwrap()
}

#[test]
fn parakeet_hears_english_and_whisper_everything_else() {
    let (fast, whisper) = (says("fast"), says("whisper"));
    let unset = ears(&fast, &whisper, &[]);
    assert_eq!(hears(&unset, Some("en")), "fast");
    assert_eq!(hears(&unset, Some("en-US")), "fast");
    assert_eq!(hears(&unset, Some("ja")), "whisper");
    assert_eq!(hears(&unset, None), "whisper", "nobody said it is English");
    let pinned = ears(&fast, &whisper, &[("REGENT_WHISPER_LANG", "en")]);
    assert_eq!(hears(&pinned, None), "fast");
    let pinned = ears(&fast, &whisper, &[("REGENT_WHISPER_LANG", "tl")]);
    assert_eq!(hears(&pinned, Some("en")), "whisper", "the pin wins");
    let detect = ears(&fast, &whisper, &[("REGENT_WHISPER_LANG", "")]);
    assert_eq!(hears(&detect, Some("en")), "whisper", "asked to detect");
}

#[test]
fn choosing_whisper_or_one_of_its_sizes_keeps_whisper() {
    let (fast, whisper) = (says("fast"), says("whisper"));
    let only = ears(&fast, &whisper, &[("REGENT_CALL_ASR_MODEL", "whisper")]);
    assert_eq!(hears(&only, Some("en")), "whisper");
    let tiny = ears(&fast, &whisper, &[("REGENT_WHISPER_SIZE", "tiny")]);
    assert_eq!(hears(&tiny, Some("en")), "whisper");
    let own = ears(&fast, &whisper, &[("REGENT_WHISPER_DIR", "D:/tuned")]);
    assert_eq!(hears(&own, Some("en")), "whisper");
    let small = ears(&fast, &whisper, &[("REGENT_WHISPER_SIZE", "small")]);
    assert_eq!(hears(&small, Some("en")), "fast", "small is the default");
}

#[test]
fn whisper_checks_a_turn_parakeet_heard_nothing_in() {
    let (blank, whisper) = (says(" "), says("cold water"));
    let ears = ears(&blank, &whisper, &[]);
    assert_eq!(hears(&ears, Some("en")), "cold water");
    // Silence has nothing to check, and must not load Whisper to say so.
    assert_eq!(ears.transcribe(&wav(0), Some("en")).unwrap(), "");
    assert_eq!(whisper.1.load(SeqCst), 1);
}

/// "Hey Regent" listens all day. Every knock and every fan went through Whisper
/// too: 15 seconds of processor time for one noise (2026-12-28).
#[test]
fn a_noise_in_the_room_is_not_checked_by_whisper() {
    let (blank, whisper) = (says(" "), says("Thank you."));
    let ears = ears(&blank, &whisper, &[]);
    assert_eq!(ears.glance(&wav(3000), Some("en")).unwrap(), "");
    assert_eq!(whisper.1.load(SeqCst), 0);
    // Another language is Whisper's to hear, here as well.
    let heard = ears.glance(&wav(3000), Some("ja")).unwrap();
    assert_eq!(heard, "Thank you.");
}

#[test]
fn only_an_english_parakeet_listens_all_day() {
    struct Thrifty(Arc<Says>);
    impl AsrEngine for Thrifty {
        fn transcribe(&self, _: &[u8], _: Option<&str>) -> Result<String, String> {
            unreachable!()
        }
        fn all_day(&self) -> Option<Engine> {
            Some(self.0.clone())
        }
    }
    let ears = |set| EnglishFirst::new(says("whisper"), settings(set), Box::new(|| None));
    let none = ears(&[]);
    assert!(none.all_day().is_none(), "Whisper has no such ear");
    let other = ears(&[("REGENT_WHISPER_LANG", "tl")]);
    for ears in [&none, &other] {
        ears.ready(Arc::new(Thrifty(says("hey"))));
    }
    assert!(none.all_day().is_some());
    assert!(other.all_day().is_none(), "the pin wins");
}

#[test]
fn a_missing_model_is_fetched_once_behind_the_call() {
    let (go, wait) = std::sync::mpsc::channel::<()>();
    let (fetched, whisper) = (says("fast"), says("whisper"));
    let model: Engine = fetched;
    let ears = EnglishFirst::new(
        whisper.clone(),
        settings(&[]),
        Box::new(move || wait.recv().ok().map(|()| model)),
    );
    assert_eq!(hears(&ears, Some("ja")), "whisper");
    assert!(ears.fetch.lock().unwrap().is_some(), "not for Japanese");
    assert_eq!(hears(&ears, Some("en")), "whisper", "the turn didn't wait");
    assert_eq!(hears(&ears, Some("en")), "whisper");
    assert_eq!(whisper.2.load(SeqCst), 0);
    go.send(()).unwrap();
    for _ in 0..200 {
        if whisper.2.load(SeqCst) == 1 {
            break;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    assert_eq!(hears(&ears, Some("en")), "fast");
    assert_eq!(whisper.2.load(SeqCst), 1, "only one stays in memory");
}

#[test]
fn a_long_recording_is_heard_to_its_end() {
    let (fast, whisper) = (says("fast"), says("whisper"));
    let ears = ears(&fast, &whisper, &[]);
    let long = AudioBuffer::new(vec![3000; 16_000 * 60], 16_000, 1);
    let long = regent_speech::wav::encode(&long);
    let heard = ears.transcribe(&long, Some("en")).unwrap();
    assert_eq!(heard, "fast fast fast");
    let heard = ears.transcribe(&long, Some("ja")).unwrap();
    assert_eq!(heard, "whisper whisper whisper");
}

#[test]
fn a_quiet_voice_is_raised_and_silence_keeps_a_floor() {
    let peak = |s: &[f32]| s.iter().fold(0f32, |m, v| m.max(v.abs()));
    let voice: Vec<f32> = (0..1600).map(|i| (i as f32 * 0.3).sin() * 0.04).collect();
    let raised = level(&voice);
    assert!((0.85..=1.0).contains(&peak(&raised)), "{}", peak(&raised));
    assert_eq!(raised, level(&voice), "early and final audio must agree");
    let silence = level(&[0.0; 1600]);
    assert!(peak(&silence) > 0.001 && peak(&silence) < 0.01);
}

#[test]
fn a_model_that_took_the_server_down_twice_is_left_alone() {
    let dir = tempfile::tempdir().unwrap();
    // sherpa ends the process there: the mark stays, whatever cleans up.
    assert!(strike(dir.path()).is_ok());
    assert!(strike(dir.path()).is_ok());
    let why = strike(dir.path()).unwrap_err();
    assert!(why.contains(MARK), "{why}");
    std::fs::remove_file(dir.path().join(MARK)).unwrap();
    for _ in 0..3 {
        std::fs::remove_file(strike(dir.path()).unwrap()).unwrap();
    }
}

#[test]
fn both_leave_and_only_the_one_that_heard_last_comes_back() {
    let (fast, whisper) = (says("fast"), says("whisper"));
    let ears = ears(&fast, &whisper, &[]);
    ears.unload();
    assert_eq!([&fast, &whisper].map(|e| e.2.load(SeqCst)), [1, 1]);
    let back = || {
        ears.wake();
        [&fast, &whisper].map(|e| e.3.load(SeqCst))
    };
    assert_eq!(back(), [1, 0], "loaded at the start");
    hears(&ears, Some("ja"));
    assert_eq!(back(), [1, 1]);
    hears(&ears, Some("en"));
    assert_eq!(back(), [2, 1]);
}

/// Too little memory by then, say.
#[test]
fn whisper_hears_when_parakeet_does_not_come_back() {
    struct Gone;
    impl AsrEngine for Gone {
        fn transcribe(&self, _: &[u8], _: Option<&str>) -> Result<String, String> {
            Err("not now".into())
        }
    }
    let ears = EnglishFirst::new(says("whisper"), settings(&[]), Box::new(|| None));
    ears.ready(Arc::new(Gone));
    assert_eq!(hears(&ears, Some("en")), "whisper");
}
