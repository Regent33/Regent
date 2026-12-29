//! Critic I3: a clip in the page from load but shown at 2 s used to run from
//! load, so its picture was 2 s ahead of its sound (`start_s` 2, `from_s` the
//! in-point). `Regent.show` now starts the clip's clock when it shows it, and
//! the in-point holds until then. Browser- and ffmpeg-gated.

use super::clock_tests::{browser, grey_at, grey_clip, page, session};
use crate::infra::frames::SOUND_JS;

const PAGE: &str = "<head><script src='kit/regent.js'></script></head><body style='margin:0'>\
    <video id='v' src='assets/clip.mp4' muted data-from='0.5' \
    style='display:block;width:64px;height:48px'></video>\
    <script>Regent.show('#v', 2, undefined, 0.1)</script></body>";

#[tokio::test(flavor = "multi_thread")]
async fn a_clip_shown_at_two_seconds_starts_its_in_point_then() {
    let _env = crate::infra::test_support::env_read().await;
    if !browser() {
        return;
    }
    let dir = tempfile::tempdir().unwrap();
    let comp = r#"{"kind":"motion","width":64,"height":48,"fps":30,"duration_s":4}"#;
    std::fs::write(dir.path().join("composition.json"), comp).unwrap();
    std::fs::write(dir.path().join("index.html"), PAGE).unwrap();
    crate::infra::kit::install(dir.path()).unwrap();
    if grey_clip(dir.path()).await.is_none() {
        return;
    }
    let s = session(dir.path()).await;
    let clip_time = async |ms: f64| {
        s.seek(ms).await.unwrap();
        s.eval("document.getElementById('v').currentTime")
            .await
            .unwrap()
            .as_f64()
            .unwrap()
    };
    // Hidden at 1 s: the in-point holds.
    assert!((clip_time(1000.0).await - 0.5).abs() < 0.01);
    // Half a second after it is shown: the clip's 1.0 s, frame 30 (grey 120).
    assert!((clip_time(2500.0).await - 1.0).abs() < 0.01);
    let got = grey_at(&s, 2500.0).await;
    assert!(i32::from(got).abs_diff(120) <= 2, "grey {got}");
}

/// Critic M2: page sound runs before frame 0 in a video export only, so its
/// draws must not shift the frames'. Time zones and crypto repeat too.
#[tokio::test(flavor = "multi_thread")]
async fn page_sound_leaves_the_draws_and_the_clock_repeatable() {
    let _env = crate::infra::test_support::env_read().await;
    if !browser() {
        return;
    }
    let sound = "<script>window.__regentSound = async () => { Math.random(); Math.random(); \
                 return new OfflineAudioContext(1, 4800, 48000).startRendering(); }</script>";
    let (plain, with_sound) = (page(sound, ""), page(sound, ""));
    let (a, b) = (
        session(plain.path()).await,
        session(with_sound.path()).await,
    );
    let made = b.eval(&format!("({SOUND_JS})(120)")).await.unwrap();
    assert!(
        made.as_str().is_some_and(|w| w.len() > 44),
        "a WAV came back"
    );
    let draws = "[Math.random(), Math.random(), crypto.getRandomValues(new Uint32Array(2))[1]]";
    assert_eq!(a.eval(draws).await.unwrap(), b.eval(draws).await.unwrap());
    // Local time is UTC, whatever this machine's zone.
    let hour = a.eval("new Date(0).getHours()").await.unwrap();
    assert_eq!(hour, 0);
}
