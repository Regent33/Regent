//! Critic I1, I2 and M10: a proxy is no bigger than twice the composition and
//! stops at the room the project has left; an edit that sends the same file
//! again keeps what it made; a file linked from a version is counted once.

use super::*;
use crate::application::project::write_held_with;
use crate::application::project_disk::room_left;
use crate::infra::probe_run::probe;
use std::process::Command;

const MOTION: &str = r#"{"kind":"motion","width":160,"height":90,"fps":10,"duration_s":1}"#;
const GB: u64 = 1 << 30;

fn comp() -> Composition {
    Composition::parse(MOTION).unwrap()
}

/// A 1 s clip of `size`, or `None` (skipped) without ffmpeg.
fn clip(dir: &Path, size: &str) -> Option<PathBuf> {
    let ff = crate::resolve_ffmpeg().filter(|_| crate::resolve_ffprobe().is_some());
    let Some(ff) = ff else {
        eprintln!("skipped: needs ffmpeg and ffprobe");
        return None;
    };
    let out = dir.join(format!("clip-{size}.mp4"));
    let src = format!("testsrc2=size={size}:rate=10:duration=1");
    let done = Command::new(ff)
        .args([
            "-v", "error", "-y", "-f", "lavfi", "-i", &src, "-pix_fmt", "yuv420p",
        ])
        .arg(&out)
        .status()
        .unwrap();
    assert!(done.success());
    Some(out)
}

#[tokio::test(flavor = "multi_thread")]
async fn a_proxy_is_scaled_down_to_twice_the_composition() {
    let _env = crate::infra::test_support::env_read().await;
    let (work, scratch) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    let Some(big) = clip(work.path(), "640x360") else {
        return;
    };
    let list = [("assets/big.mp4".to_owned(), big)];
    let got = import_assets(&list, &comp(), scratch.path(), false, None)
        .await
        .unwrap();
    let p = probe(&got[0].file).await.unwrap();
    assert_eq!((p.width, p.height), (320, 180), "twice 160x90, not 640x360");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_proxy_past_the_room_left_is_refused() {
    let _env = crate::infra::test_support::env_read().await;
    let (work, scratch) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    let Some(src) = clip(work.path(), "320x180") else {
        return;
    };
    let project = work.path().join("film");
    std::fs::create_dir_all(project.join("assets")).unwrap();
    let full = std::fs::File::create(project.join("assets/old.bin")).unwrap();
    let small = std::fs::metadata(&src).unwrap().len();
    // Room for the source, not for its all-intra proxy.
    full.set_len(4 * GB - small - 1).unwrap();
    let list = [("assets/clip.mp4".to_owned(), src.clone())];
    let err = import_assets(&list, &comp(), scratch.path(), false, Some(&project))
        .await
        .unwrap_err()
        .to_string();
    assert!(err.contains("past the 4 GB"), "{err}");
    // Less room than the source itself: refused before anything is encoded.
    full.set_len(4 * GB - small / 2).unwrap();
    let err = import_assets(&list, &comp(), scratch.path(), false, Some(&project))
        .await
        .unwrap_err()
        .to_string();
    assert!(err.contains("these files total"), "{err}");
}

#[tokio::test(flavor = "multi_thread")]
async fn an_edit_that_sends_the_same_file_keeps_its_proxy() {
    let _env = crate::infra::test_support::env_read().await;
    let (work, home) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    let Some(src) = clip(work.path(), "160x90") else {
        return;
    };
    let store = home.path().join("create");
    std::fs::create_dir_all(&store).unwrap();
    let list = [("assets/clip.mp4".to_owned(), src.clone())];
    let scratch = tempfile::tempdir_in(&store).unwrap();
    let files = import_assets(&list, &comp(), scratch.path(), false, None)
        .await
        .unwrap();
    let write = |files: &[Imported]| {
        write_held_with(&store, Some("film"), "Film", "<p>1</p>", MOTION, &[], files).unwrap()
    };
    let (p, held) = write(&files);
    drop(held);
    // Sent again unchanged: nothing to bring, and the proxy is the same file
    // (a big one is then hard-linked by the version, so stored once).
    let now = p.dir.join("assets/clip.mp4");
    let before = same_file::Handle::from_path(&now).unwrap();
    let again = import_assets(&list, &comp(), scratch.path(), false, Some(&p.dir))
        .await
        .unwrap();
    assert!(again.is_empty(), "{again:?}");
    drop(write(&again).1);
    assert!(
        same_file::Handle::from_path(&now).unwrap() == before,
        "not made again"
    );
    assert!(p.dir.join("versions/1/assets/clip.mp4").is_file());
    // The page can read its folder: no file names in what is remembered.
    let kept = std::fs::read_to_string(p.dir.join(".imports.json")).unwrap();
    assert!(!kept.contains("clip-160x90"), "{kept}");
    // Anything else over that name (here, an inline write) is made again.
    std::fs::write(&now, b"other bytes").unwrap();
    let redo = import_assets(&list, &comp(), scratch.path(), false, Some(&p.dir))
        .await
        .unwrap();
    assert_eq!(redo.len(), 1);
}

/// M10: the 4 GB cap counts a file a version links once, not per version.
#[test]
fn a_file_linked_from_a_version_is_counted_once() {
    let dir = tempfile::tempdir().unwrap();
    let (now, old) = (
        dir.path().join("assets"),
        dir.path().join("versions/1/assets"),
    );
    std::fs::create_dir_all(&now).unwrap();
    std::fs::create_dir_all(&old).unwrap();
    let big = now.join("big.bin");
    std::fs::File::create(&big)
        .unwrap()
        .set_len(5 * GB / 2)
        .unwrap();
    if std::fs::hard_link(&big, old.join("big.bin")).is_err() {
        eprintln!("skipped: this disk can't hard-link");
        return;
    }
    assert_eq!(room_left(Some(dir.path())), 4 * GB - 5 * GB / 2);
    assert_eq!(room_left(None), 4 * GB);
}
