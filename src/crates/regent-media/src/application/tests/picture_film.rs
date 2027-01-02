//! Numbered pictures to a film through `run_edit`, as `edit_video` calls it.
//! Needs ffmpeg; skipped without it.

use crate::application::edit_run::{EditReport, default_format_of, run_edit};
use crate::domain::edit::EditOp;
use crate::infra::ffmpeg_path::{resolve_ffmpeg, resolve_ffprobe};
use std::path::{Path, PathBuf};

fn ready() -> bool {
    let ok = resolve_ffmpeg().is_some() && resolve_ffprobe().is_some();
    if !ok {
        eprintln!("skipped: needs ffmpeg and ffprobe");
    }
    ok
}

/// 24 pictures of an odd size, like half a 4:5 frame, in a folder with a `%`.
fn rendered(root: &Path) -> PathBuf {
    let dir = root.join("100% shot");
    std::fs::create_dir(&dir).unwrap();
    for n in 1..=24u8 {
        image::RgbaImage::from_pixel(135, 169, image::Rgba([n * 10, 90, 200, 255]))
            .save(dir.join(format!("shot_{n:04}.png")))
            .unwrap();
    }
    dir
}

async fn edit(input: &Path, ops: &str, out: &Path) -> Result<EditReport, String> {
    let ops: Vec<EditOp> = serde_json::from_str(ops).unwrap();
    let start = default_format_of(input).await.map_err(|e| e.to_string())?;
    run_edit(&[input.to_path_buf()], &ops, start, out, false)
        .await
        .map_err(|e| e.to_string())
}

#[tokio::test(flavor = "multi_thread")]
async fn a_folder_of_pictures_and_a_sound_become_an_mp4() {
    let _env = crate::infra::test_support::env_read().await;
    if !ready() {
        return;
    }
    let root = tempfile::tempdir().unwrap();
    let dir = rendered(root.path());
    let sound = root.path().join("sound.wav");
    let made = std::process::Command::new(resolve_ffmpeg().unwrap())
        .args(["-v", "error", "-f", "lavfi", "-i", "sine=f=300:d=3"])
        .arg(&sound)
        .status()
        .unwrap();
    assert!(made.success());
    let sound = serde_json::to_string(&sound.to_string_lossy()).unwrap();
    let ops = format!(r#"[{{"op":"fps","fps":24}},{{"op":"audio_replace","input":{sound}}}]"#);
    let out = root.path().join("film.mp4");
    let film = edit(&dir, &ops, &out).await.expect("a film").probe;
    assert_eq!(
        (film.codec.as_str(), film.frames, film.fps),
        ("h264", 24, 24.0)
    );
    assert_eq!((film.width, film.height), (134, 168), "even sides");
    assert!(film.has_audio);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_row_that_is_not_whole_makes_no_film() {
    let _env = crate::infra::test_support::env_read().await;
    if !ready() {
        return;
    }
    let root = tempfile::tempdir().unwrap();
    let dir = rendered(root.path());
    let out = root.path().join("film.mp4");
    let rate = r#"[{"op":"fps","fps":24}]"#;
    let why = edit(&dir, r#"[{"op":"mute"}]"#, &out).await.unwrap_err();
    assert!(why.contains(r#"{"op":"fps","fps":24} first"#), "{why}");
    // The render crashed while it wrote number 9.
    let ninth = dir.join("shot_0009.png");
    let whole = std::fs::read(&ninth).unwrap();
    std::fs::write(&ninth, &whole[..40]).unwrap();
    let why = edit(&dir, rate, &out).await.unwrap_err();
    assert!(why.contains("1 of 24 pictures"), "{why}");
    std::fs::remove_file(&ninth).unwrap();
    let why = edit(&dir, rate, &out).await.unwrap_err();
    assert!(why.contains("missing: 9."), "{why}");
    assert!(!out.exists());
}
