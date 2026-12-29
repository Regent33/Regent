use super::*;
use crate::infra::browser::discover_browser;
use std::path::PathBuf;
use std::time::Instant;

fn fixture(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(name)
}

/// The fixture opened in a browser, or `None` (skipped) when there is no browser.
async fn open(dir: &std::path::Path) -> Option<Result<PageSession, MediaError>> {
    if discover_browser().is_err() {
        eprintln!("skipped: no Chrome/Edge/Chromium found");
        return None;
    }
    let comp = Composition::load(dir).unwrap();
    Some(PageSession::open(dir, &comp).await)
}

fn event(method: &str) -> Event {
    Event {
        session: None,
        method: method.into(),
        params: serde_json::json!({}),
    }
}

/// A flood of events (a page logging in a loop) makes the watcher lag. It
/// must carry on, or the load is never seen and the page "never loads".
#[tokio::test]
async fn the_watcher_carries_on_after_a_flood_of_events() {
    let (tx, rx) = broadcast::channel(4);
    let loaded = Arc::new(Notify::new());
    let watcher = watch(rx, Arc::default(), loaded.clone());
    // More than the channel holds before the watcher has run once: it lags.
    for _ in 0..10 {
        tx.send(event("Page.frameNavigated")).unwrap();
    }
    tx.send(event("Page.loadEventFired")).unwrap();
    let seen = tokio::time::timeout(Duration::from_secs(5), loaded.notified()).await;
    watcher.abort();
    assert!(seen.is_ok(), "the load after the flood was never seen");
}

async fn left(s: &PageSession, id: &str) -> f64 {
    let js = format!("document.getElementById('{id}').getBoundingClientRect().left");
    s.eval(&js).await.unwrap().as_f64().unwrap()
}

#[tokio::test(flavor = "multi_thread")]
async fn css_and_raf_land_where_the_clock_says() {
    let _env = crate::infra::test_support::env_read().await;
    let Some(s) = open(&fixture("clock-css")).await else {
        return;
    };
    let s = s.expect("opens");
    s.seek(0.0).await.unwrap();
    s.seek(500.0).await.unwrap();
    let (a, b) = (left(&s, "a").await, left(&s, "b").await);
    assert!((a - 500.0).abs() <= 2.0, "css box at {a}");
    assert!((b - 500.0).abs() <= 2.0, "rAF box at {b}");
    // Time is the clock's, not the wall's: 1.5 s later is exactly 1.5 s.
    s.seek(1500.0).await.unwrap();
    assert!((left(&s, "a").await - 1000.0).abs() <= 2.0);
    assert!((left(&s, "b").await - 1500.0).abs() <= 2.0);
}

#[tokio::test(flavor = "multi_thread")]
async fn an_animation_added_at_two_seconds_starts_at_two_seconds() {
    let _env = crate::infra::test_support::env_read().await;
    let Some(s) = open(&fixture("clock-late")).await else {
        return;
    };
    let s = s.expect("opens");
    s.seek(0.0).await.unwrap();
    s.seek(1000.0).await.unwrap();
    assert_eq!(left(&s, "box").await, 0.0, "not started at 1 s");
    // 2.033 s is a frame that falls after the 2 s timer: it began at 2.000 s.
    s.seek(2033.0).await.unwrap();
    let at = left(&s, "box").await;
    assert!((at - 33.0).abs() <= 2.0, "33 ms in, got {at}");
    s.seek(2500.0).await.unwrap();
    let at = left(&s, "box").await;
    assert!((at - 500.0).abs() <= 2.0, "500 ms in, got {at}");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_video_added_at_two_seconds_is_seeked_from_its_birth() {
    let _env = crate::infra::test_support::env_read().await;
    let Some(ffmpeg) = crate::resolve_ffmpeg() else {
        eprintln!("skipped: no ffmpeg");
        return;
    };
    let dir = tempfile::tempdir().unwrap();
    let made = std::process::Command::new(ffmpeg)
        .args([
            "-v",
            "error",
            "-f",
            "lavfi",
            "-i",
            "testsrc=size=160x90:rate=10:duration=3",
        ])
        .args(["-c:v", "libvpx", "-y"])
        .arg(dir.path().join("v.webm"))
        .status()
        .unwrap();
    assert!(made.success());
    std::fs::write(
        dir.path().join("composition.json"),
        r#"{"kind":"motion","width":320,"height":180,"fps":10,"duration_s":4}"#,
    )
    .unwrap();
    std::fs::write(
        dir.path().join("index.html"),
        r#"<!doctype html><script>setTimeout(() => {
          const v = document.createElement('video'); v.id = 'v'; v.muted = true;
          v.src = 'v.webm'; document.body.appendChild(v); }, 2000);</script>"#,
    )
    .unwrap();
    let Some(s) = open(dir.path()).await else {
        return;
    };
    let s = s.expect("opens");
    s.seek(0.0).await.unwrap();
    s.seek(2000.0).await.unwrap();
    s.seek(2500.0).await.unwrap();
    let t = s
        .eval("document.getElementById('v').currentTime")
        .await
        .unwrap();
    assert!((t.as_f64().unwrap() - 0.5).abs() < 0.15, "video at {t}");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_page_that_throws_fails_fast_with_its_message() {
    let _env = crate::infra::test_support::env_read().await;
    let start = Instant::now();
    let Some(result) = open(&fixture("throws")).await else {
        return;
    };
    let err = result
        .err()
        .expect("a throwing page must not open")
        .to_string();
    assert!(err.contains("boom from the page"), "{err}");
    assert!(start.elapsed().as_secs() < 35, "took {:?}", start.elapsed());
}

/// A blocked or missing `<video>` used to cost 2 s of real time per frame
/// (20 minutes for 10 s at 60 fps) and render blank. Now it fails at once.
#[tokio::test(flavor = "multi_thread")]
async fn a_video_that_cannot_load_fails_fast_and_is_named() {
    let _env = crate::infra::test_support::env_read().await;
    let dir = tempfile::tempdir().unwrap();
    let write = |name: &str, text: &str| std::fs::write(dir.path().join(name), text).unwrap();
    write(
        "composition.json",
        r#"{"kind":"motion","width":320,"height":180,"fps":10,"duration_s":2}"#,
    );
    write(
        "index.html",
        r#"<!doctype html><video src="https://example.com/a.mp4"></video><video src="missing.webm"></video>"#,
    );
    let start = Instant::now();
    let Some(result) = open(dir.path()).await else {
        return;
    };
    let err = result
        .err()
        .expect("a page with a dead video must not open");
    let err = err.to_string();
    assert!(err.contains("https://example.com/a.mp4"), "{err}");
    assert!(err.contains("missing.webm"), "{err}");
    assert!(start.elapsed().as_secs() < 40, "took {:?}", start.elapsed());

    // A video added later fails the first seek that shows it.
    write(
        "index.html",
        r#"<!doctype html><script>setTimeout(() => { const v = document.createElement('video');
          v.src = 'gone.webm'; document.body.appendChild(v); }, 1000);</script>"#,
    );
    let s = open(dir.path())
        .await
        .unwrap()
        .expect("opens: no video yet");
    s.seek(0.0).await.unwrap();
    let start = Instant::now();
    let err = s.seek(1000.0).await.expect_err("the seek must fail");
    assert!(err.to_string().contains("gone.webm"), "{err}");
    assert!(start.elapsed().as_secs() < 5, "took {:?}", start.elapsed());
}

#[tokio::test(flavor = "multi_thread")]
async fn a_transparent_composition_captures_alpha_zero() {
    let _env = crate::infra::test_support::env_read().await;
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(
        dir.path().join("composition.json"),
        r#"{"kind":"mockup","width":64,"height":48,"transparent":true}"#,
    )
    .unwrap();
    std::fs::write(
        dir.path().join("index.html"),
        "<!doctype html><body style='margin:0'><div style='margin:20px;width:24px;height:8px;background:red'></div>",
    )
    .unwrap();
    let Some(s) = open(dir.path()).await else {
        return;
    };
    let s = s.expect("opens");
    s.seek(0.0).await.unwrap();
    let png = s.capture_png().await.unwrap();
    let img = image::load_from_memory(&png).unwrap().to_rgba8();
    assert_eq!((img.width(), img.height()), (64, 48));
    assert_eq!(img.get_pixel(0, 0).0[3], 0, "corner must be transparent");
    assert_eq!(
        img.get_pixel(30, 24).0,
        [255, 0, 0, 255],
        "the box stays opaque"
    );
}

/// Critic M6: a load that runs out of time is the page's fault only when the
/// page threw. A bare timeout is a slow or busy machine, which must never take
/// a good write back or send the model to fix a page that is fine.
#[test]
fn a_bare_load_timeout_is_the_machine_not_the_page() {
    let bare = load_timeout(&[], String::new());
    assert!(matches!(bare, MediaError::Browser(_)), "{bare}");
    let threw = load_timeout(&["boom".to_owned()], "; page errors: boom".to_owned());
    assert!(matches!(threw, MediaError::Page(_)), "{threw}");
    assert!(threw.to_string().contains("boom"));
}
