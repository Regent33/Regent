//! The cut-out on the real model, run by hand: a person's clip loses its
//! background, and the speed gate. Both need the MODNet model.

use super::{job, make};
use crate::application::matte_run::run_matte;
use crate::domain::export::ExportFormat;
use crate::domain::matte::Keep;
use crate::infra::ffmpeg_path::resolve_ffmpeg;
use std::path::PathBuf;
use std::process::Command;
use std::time::Instant;

/// Where the lead's model is: `REGENT_MATTE_MODEL`, else the default install.
fn installed_model() -> PathBuf {
    if let Some(path) = std::env::var_os("REGENT_MATTE_MODEL") {
        return path.into();
    }
    let home = std::env::var_os("REGENT_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            let user = std::env::var_os("USERPROFILE").or_else(|| std::env::var_os("HOME"));
            PathBuf::from(user.unwrap_or_default()).join(".regent")
        });
    home.join(crate::infra::matte::MATTE_MODEL)
}

/// By hand: `REGENT_MATTE_CLIP` is a clip of a person in the middle of the
/// frame (the owner's own). Corners come out see-through, the centre opaque.
#[tokio::test(flavor = "multi_thread")]
#[ignore = "needs the MODNet model and REGENT_MATTE_CLIP"]
async fn a_person_clip_loses_its_background() {
    let clip = PathBuf::from(std::env::var_os("REGENT_MATTE_CLIP").expect("REGENT_MATTE_CLIP"));
    let dir = tempfile::tempdir().unwrap();
    let out = dir.path().join("person.webm");
    run_matte(
        &clip,
        &out,
        &job(Keep::Subject, false, &installed_model()),
        ExportFormat::Webm,
    )
    .await
    .unwrap();
    let frame = Command::new(resolve_ffmpeg().unwrap())
        .args(["-v", "error", "-c:v", "libvpx-vp9", "-ss", "0.5", "-i"])
        .arg(&out)
        .args([
            "-frames:v",
            "1",
            "-f",
            "image2pipe",
            "-c:v",
            "png",
            "-pix_fmt",
            "rgba",
            "-",
        ])
        .output()
        .unwrap();
    let img = image::load_from_memory(&frame.stdout).unwrap().to_rgba8();
    let (w, h) = img.dimensions();
    for (x, y) in [(2, 2), (w - 3, 2), (2, h - 3), (w - 3, h - 3)] {
        assert_eq!(img.get_pixel(x, y).0[3], 0, "corner {x},{y}");
    }
    assert_eq!(img.get_pixel(w / 2, h / 2).0[3], 255, "centre");
}

/// By hand: 10 s of 1080p30 (a moving picture) cut out in under 60 s, the
/// target SPEC.md sets. Record the time in the changelog.
#[tokio::test(flavor = "multi_thread")]
#[ignore = "speed gate: needs the MODNet model; run by hand"]
async fn matte_speed_gate_ten_seconds_of_1080p30() {
    let dir = tempfile::tempdir().unwrap();
    let clip = dir.path().join("hd.mp4");
    make(
        &[
            "-f",
            "lavfi",
            "-i",
            "testsrc2=size=1920x1080:rate=30:duration=10",
            "-pix_fmt",
            "yuv420p",
        ],
        &clip,
    );
    let out = dir.path().join("hd.webm");
    let started = Instant::now();
    run_matte(
        &clip,
        &out,
        &job(Keep::Subject, false, &installed_model()),
        ExportFormat::Webm,
    )
    .await
    .unwrap();
    let took = started.elapsed();
    eprintln!(
        "matte speed gate: 10 s of 1080p30 in {:.1} s",
        took.as_secs_f64()
    );
    assert!(took.as_secs() < 60, "{took:?}");
}
