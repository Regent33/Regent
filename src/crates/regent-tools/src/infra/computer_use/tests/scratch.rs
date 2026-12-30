//! Unit tests for `into_scratch` (file-size rule; same module tree via #[path]).
use super::*;
use crate::domain::contracts::DenyAll;
use std::sync::Arc;

fn ctx() -> ToolContext {
    ToolContext::new(std::env::temp_dir(), Arc::new(DenyAll))
}

/// Owner repro 2026-10-18: on a Butler call "how about the taskbar?" got a
/// screenshot vision was not allowed to read (system temp is outside the
/// jailed session). The shot moves into the session's scratch area first.
#[test]
fn a_screenshot_moves_where_the_session_may_read_it() {
    let dir = tempfile::tempdir().unwrap();
    let shot = dir.path().join("regent-shot-x.png");
    std::fs::write(&shot, b"png").unwrap();
    let scratch = dir.path().join("artifacts").join("scratch");
    let jailed = ctx().with_scratch_dir(scratch.clone());
    let moved = into_scratch(&shot.display().to_string(), &jailed);
    assert_eq!(
        std::path::Path::new(&moved),
        scratch.join("regent-shot-x.png")
    );
    assert_eq!(std::fs::read(&moved).unwrap(), b"png");
    assert!(
        !shot.exists(),
        "moved, not copied: no screenshot left in temp"
    );
    let free = ctx();
    assert_eq!(
        into_scratch("C:/t/a.png", &free),
        "C:/t/a.png",
        "no scratch: as is"
    );
}

/// The screen read sees a 1600 px copy (twice as fast to describe, 2026-10-20);
/// the full shot is left for pointing. Small or unreadable: as is.
#[test]
fn the_screen_read_gets_a_smaller_copy_and_the_shot_stays() {
    let dir = tempfile::tempdir().unwrap();
    let big = dir.path().join("regent-shot-big.png");
    image::RgbImage::new(2560, 1600).save(&big).unwrap();
    let read = for_reading(&big.display().to_string());
    assert_eq!(
        std::path::Path::new(&read),
        dir.path().join("regent-shot-big.read.jpg")
    );
    assert_eq!(image::image_dimensions(&read).unwrap(), (1600, 1000));
    assert_eq!(image::image_dimensions(&big).unwrap(), (2560, 1600), "kept");

    let small = dir.path().join("regent-shot-small.png");
    image::RgbImage::new(800, 600).save(&small).unwrap();
    let path = small.display().to_string();
    assert_eq!(for_reading(&path), path);
    let junk = dir.path().join("not-an-image.png");
    std::fs::write(&junk, b"png").unwrap();
    let path = junk.display().to_string();
    assert_eq!(for_reading(&path), path);
}

#[test]
fn only_the_newest_pictures_are_kept_and_nothing_else_is_touched() {
    let dir = tempfile::tempdir().unwrap();
    let now = std::time::SystemTime::now();
    for n in 0..25u64 {
        let name = if n % 2 == 0 {
            "computer-use"
        } else {
            "regent-shot"
        };
        let path = dir.path().join(format!("{name}-{n}.jpg"));
        let file = std::fs::File::create(&path).unwrap();
        // File 24 is the newest.
        file.set_modified(now - std::time::Duration::from_secs(100 - n))
            .unwrap();
    }
    std::fs::write(dir.path().join("report.pdf"), b"keep me").unwrap();

    prune(dir.path());

    let mut left: Vec<String> = std::fs::read_dir(dir.path())
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .filter(|n| n.ends_with(".jpg"))
        .collect();
    left.sort();
    assert_eq!(left.len(), 20, "{left:?}");
    let oldest = |n: &String| (0..5).any(|i| n.ends_with(&format!("-{i}.jpg")));
    assert!(!left.iter().any(oldest), "the oldest went: {left:?}");
    assert!(dir.path().join("report.pdf").exists());
}

/// Live, 2026-12-17: a vision host that hung held a Regent anywhere turn on
/// filler for up to 120 s, and again when the model retried the look. A
/// screen read is stopped at its limit and says so; a quick one is untouched.
#[tokio::test]
async fn a_screen_read_that_hangs_is_stopped_at_its_limit() {
    let limit = std::time::Duration::from_millis(50);
    let hung = within(std::future::pending(), limit).await.unwrap_err();
    assert!(hung.contains("couldn't be read"), "{hung}");
    let quick = within(async { Ok("a code editor".to_owned()) }, limit).await;
    assert_eq!(quick, Ok("a code editor".to_owned()));
}
