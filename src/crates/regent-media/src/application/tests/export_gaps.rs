//! The audit's gaps (D2 Task 8): an H.265 MP4 and a GIF rendered from a
//! composition, and a motion's PDF as its one poster page. Browser- and
//! ffmpeg-gated: skipped, never failed, without them.

use super::tests::{MOTION, browser, make, no_progress};
use super::*;
use crate::application::render::render;
use crate::domain::export::{ExportFormat, VideoCodec};
use crate::infra::encoder::encoders;
use crate::infra::ffmpeg_path::resolve_ffmpeg;

/// A moving box at 320x180, 10 fps for 3 s: 30 frames.
const MOVING: &str = "<!doctype html><style>body{margin:0;background:#123}\
    div{width:40px;height:40px;background:#fc0;animation:m 3s linear forwards}\
    @keyframes m{to{transform:translateX(260px)}}</style><div></div>";

fn ready() -> bool {
    let ok = browser() && resolve_ffmpeg().is_some();
    if !ok {
        eprintln!("skipped: needs a browser and ffmpeg");
    }
    ok
}

#[tokio::test(flavor = "multi_thread")]
async fn an_h265_mp4_renders() {
    let _env = crate::infra::test_support::env_read().await;
    if !ready() {
        return;
    }
    if !encoders().await.unwrap().contains("libx265") {
        eprintln!("skipped: this ffmpeg has no libx265");
        return;
    }
    let home = tempfile::tempdir().unwrap();
    let p = make(home.path(), "hevc", MOVING, MOTION, &[]);
    let out = home.path().join("hevc.mp4");
    let report = render(&p.dir, ExportFormat::Mp4(VideoCodec::H265), &out)
        .await
        .expect("renders");
    let probe = report.probe.unwrap();
    assert_eq!(
        (probe.codec.as_str(), probe.frames),
        ("hevc", 30),
        "{probe:?}"
    );
    assert_eq!(probe.pix_fmt, "yuv420p");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_composition_renders_to_gif() {
    let _env = crate::infra::test_support::env_read().await;
    if !ready() {
        return;
    }
    let home = tempfile::tempdir().unwrap();
    let p = make(home.path(), "gif", MOVING, MOTION, &[]);
    let out = home.path().join("a.gif");
    let report = render(&p.dir, ExportFormat::Gif, &out)
        .await
        .expect("renders");
    let probe = report.probe.unwrap();
    assert_eq!(
        (probe.codec.as_str(), probe.width, probe.frames),
        ("gif", 320, 30),
        "{probe:?}"
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn a_motion_pdf_is_one_poster_page() {
    let _env = crate::infra::test_support::env_read().await;
    if !browser() {
        return;
    }
    let home = tempfile::tempdir().unwrap();
    let p = make(home.path(), "motion-pdf", MOVING, MOTION, &[]);
    let paths = export(&p, ProjectExport::Pdf, no_progress)
        .await
        .expect("exports");
    let pdf = String::from_utf8_lossy(&std::fs::read(&paths[0]).unwrap()).into_owned();
    let pages = regex::Regex::new(r"/Type\s*/Page[^s]").unwrap();
    assert_eq!(pages.find_iter(&pdf).count(), 1, "one poster page");
    // 320 x 180 CSS px is 240 x 135 pt.
    let page_box = regex::Regex::new(r"/MediaBox\s*\[\s*0\s+0\s+([\d.]+)\s+([\d.]+)").unwrap();
    let c = page_box.captures(&pdf).expect("a page box");
    let (w, h): (f64, f64) = (c[1].parse().unwrap(), c[2].parse().unwrap());
    assert!(
        (w - 240.0).abs() < 1.0 && (h - 135.0).abs() < 1.0,
        "{w}x{h}"
    );
}
