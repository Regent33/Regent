use super::super::tests::{app, req};
use super::*;
use crate::infra::engines::{AsrEngine, TtsEngine};
use axum::Router;
use axum::body::Body;
use regent_kernel::AudioBuffer;
use std::sync::atomic::{AtomicUsize, Ordering::SeqCst};
use tower::ServiceExt;

const TEN: Duration = Duration::from_secs(600);

/// Counts how often it was put away and brought back.
#[derive(Default)]
struct Model(AtomicUsize, AtomicUsize);

impl AsrEngine for Model {
    fn transcribe(&self, _: &[u8], _: Option<&str>) -> Result<String, String> {
        Ok("hello".into())
    }
    fn unload(&self) {
        self.0.fetch_add(1, SeqCst);
    }
    fn wake(&self) {
        self.1.fetch_add(1, SeqCst);
    }
}

impl TtsEngine for Model {
    fn synthesize(&self, _: &str) -> Result<AudioBuffer, String> {
        Ok(AudioBuffer::new(vec![7], 16_000, 1))
    }
    fn unload(&self) {
        self.0.fetch_add(1, SeqCst);
    }
    fn wake(&self) {
        self.1.fetch_add(1, SeqCst);
    }
}

/// A server whose models (ears, voice) nobody has used for ten minutes.
async fn resting() -> (Router, Arc<AppState>, [Arc<Model>; 2]) {
    let (app, state) = app();
    let models = [Arc::new(Model::default()), Arc::new(Model::default())];
    let mut engines = state.engines.write().await;
    engines.asr = Some(models[0].clone());
    engines.tts = Some(models[1].clone());
    let all = engines.clone();
    drop(engines);
    state.rest.after(TEN, Instant::now() + TEN, || all.unload());
    assert_eq!(count(&models, |m| &m.0), [1, 1]);
    (app, state, models)
}

/// Started by nobody's voice: the models are away, and the first word wakes them.
#[tokio::test]
async fn a_server_that_just_started_rests_until_somebody_talks() {
    let (_, state) = app();
    let mut away = false;
    state.rest.now(|| away = true);
    assert!(away && state.rest.resting());
    assert!(state.rest.used(Instant::now()), "they should come back");
    assert!(!state.rest.resting());
}

fn count(models: &[Arc<Model>; 2], which: fn(&Model) -> &AtomicUsize) -> [usize; 2] {
    [0, 1].map(|i| which(&models[i]).load(SeqCst))
}

async fn ask(app: &Router, method: &str, path: &str, token: &str) -> serde_json::Value {
    let request = req(method, path)
        .header("x-call-token", token)
        .header("content-type", "application/json")
        .body(Body::from("{}"))
        .unwrap();
    let reply = app.clone().oneshot(request).await.unwrap();
    let body = axum::body::to_bytes(reply.into_body(), 100_000);
    serde_json::from_slice(&body.await.unwrap()).unwrap_or_default()
}

#[test]
fn the_models_leave_after_the_limit_and_not_before() {
    let rest = Rest::default();
    let start = Instant::now();
    assert!(!rest.used(start), "they were never away");
    let away = AtomicUsize::new(0);
    let look = |after| {
        rest.after(TEN, start + after, || {
            away.fetch_add(1, SeqCst);
        });
        away.load(SeqCst)
    };
    assert_eq!(look(TEN - LOOK), 0);
    assert_eq!(look(TEN), 1);
    assert_eq!(look(TEN + LOOK), 2, "one that loaded meanwhile goes too");
    assert!(rest.used(start + TEN * 2), "back for the next caller");
    assert!(!rest.used(start + TEN * 2), "and only once");
    assert_eq!(look(TEN * 3 - LOOK), 2, "counted from the last use");
}

#[tokio::test]
async fn looking_at_the_health_is_no_use_and_everything_still_says_ready() {
    let (app, state, models) = resting().await;
    for path in ["/health", "/v1/models", "/", "/call"] {
        ask(&app, "GET", path, "sekrit").await;
    }
    ask(&app, "POST", "/call/session", "guess").await;
    let health = ask(&app, "GET", "/health", "").await;
    for key in ["asr", "tts", "warm", "resting"] {
        assert_eq!(health[key], true, "{key}");
    }
    assert!(state.rest.resting());
    assert_eq!(count(&models, |m| &m.1), [0, 0]);
}

#[tokio::test]
async fn the_first_sign_of_a_caller_brings_them_back_once() {
    for path in [
        "/call/session",
        "/call/prepare",
        "/call/ahead",
        "/call/live/ready?model=x",
        "/v1/audio/speech",
    ] {
        let (app, state, models) = resting().await;
        ask(&app, "POST", path, "sekrit").await;
        ask(&app, "POST", path, "sekrit").await;
        // The voice too, unless a live model is picked on this computer.
        for _ in 0..200 {
            if count(&models, |m| &m.1)[0] == 1 {
                break;
            }
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
        assert_eq!(count(&models, |m| &m.1)[0], 1, "{path}");
        assert!(count(&models, |m| &m.1)[1] <= 1, "{path}");
        assert!(!state.rest.resting(), "{path}");
    }
}

/// "Hey Regent" asks at every sound in the room, all day. It has an ear of its
/// own, and the models of a call leave memory all the same.
#[tokio::test]
async fn hey_regent_keeps_only_his_own_ear_awake() {
    /// Its model, and whether it has an ear for all day.
    struct Ears(Arc<Model>, bool);
    impl AsrEngine for Ears {
        fn transcribe(&self, _: &[u8], _: Option<&str>) -> Result<String, String> {
            assert!(!self.1, "the ear of a call was asked");
            Ok("hello".into())
        }
        fn on_this_computer(&self) -> Option<Arc<dyn AsrEngine>> {
            Some(Arc::new(Ears(Arc::clone(&self.0), self.1)))
        }
        fn all_day(&self) -> Option<Arc<dyn AsrEngine>> {
            self.1.then(|| self.0.clone() as Arc<dyn AsrEngine>)
        }
        fn wake(&self) {
            AsrEngine::wake(&*self.0);
        }
    }
    // Without such an ear the one that hears stays: read from disk again at
    // every sound, it would cost more than it saves.
    for own in [true, false] {
        let (app, state, models) = resting().await;
        state.engines.write().await.asr = Some(Arc::new(Ears(models[0].clone(), own)));
        ask(&app, "POST", "/call/wake", "guess").await;
        assert!(state.rest.resting(), "a stranger is no use");
        let heard = ask(&app, "POST", "/call/wake", "sekrit").await;
        assert_eq!(heard["wake"], false, "{heard}");
        assert_eq!(state.rest.resting(), own);
    }
}

/// Butler sends its camera's state and Regent anywhere its screen's while a
/// call is open, also when nobody says a word.
#[tokio::test]
async fn an_open_call_is_never_put_to_rest() {
    let (app, state) = app();
    for beat in ["/call/camera", "/call/screen", "/call/frame"] {
        let before = Instant::now();
        ask(&app, "POST", beat, "sekrit").await;
        state
            .rest
            .after(TEN, before + TEN, || panic!("{beat} was no use"));
    }
}

#[test]
fn the_setting_is_in_minutes_and_zero_is_never() {
    let of = |saved: &str| limit(Some(saved.to_owned()));
    assert_eq!(limit(None), Some(TEN / 2));
    assert_eq!(of("soon"), Some(TEN / 2));
    assert_eq!(of(" 30 "), Some(TEN * 3));
    assert_eq!(of("0.5"), Some(Duration::from_secs(30)));
    for never in ["0", "-1", "inf", "NaN"] {
        assert_eq!(of(never), None, "{never}");
    }
}
