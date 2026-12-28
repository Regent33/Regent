//! Phone footage (critic I4): a clip stored sideways with a rotation, and a
//! variable-rate clip. Probe reports the size shown and the real length; the
//! cut-out and the proxy honour both. Clips are made by ffmpeg at test time.

use super::{left_half, make, ready};
use crate::application::import::import_assets;
use crate::application::matte_pipe::pipe;
use crate::application::matte_run::encode_args;
use crate::domain::composition::Composition;
use crate::domain::export::ExportFormat;
use crate::domain::matte::Keep;
use crate::infra::probe_run::{probe, sample_alpha};
use std::path::Path;
use std::time::Duration;

/// A 64x48 clip with sound, stored with a 90 degree turn: shown 48x64.
fn rotated(dir: &Path) -> std::path::PathBuf {
    let flat = dir.join("flat.mp4");
    let video = ["-f", "lavfi", "-i", "testsrc=size=64x48:rate=10:duration=1"];
    let tone = ["-f", "lavfi", "-i", "sine=duration=1", "-shortest"];
    make(
        &[&video[..], &tone, &["-pix_fmt", "yuv420p"]].concat(),
        &flat,
    );
    let turned = dir.join("turned.mp4");
    let flat = flat.to_string_lossy().into_owned();
    make(
        &["-display_rotation:v:0", "90", "-i", &flat, "-c", "copy"],
        &turned,
    );
    turned
}

/// One second at 30 fps, then one at 60: 90 frames over 2 s.
fn variable_rate(dir: &Path) -> std::path::PathBuf {
    let out = dir.join("vfr.mkv");
    let graph = "testsrc=size=64x48:rate=30:duration=1,settb=1/600[a];\
                 testsrc=size=64x48:rate=60:duration=1,settb=1/600[b];[a][b]concat=n=2:v=1:a=0";
    make(
        &[
            "-filter_complex",
            graph,
            "-fps_mode",
            "passthrough",
            "-c:v",
            "libx264",
        ],
        &out,
    );
    out
}

async fn cut_out(clip: &Path, out: &Path) -> crate::domain::probe::ProbeReport {
    let p = probe(clip).await.unwrap();
    let args = encode_args(clip, out, &p, ExportFormat::Webm, false)
        .await
        .unwrap();
    let limit = Duration::from_secs(60);
    pipe(
        clip,
        &p,
        args,
        Keep::Subject,
        None,
        vec![left_half(&p)],
        limit,
    )
    .unwrap();
    probe(out).await.unwrap()
}

#[tokio::test(flavor = "multi_thread")]
async fn a_rotated_clip_is_cut_out_at_the_size_it_is_shown() {
    let _env = crate::infra::test_support::env_read().await;
    if !ready() {
        return;
    }
    let dir = tempfile::tempdir().unwrap();
    let clip = rotated(dir.path());
    let p = probe(&clip).await.unwrap();
    assert_eq!((p.width, p.height), (48, 64), "the size shown, not stored");
    // Same byte count either way, so a wrong size used to pass scrambled.
    let made = cut_out(&clip, &dir.path().join("cut.webm")).await;
    assert_eq!(
        (made.width, made.height, made.frames),
        (48, 64, 10),
        "{made:?}"
    );
    assert!(made.alpha && made.has_audio, "{made:?}");
    assert!(
        sample_alpha(&dir.path().join("cut.webm"), 0.5)
            .await
            .unwrap()
    );
    // The proxy is turned too, so the page shows it upright.
    let comp = r#"{"kind":"motion","width":320,"height":180,"fps":10,"duration_s":1}"#;
    let list = [("assets/clip.mp4".to_owned(), clip)];
    let scratch = tempfile::tempdir().unwrap();
    let got = import_assets(
        &list,
        &Composition::parse(comp).unwrap(),
        scratch.path(),
        false,
        None,
    )
    .await
    .unwrap();
    let proxy = probe(&got[0].file).await.unwrap();
    assert_eq!((proxy.width, proxy.height), (48, 64), "{proxy:?}");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_variable_rate_clip_keeps_its_length() {
    let _env = crate::infra::test_support::env_read().await;
    if !ready() {
        return;
    }
    let dir = tempfile::tempdir().unwrap();
    let clip = variable_rate(dir.path());
    let p = probe(&clip).await.unwrap();
    // frames / 60 said 1.5 s: the picture ran fast and the sound was cut.
    assert!((p.duration_s() - 2.0).abs() < 0.05, "{p:?}");
    let made = cut_out(&clip, &dir.path().join("cut.webm")).await;
    assert!((made.duration_s() - 2.0).abs() < 0.1, "{made:?}");
    assert!(made.alpha, "{made:?}");
}

/// A damaged clip makes ffmpeg write thousands of complaints. Unread, they
/// fill its error pipe, ffmpeg stops, and the cut-out waited for ever.
#[tokio::test(flavor = "multi_thread")]
async fn a_damaged_clip_ends_instead_of_hanging() {
    let _env = crate::infra::test_support::env_read().await;
    if !ready() {
        return;
    }
    let dir = tempfile::tempdir().unwrap();
    let clip = dir.path().join("a.mp4");
    let scene = "testsrc=size=64x48:rate=30:duration=60";
    make(
        &["-f", "lavfi", "-i", scene, "-c:v", "libx264", "-g", "1"],
        &clip,
    );
    let p = probe(&clip).await.unwrap();
    let mut bytes = std::fs::read(&clip).unwrap();
    // The index sits at the end, so only the pictures are damaged.
    let pictures = bytes.len() * 8 / 10;
    bytes[2000..pictures]
        .iter_mut()
        .step_by(97)
        .for_each(|b| *b ^= 0x55);
    std::fs::write(&clip, bytes).unwrap();
    let out = dir.path().join("cut.webm");
    let args = encode_args(&clip, &out, &p, ExportFormat::Webm, false)
        .await
        .unwrap();
    let (tx, ended) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let limit = Duration::from_secs(60);
        let ran = pipe(
            &clip,
            &p,
            args,
            Keep::Subject,
            None,
            vec![left_half(&p)],
            limit,
        );
        let _ = tx.send(ran.is_ok());
    });
    assert!(
        ended.recv_timeout(Duration::from_secs(90)).is_ok(),
        "the cut-out hung"
    );
}
