//! Files in by path: a video becomes an all-intra proxy at the composition's
//! frame rate, transparency survives, variable-rate footage comes out
//! constant, and footage-sized caps hold. Clips are made by ffmpeg `lavfi` at
//! test time; tests that need ffmpeg skip without it.

use super::*;
use crate::application::project::{write, write_held_with};
use crate::infra::probe_run::sample_alpha;
use std::path::Path;
use std::process::Command;

const MB: u64 = 1024 * 1024;

fn ffmpeg() -> Option<PathBuf> {
    let found = crate::resolve_ffmpeg()
        .filter(|_| crate::resolve_ffprobe().is_some())
        .map(PathBuf::from);
    if found.is_none() {
        eprintln!("skipped: needs ffmpeg and ffprobe");
    }
    found
}

/// Runs ffmpeg with `args` then `out`, and insists it worked.
fn make(ffmpeg: &Path, args: &[&str], out: &Path) {
    let done = Command::new(ffmpeg)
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

/// Frames ffprobe reads when it decodes key frames only.
fn key_frames(file: &Path) -> u64 {
    let out = Command::new(crate::resolve_ffprobe().unwrap())
        .args([
            "-v",
            "error",
            "-select_streams",
            "v:0",
            "-skip_frame",
            "nokey",
        ])
        .args(["-count_frames", "-show_entries", "stream=nb_read_frames"])
        .args(["-of", "csv=p=0"])
        .arg(file)
        .output()
        .unwrap();
    String::from_utf8_lossy(&out.stdout).trim().parse().unwrap()
}

fn motion(fps: u32, secs: u32) -> Composition {
    Composition::parse(&format!(
        r#"{{"kind":"motion","width":320,"height":180,"fps":{fps},"duration_s":{secs}}}"#
    ))
    .unwrap()
}

#[tokio::test(flavor = "multi_thread")]
async fn a_video_becomes_an_all_intra_proxy_at_the_composition_fps() {
    let _env = crate::infra::test_support::env_read().await;
    let Some(ff) = ffmpeg() else { return };
    let (work, scratch) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    let src = work.path().join("phone.mp4");
    let lavfi = [
        "-f",
        "lavfi",
        "-i",
        "testsrc=size=160x90:rate=25:duration=2",
    ];
    let tone = ["-f", "lavfi", "-i", "sine=frequency=440:duration=2"];
    let enc = ["-c:v", "libx264", "-g", "50", "-c:a", "aac", "-shortest"];
    make(&ff, &[&lavfi[..], &tone[..], &enc[..]].concat(), &src);
    let list = [("assets/clip.mp4".to_owned(), src)];
    let got = import_assets(&list, &motion(30, 2), scratch.path(), false, None)
        .await
        .unwrap();
    let clip = &got[0];
    assert_eq!(
        (
            clip.path.as_str(),
            clip.codec.as_str(),
            clip.fps,
            clip.frames
        ),
        ("assets/clip.mp4", "h264", 30.0, 60)
    );
    assert!(clip.has_audio, "the clip's sound came along");
    assert!(clip.file.starts_with(scratch.path()));
    assert_eq!(key_frames(&clip.file), 60, "every frame is a key frame");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_clip_with_alpha_stays_transparent() {
    let _env = crate::infra::test_support::env_read().await;
    let Some(ff) = ffmpeg() else { return };
    let (work, scratch) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    let src = work.path().join("cutout.mov");
    let clear = "color=c=0x00000000:size=64x48:rate=10:duration=1,format=rgba,\
                 drawbox=x=16:y=12:w=32:h=24:color=red@1:t=fill";
    make(&ff, &["-f", "lavfi", "-i", clear, "-c:v", "png"], &src);
    let comp = motion(10, 1);
    let as_mp4 = [("assets/cutout.mp4".to_owned(), src.clone())];
    let refused = import_assets(&as_mp4, &comp, scratch.path(), false, None).await;
    let message = refused.unwrap_err().to_string();
    assert!(message.contains(".webm"), "{message}");
    let as_webm = [("assets/cutout.webm".to_owned(), src)];
    let got = import_assets(&as_webm, &comp, scratch.path(), false, None)
        .await
        .unwrap();
    assert_eq!(got[0].codec, "vp9");
    assert!(
        sample_alpha(&got[0].file, 0.5).await.unwrap(),
        "still see-through"
    );
    assert_eq!(key_frames(&got[0].file), got[0].frames);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_variable_rate_clip_comes_out_constant() {
    let _env = crate::infra::test_support::env_read().await;
    let Some(ff) = ffmpeg() else { return };
    let (work, scratch) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    let src = work.path().join("vfr.mkv");
    // 30 frames at 15 fps, then 30 at 30 fps: 3 s with two rates.
    let vfr = "setpts='if(lt(N,30),2*N,30+N)/30/TB'";
    let lavfi = [
        "-f",
        "lavfi",
        "-i",
        "testsrc=size=160x90:rate=30:duration=2",
    ];
    let enc = ["-vf", vfr, "-fps_mode", "vfr", "-c:v", "libx264"];
    make(&ff, &[&lavfi[..], &enc[..]].concat(), &src);
    let list = [("assets/vfr.mp4".to_owned(), src)];
    let got = import_assets(&list, &motion(30, 3), scratch.path(), false, None)
        .await
        .unwrap();
    let clip = &got[0];
    assert_eq!(clip.fps, 30.0);
    assert!(clip.frames.abs_diff(90) <= 2, "{} frames", clip.frames);
    assert_eq!(key_frames(&clip.file), clip.frames);
}

#[tokio::test]
async fn footage_past_the_cap_is_refused_in_plain_words() {
    let (work, scratch) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    let big = work.path().join("big.mp4");
    let file = std::fs::File::create(&big).unwrap();
    file.set_len(2048 * MB + 1).unwrap();
    drop(file);
    let list = [("assets/big.mp4".to_owned(), big)];
    let err = import_assets(&list, &motion(30, 2), scratch.path(), false, None)
        .await
        .unwrap_err()
        .to_string();
    assert!(err.contains("2 GB") && err.contains("big.mp4"), "{err}");
    assert_eq!(std::fs::read_dir(scratch.path()).unwrap().count(), 0);
    let bad = [("../x.png".to_owned(), work.path().join("big.mp4"))];
    let err = import_assets(&bad, &motion(30, 2), scratch.path(), false, None).await;
    assert!(err.unwrap_err().to_string().contains("assets/"));
}

#[tokio::test]
async fn an_edit_links_footage_instead_of_copying_it() {
    const MOTION: &str = r#"{"kind":"motion","width":320,"height":180,"fps":30,"duration_s":2}"#;
    let (work, home) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    let store = home.path().join("create");
    std::fs::create_dir_all(&store).unwrap();
    let bed = work.path().join("bed.wav");
    std::fs::write(&bed, vec![7u8; MB as usize]).unwrap();
    let scratch = tempfile::tempdir_in(&store).unwrap();
    let list = [("assets/bed.wav".to_owned(), bed)];
    let files = import_assets(&list, &motion(30, 2), scratch.path(), false, None)
        .await
        .unwrap();
    assert_eq!(files[0].codec, "copy", "a sound file is copied as it is");
    let (p, held) = write_held_with(
        &store,
        Some("film"),
        "Film",
        "<p>1</p>",
        MOTION,
        &[],
        &files,
    )
    .unwrap();
    drop(held);
    assert!(!files[0].file.exists(), "moved in, not copied twice");
    write(&store, Some("film"), "Film", "<p>2</p>", MOTION, &[]).unwrap();
    let (now, old) = (
        p.dir.join("assets/bed.wav"),
        p.dir.join("versions/1/assets/bed.wav"),
    );
    assert_eq!(std::fs::read(&now).unwrap().len(), MB as usize);
    assert!(
        same_file::is_same_file(&now, &old).unwrap(),
        "the version links it"
    );
}
