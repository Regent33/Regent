use super::*;
use crate::domain::export::VideoCodec;
use crate::infra::browser::discover_browser;
use crate::infra::ffmpeg_path::resolve_ffmpeg;
use crate::infra::probe_run::sample_alpha;
use std::path::Path;

/// A moving box, 640x360 at 30 fps for 2 s: 60 frames.
fn composition(dir: &Path, kind_json: &str) {
    std::fs::write(dir.join("composition.json"), kind_json).unwrap();
    std::fs::write(
        dir.join("index.html"),
        "<!doctype html><style>body{margin:0;background:#123}\
         div{width:40px;height:40px;background:#fc0;animation:m 2s linear forwards}\
         @keyframes m{to{transform:translateX(560px)}}</style><div></div>",
    )
    .unwrap();
}

fn ready() -> bool {
    if discover_browser().is_err() || resolve_ffmpeg().is_none() {
        eprintln!("skipped: needs a browser and ffmpeg");
        return false;
    }
    true
}

const MOTION: &str = r#"{"kind":"motion","width":640,"height":360,"fps":30,"duration_s":2}"#;

#[tokio::test(flavor = "multi_thread")]
async fn a_two_second_mp4_renders() {
    let _env = crate::infra::test_support::env_read().await;
    if !ready() {
        return;
    }
    let (src, dst) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    composition(src.path(), MOTION);
    let out = dst.path().join("clip.mp4");
    let steps = std::sync::Mutex::new(Vec::new());
    let report = render_progress(
        src.path(),
        ExportFormat::Mp4(VideoCodec::H264),
        &out,
        false,
        &|f| steps.lock().unwrap().push(f),
    )
    .await
    .expect("renders");
    let steps = steps.into_inner().unwrap();
    assert!(steps.len() > 2 && steps.windows(2).all(|pair| pair[0] < pair[1]));
    assert!(steps.last().is_some_and(|p| *p == 0.9));
    assert_eq!(report.frames, 60);
    let p = report.probe.as_ref().expect("probed");
    assert_eq!(
        (p.codec.as_str(), p.width, p.height, p.frames),
        ("h264", 640, 360, 60)
    );
    assert_eq!(p.fps, 30.0);
    assert_eq!(report.path, out);
    assert!(std::fs::metadata(&out).unwrap().len() > 1000);
    assert!(report.blocked.is_empty() && report.page_errors.is_empty());
    // The file decodes to the end.
    let decode = std::process::Command::new(resolve_ffmpeg().unwrap())
        .args(["-v", "error", "-i"])
        .arg(&out)
        .args(["-vf", "crop=640:2:0:20,format=gray", "-f", "rawvideo", "-"])
        .output()
        .unwrap();
    assert!(
        decode.status.success(),
        "{}",
        String::from_utf8_lossy(&decode.stderr)
    );
    // Every captured frame must show the box at its own virtual time.
    assert_eq!(decode.stdout.len(), 60 * 1280);
    for (i, frame) in decode.stdout.as_chunks::<1280>().0.iter().enumerate() {
        let actual = frame[..640]
            .iter()
            .position(|v| *v > 128)
            .expect("visible box");
        let expected = (i * 560 + 30) / 60;
        assert!(
            actual.abs_diff(expected) <= 2,
            "frame {i}: {actual} vs {expected}"
        );
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn an_existing_output_is_never_overwritten() {
    let (src, dst) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    composition(src.path(), MOTION);
    let out = dst.path().join("clip.mp4");
    std::fs::write(&out, b"mine").unwrap();
    let err = render(src.path(), ExportFormat::Mp4(VideoCodec::H264), &out)
        .await
        .unwrap_err()
        .to_string();
    assert!(err.contains("already exists"), "{err}");
    assert_eq!(std::fs::read(&out).unwrap(), b"mine");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_png_sequence_is_written_without_ffmpeg() {
    let _env = crate::infra::test_support::env_read().await;
    if discover_browser().is_err() {
        eprintln!("skipped: no browser");
        return;
    }
    let (src, dst) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    composition(
        src.path(),
        r#"{"kind":"motion","width":64,"height":48,"fps":10,"duration_s":0.5}"#,
    );
    let out = dst.path().join("frames");
    let report = render(src.path(), ExportFormat::PngSequence, &out)
        .await
        .unwrap();
    assert_eq!(report.frames, 5);
    let names: Vec<_> = std::fs::read_dir(&out)
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    assert_eq!(names.len(), 5);
    assert!(out.join("frame_00001.png").is_file() && out.join("frame_00005.png").is_file());
}

#[tokio::test(flavor = "multi_thread")]
async fn a_bad_audio_file_fails_before_any_browser_starts() {
    let (src, dst) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    composition(
        src.path(),
        r#"{"kind":"motion","width":64,"height":48,"fps":10,"duration_s":1,"audio":[{"file":"nope.mp3"}]}"#,
    );
    let err = render(
        src.path(),
        ExportFormat::Mp4(VideoCodec::H264),
        &dst.path().join("a.mp4"),
    )
    .await
    .unwrap_err()
    .to_string();
    assert!(err.contains("nope.mp3"), "{err}");
}

#[tokio::test(flavor = "multi_thread")]
async fn transparent_mov_and_webm_are_verified_and_really_transparent() {
    let _env = crate::infra::test_support::env_read().await;
    if !ready() {
        return;
    }
    let (src, dst) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    composition(
        src.path(),
        r#"{"kind":"motion","width":128,"height":72,"fps":10,"duration_s":1,"transparent":true}"#,
    );
    // The page sets its own background; clear it so the corners stay transparent.
    let html = std::fs::read_to_string(src.path().join("index.html")).unwrap();
    std::fs::write(
        src.path().join("index.html"),
        html.replace("background:#123", "background:none"),
    )
    .unwrap();
    for (fmt, name) in [(ExportFormat::Mov, "a.mov"), (ExportFormat::Webm, "a.webm")] {
        let out = dst.path().join(name);
        let report = render(src.path(), fmt, &out)
            .await
            .unwrap_or_else(|e| panic!("{name}: {e}"));
        let p = report.probe.unwrap();
        assert!(p.alpha, "{name}: {p:?}");
        assert!(
            sample_alpha(&out, 0.5).await.unwrap(),
            "{name} has no transparent pixel"
        );
    }
}
