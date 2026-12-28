//! The clock's wider contract: a timeline may be a function, `Math.random`
//! repeats, a `<video>` takes `data-from` and `data-rate` and lands on its own
//! frame, WebGL reaches the capture, and a page can't fetch its own files.
//! Browser-gated (and ffmpeg-gated for clips): skipped without them.

use super::*;
use crate::application::import::import_assets;
use crate::infra::browser::discover_browser;
use std::path::Path;

pub(super) fn browser() -> bool {
    let found = discover_browser().is_ok();
    if !found {
        eprintln!("skipped: no Chrome/Edge/Chromium found");
    }
    found
}

/// A folder with `index.html` and a motion composition (`extra` JSON fields).
pub(super) fn page(html: &str, extra: &str) -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    let comp =
        format!(r#"{{"kind":"motion","width":64,"height":48,"fps":30,"duration_s":2{extra}}}"#);
    std::fs::write(dir.path().join("composition.json"), comp).unwrap();
    std::fs::write(dir.path().join("index.html"), html).unwrap();
    dir
}

pub(super) async fn session(dir: &Path) -> PageSession {
    let comp = Composition::load(dir).unwrap();
    PageSession::open(dir, &comp).await.expect("opens")
}

#[tokio::test(flavor = "multi_thread")]
async fn a_function_timeline_gets_seconds_both_ways() {
    let _env = crate::infra::test_support::env_read().await;
    if !browser() {
        return;
    }
    let dir = page(
        "<script>window.__regentTimelines = [t => { window.seen = t }]</script>",
        "",
    );
    let s = session(dir.path()).await;
    s.seek(1500.0).await.unwrap();
    assert_eq!(s.eval("window.seen").await.unwrap(), 1.5);
    s.seek(500.0).await.unwrap();
    assert_eq!(s.eval("window.seen").await.unwrap(), 0.5);
}

#[tokio::test(flavor = "multi_thread")]
async fn an_object_timeline_still_gets_pause_and_seek() {
    let _env = crate::infra::test_support::env_read().await;
    if !browser() {
        return;
    }
    let html = "<script>window.tl = {paused: 0, at: -1, pause() { this.paused++ }, \
                seek(s) { this.at = s }}; window.__regentTimelines = [tl]</script>";
    let dir = page(html, "");
    let s = session(dir.path()).await;
    s.seek(1000.0).await.unwrap();
    let got = s.eval("[tl.paused > 0, tl.at]").await.unwrap();
    assert_eq!(got, serde_json::json!([true, 1]));
}

const RANDOM: &str = "<script>window.r = [Math.random(), Math.random(), Math.random()]</script>";

async fn draws(extra: &str) -> serde_json::Value {
    let dir = page(RANDOM, extra);
    session(dir.path()).await.eval("window.r").await.unwrap()
}

#[tokio::test(flavor = "multi_thread")]
async fn math_random_repeats_between_two_sessions() {
    let _env = crate::infra::test_support::env_read().await;
    if !browser() {
        return;
    }
    let (a, b) = (draws("").await, draws("").await);
    assert_eq!(a, b, "the same numbers both times");
    assert_ne!(a[0], a[1], "and still a sequence");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_seed_changes_the_sequence() {
    let _env = crate::infra::test_support::env_read().await;
    if !browser() {
        return;
    }
    let (one, seven) = (draws(r#","seed":1"#).await, draws(r#","seed":7"#).await);
    assert_eq!(one, draws("").await, "the default seed is 1");
    assert_ne!(one, seven);
}

/// A 2 s clip at 30 fps whose frame n is grey level 4n, brought in the way
/// `create_project` brings a clip (an all-intra proxy). `None`: no ffmpeg.
pub(super) async fn grey_clip(dir: &Path) -> Option<()> {
    let ffmpeg = crate::resolve_ffmpeg().filter(|_| crate::resolve_ffprobe().is_some());
    let Some(ffmpeg) = ffmpeg else {
        eprintln!("skipped: needs ffmpeg and ffprobe");
        return None;
    };
    let src = dir.join("grey.mkv");
    let made = std::process::Command::new(ffmpeg)
        .args(["-v", "error", "-y", "-f", "lavfi", "-i"])
        .arg("color=c=black:s=64x48:r=30:d=2,format=rgb24,geq=r='4*N':g='4*N':b='4*N'")
        .args(["-c:v", "ffv1"])
        .arg(&src)
        .status()
        .unwrap();
    assert!(made.success());
    let comp = Composition::load(dir).unwrap();
    let scratch = tempfile::tempdir().unwrap();
    let list = [("assets/clip.mp4".to_owned(), src)];
    let got = import_assets(&list, &comp, scratch.path(), false, None)
        .await
        .unwrap();
    std::fs::create_dir_all(dir.join("assets")).unwrap();
    std::fs::rename(&got[0].file, dir.join("assets/clip.mp4")).unwrap();
    Some(())
}

pub(super) async fn grey_at(s: &PageSession, ms: f64) -> u8 {
    s.seek(ms).await.unwrap();
    let png = s.capture_png().await.unwrap();
    image::load_from_memory(&png)
        .unwrap()
        .to_rgb8()
        .get_pixel(32, 24)
        .0[1]
}

const CLIP: &str = "<body style='margin:0'><video src='assets/clip.mp4' muted \
    style='display:block;width:64px;height:48px'";

#[tokio::test(flavor = "multi_thread")]
async fn a_clip_frame_lands_on_its_own_frame() {
    let _env = crate::infra::test_support::env_read().await;
    if !browser() {
        return;
    }
    let dir = page(&format!("{CLIP}></video>"), "");
    if grey_clip(dir.path()).await.is_none() {
        return;
    }
    let s = session(dir.path()).await;
    for n in [0u32, 1, 29, 59] {
        let got = grey_at(&s, f64::from(n) * 1000.0 / 30.0).await;
        assert!(
            i32::from(got).abs_diff(4 * n as i32) <= 2,
            "frame {n}: grey {got}"
        );
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn data_from_and_data_rate_shift_the_clip() {
    let _env = crate::infra::test_support::env_read().await;
    if !browser() {
        return;
    }
    let dir = page(
        &format!("{CLIP} data-from='0.5' data-rate='2'></video>"),
        "",
    );
    if grey_clip(dir.path()).await.is_none() {
        return;
    }
    let s = session(dir.path()).await;
    // 0.1 s in at twice the speed from 0.5 s: the clip's 0.7 s, frame 21.
    let got = grey_at(&s, 100.0).await;
    assert!(i32::from(got).abs_diff(84) <= 2, "grey {got}");
}

#[tokio::test(flavor = "multi_thread")]
async fn webgl_pixels_reach_the_capture() {
    let _env = crate::infra::test_support::env_read().await;
    if !browser() {
        return;
    }
    let html = "<body style='margin:0'><canvas width=64 height=48></canvas><script>\
        const gl = document.querySelector('canvas').getContext('webgl', {preserveDrawingBuffer: true});\
        window.hasGl = !!gl;\
        window.__regentTimelines = [t => { if (gl) { gl.clearColor(1, 0, 0, 1); gl.clear(gl.COLOR_BUFFER_BIT) } }];\
        </script>";
    let dir = page(html, "");
    let comp = Composition::load(dir.path()).unwrap();
    let s = match PageSession::open(dir.path(), &comp).await {
        Err(e) if e.to_string().contains("no WebGL") => {
            eprintln!("skipped: this machine's browser has no WebGL");
            return;
        }
        other => other.expect("opens"),
    };
    assert_eq!(s.eval("window.hasGl").await.unwrap(), true);
    s.seek(0.0).await.unwrap();
    let png = s.capture_png().await.unwrap();
    let px = image::load_from_memory(&png)
        .unwrap()
        .to_rgb8()
        .get_pixel(10, 10)
        .0;
    assert_eq!(px, [255, 0, 0], "the WebGL clear colour is in the frame");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_page_cannot_fetch_its_own_json_so_the_skill_inlines_it() {
    let _env = crate::infra::test_support::env_read().await;
    if !browser() {
        return;
    }
    let html = "<script>window.got = fetch('data.json').then(r => r.json()).then(() => 'read', () => 'refused')</script>";
    let dir = page(html, "");
    std::fs::write(dir.path().join("data.json"), "{}").unwrap();
    let s = session(dir.path()).await;
    assert_eq!(s.eval("window.got").await.unwrap(), "refused");
}
