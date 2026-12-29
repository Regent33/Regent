use super::*;

fn out_in(dir: &tempfile::TempDir) -> PathBuf {
    dir.path().join("clip.mp4")
}

#[test]
fn a_partial_keeps_the_extension_last_and_is_unique() {
    let dir = tempfile::tempdir().unwrap();
    let (a, b) = (
        Partial::beside(&out_in(&dir)),
        Partial::beside(&out_in(&dir)),
    );
    assert_ne!(a.path(), b.path());
    let name = a.path().file_name().unwrap().to_str().unwrap();
    assert!(
        name.starts_with("clip.partial-") && name.ends_with(".mp4"),
        "{name}"
    );
}

/// Lead review m2: a partial still locked by a just-killed encoder (Windows
/// keeps a file until every handle on it closes) goes once it is let go,
/// instead of leaking.
#[cfg(windows)]
#[test]
fn a_locked_partial_is_removed_once_it_is_let_go() {
    use std::os::windows::fs::OpenOptionsExt;
    let dir = tempfile::tempdir().unwrap();
    let partial = Partial::beside(&out_in(&dir));
    let path = partial.path().to_path_buf();
    // Share mode 0: nobody may delete the file while this handle is open.
    let lock = std::fs::OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .share_mode(0)
        .open(&path)
        .unwrap();
    drop(partial);
    assert!(path.exists(), "the lock held the file");
    std::thread::sleep(Duration::from_millis(200));
    drop(lock);
    let start = std::time::Instant::now();
    while path.exists() {
        assert!(
            start.elapsed() < Duration::from_secs(3),
            "the partial leaked"
        );
        std::thread::sleep(Duration::from_millis(50));
    }
}

/// Critic I6: two runs that picked the same name both keep a whole file.
#[test]
fn two_runs_with_one_name_both_keep_their_file() {
    let dir = tempfile::tempdir().unwrap();
    let (a, b) = (
        Partial::beside(&out_in(&dir)),
        Partial::beside(&out_in(&dir)),
    );
    std::fs::write(a.path(), "first").unwrap();
    std::fs::write(b.path(), "second").unwrap();
    let (first, second) = (a.keep().unwrap(), b.keep().unwrap());
    assert_eq!(first, out_in(&dir));
    assert_eq!(second, dir.path().join("clip-2.mp4"));
    assert_eq!(std::fs::read_to_string(first).unwrap(), "first");
    assert_eq!(std::fs::read_to_string(second).unwrap(), "second");
    assert_eq!(
        std::fs::read_dir(dir.path()).unwrap().count(),
        2,
        "no partial left"
    );
}

/// Critic I6: a run that fails or is cancelled removes only its own file.
#[test]
fn a_dropped_partial_removes_only_itself() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(out_in(&dir), "someone else's finished file").unwrap();
    let mine = Partial::beside(&out_in(&dir));
    std::fs::write(mine.path(), "half").unwrap();
    let tmp = mine.path().to_path_buf();
    drop(mine);
    assert!(!tmp.exists());
    assert!(out_in(&dir).is_file(), "the other run's file is untouched");
}

#[test]
fn a_folder_of_frames_is_kept_and_never_merged_into_another() {
    let dir = tempfile::tempdir().unwrap();
    let out = dir.path().join("frames");
    std::fs::create_dir(&out).unwrap();
    let mine = Partial::beside(&out);
    std::fs::create_dir(mine.path()).unwrap();
    std::fs::write(mine.path().join("frame_00001.png"), "x").unwrap();
    let kept = mine.keep().unwrap();
    assert_eq!(kept, dir.path().join("frames-2"));
    assert!(kept.join("frame_00001.png").is_file());
}

#[tokio::test]
async fn work_past_its_limit_is_stopped_and_named() {
    let slow = async {
        tokio::time::sleep(Duration::from_secs(60)).await;
        Ok::<_, MediaError>(())
    };
    let err = within(Duration::from_millis(20), "the encoder", slow)
        .await
        .unwrap_err()
        .to_string();
    assert!(
        err.contains("the encoder") && err.contains("stopped"),
        "{err}"
    );
    let quick = within(Duration::from_secs(5), "x", async {
        Ok::<_, MediaError>(7)
    });
    assert_eq!(quick.await.unwrap(), 7);
}

/// Critic I5: a third run waits for one of the two slots.
#[tokio::test]
async fn only_two_runs_hold_a_slot_at_once() {
    let (_a, _b) = (slot(false).await.unwrap(), slot(false).await.unwrap());
    let third = tokio::time::timeout(Duration::from_millis(50), slot(false)).await;
    assert!(third.is_err(), "a third run must wait");
}

/// Lead review I3: a run's limit no longer scales to hours.
#[test]
fn every_limit_has_a_hard_cap() {
    assert_eq!(HARD_CAP, Duration::from_secs(30 * 60));
    assert_eq!(render_limit(10), Duration::from_secs(320));
    // 600 s at 60 fps: the formula alone gave 20 hours.
    assert_eq!(render_limit(36_000), HARD_CAP);
    assert_eq!(step_limit(10.0), Duration::from_secs(600));
    // A one-hour input: the formula alone gave a 30-hour step.
    assert_eq!(step_limit(3600.0), HARD_CAP);
    // A probe with a 0 fps gives an infinite or NaN length; neither panics.
    assert_eq!(step_limit(f64::INFINITY), HARD_CAP);
    assert_eq!(step_limit(f64::NAN), Duration::from_secs(300));
    assert_eq!(SLOT_WAIT, Duration::from_secs(10 * 60));
    // A ruling change from 60 s: counting a long 4K file's frames takes minutes.
    assert_eq!(
        crate::infra::probe_run::PROBE_LIMIT,
        Duration::from_secs(600)
    );
}

#[tokio::test]
async fn a_wait_for_a_slot_ends_in_a_busy_error() {
    static ONE: Semaphore = Semaphore::const_new(1);
    let _held = ONE.acquire().await.unwrap();
    let err = wait_for(&ONE, Duration::from_millis(20))
        .await
        .unwrap_err()
        .to_string();
    assert!(err.contains("busy") && err.contains("try again"), "{err}");
}

/// A chat-platform session can never take the owner's two slots.
#[tokio::test]
async fn untrusted_sessions_have_one_slot_of_their_own() {
    let _held = slot(true).await.unwrap();
    let second = wait_for(pool(true), Duration::from_millis(20)).await;
    assert!(second.is_err(), "a second untrusted run must wait");
    assert!(!std::ptr::eq(pool(true), pool(false)));
}
