//! The cut-out step. Its pipes are proven with a fake matte (no model needed);
//! the real model runs in two `#[ignore]` tests the lead runs by hand.

use super::*;
use crate::domain::edit::EditOp;
use crate::domain::export::VideoCodec;
use crate::infra::ffmpeg_path::{resolve_ffmpeg, resolve_ffprobe};
use crate::infra::probe_run::sample_alpha;
use std::process::Command;

fn ready() -> bool {
    let ok = resolve_ffmpeg().is_some() && resolve_ffprobe().is_some();
    if !ok {
        eprintln!("skipped: needs ffmpeg and ffprobe");
    }
    ok
}

pub(super) fn make(args: &[&str], out: &Path) {
    let done = Command::new(resolve_ffmpeg().unwrap())
        .args(["-v", "error", "-y"])
        .args(args)
        .arg(out)
        .output()
        .unwrap();
    assert!(
        done.status.success(),
        "{}",
        String::from_utf8_lossy(&done.stderr)
    );
}

pub(super) fn job(keep: Keep, clean_plate: bool, model: &Path) -> MatteJob {
    MatteJob {
        keep,
        clean_plate,
        model: model.to_path_buf(),
    }
}

const MP4: ExportFormat = ExportFormat::Mp4(VideoCodec::H264);

#[test]
fn matte_refuses_an_mp4_unless_a_clean_plate_fills_the_hole() {
    let none = Path::new("none.onnx");
    let err = check(&job(Keep::Subject, false, none), MP4)
        .unwrap_err()
        .to_string();
    assert!(err.contains("mov or") && err.contains("webm"), "{err}");
    assert!(check(&job(Keep::Background, false, none), MP4).is_err());
    assert!(
        check(&job(Keep::Background, true, none), MP4).is_ok(),
        "opaque over the plate"
    );
    assert!(check(&job(Keep::Subject, false, none), ExportFormat::Webm).is_ok());
    assert!(check(&job(Keep::Subject, false, none), ExportFormat::Gif).is_err());
    let odd = check(&job(Keep::Subject, true, none), ExportFormat::Mov).unwrap_err();
    assert!(odd.to_string().contains("keep: background"), "{odd}");
}

#[tokio::test(flavor = "multi_thread")]
async fn without_a_model_matte_names_setup_matting() {
    let _env = crate::infra::test_support::env_read().await;
    if !ready() {
        return;
    }
    let dir = tempfile::tempdir().unwrap();
    let clip = dir.path().join("a.mp4");
    make(
        &["-f", "lavfi", "-i", "testsrc=size=64x48:rate=10:duration=1"],
        &clip,
    );
    let ops: Vec<EditOp> = serde_json::from_str(r#"[{"op":"matte","keep":"subject"}]"#).unwrap();
    let out = dir.path().join("cut.webm");
    let err =
        crate::application::edit_run::run_edit(&[clip], &ops, ExportFormat::Webm, &out, false)
            .await
            .unwrap_err()
            .to_string();
    assert!(err.contains("setup_matting"), "{err}");
    assert!(!out.exists());
}

#[tokio::test(flavor = "multi_thread")]
async fn clean_plate_is_the_median_of_the_clip() {
    let _env = crate::infra::test_support::env_read().await;
    if !ready() {
        return;
    }
    let dir = tempfile::tempdir().unwrap();
    let clip = dir.path().join("box.mkv");
    // A still blue background; a red box crosses it, never in one place long.
    let scene = "color=c=blue:s=64x48:r=10:d=3,drawbox=x='t*20':y=10:w=10:h=10:color=red:t=fill";
    make(&["-f", "lavfi", "-i", scene, "-c:v", "ffv1"], &clip);
    let p = probe(&clip).await.unwrap();
    let plate = clean_plate(&clip, &p).await.unwrap();
    let red = plate
        .as_chunks::<3>()
        .0
        .iter()
        .filter(|px| px[0] > 128)
        .count();
    assert_eq!(red, 0, "the box is gone from the plate");
    assert!(
        plate.as_chunks::<3>().0.iter().all(|px| px[2] > 200),
        "all background"
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn a_fake_matte_pipes_frames_through_and_keeps_alpha_and_sound() {
    let _env = crate::infra::test_support::env_read().await;
    if !ready() {
        return;
    }
    let dir = tempfile::tempdir().unwrap();
    let clip = dir.path().join("a.mp4");
    let video = ["-f", "lavfi", "-i", "testsrc=size=64x48:rate=10:duration=1"];
    let tone = [
        "-f",
        "lavfi",
        "-i",
        "sine=duration=1",
        "-shortest",
        "-pix_fmt",
        "yuv420p",
    ];
    make(&[&video[..], &tone].concat(), &clip);
    let p = probe(&clip).await.unwrap();
    let out = dir.path().join("cut.webm");
    let args = encode_args(&clip, &out, &p, ExportFormat::Webm, false)
        .await
        .unwrap();
    let limit = std::time::Duration::from_secs(60);
    pipe(
        &clip,
        &p,
        args,
        Keep::Subject,
        None,
        vec![left_half(&p), left_half(&p)],
        limit,
    )
    .unwrap();
    let made = probe(&out).await.unwrap();
    assert!(made.alpha && made.has_audio, "{made:?}");
    assert_eq!(made.frames, 10);
    assert!(
        sample_alpha(&out, 0.5).await.unwrap(),
        "the right half is see-through"
    );
}

/// A fake model: the left half of the frame (at the model's size) is the
/// "subject".
pub(super) fn left_half(p: &ProbeReport) -> super::super::matte_pipe::Model {
    let (mw, mh) = model_size(p.width, p.height);
    Box::new(move |rgb: &[u8]| {
        assert_eq!(
            rgb.len(),
            (mw * mh * 3) as usize,
            "a frame at the model's size"
        );
        Ok((0..mw * mh)
            .map(|i| if i % mw < mw / 2 { 255 } else { 0 })
            .collect())
    })
}

#[cfg(test)]
#[path = "matte_by_hand.rs"]
mod by_hand;
#[cfg(test)]
#[path = "matte_clips.rs"]
mod clips;
