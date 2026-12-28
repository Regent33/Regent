//! Unit tests for `camera_capture` reading Butler's camera status
//! (file-size rule; #[path]).
use super::live_call_result;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

fn frame(dir: &Path) -> PathBuf {
    let f = dir.join("camera-frame.jpg");
    std::fs::write(&f, [0xff, 0xd8, 0xff, 0xd9]).unwrap();
    f
}

fn status(dir: &Path, body: &str) -> PathBuf {
    let s = dir.join("camera-status.json");
    std::fs::write(&s, body).unwrap();
    s
}

#[test]
fn off_says_so_and_does_not_hand_over_a_frame() {
    let dir = tempfile::tempdir().unwrap();
    let reply = live_call_result(
        Some(frame(dir.path())),
        Some(status(dir.path(), r#"{"state":"off","device":"","at":1}"#)),
    )
    .expect("off is an answer");
    assert!(reply.contains("Butler's camera is off"), "got: {reply}");
    assert!(reply.contains("tap the camera button"));
    assert!(!reply.contains("live_call_camera"));
}

#[test]
fn black_names_the_camera_and_points_to_the_button() {
    let dir = tempfile::tempdir().unwrap();
    let reply = live_call_result(
        Some(frame(dir.path())),
        Some(status(
            dir.path(),
            r#"{"state":"black","device":"Iriun Webcam","at":1}"#,
        )),
    )
    .expect("black is an answer");
    assert!(
        reply.contains("their camera (Iriun Webcam) is only sending black"),
        "got: {reply}"
    );
    assert!(reply.contains("pick another camera from the camera button"));
}

#[test]
fn on_with_a_fresh_frame_is_todays_result() {
    let dir = tempfile::tempdir().unwrap();
    let reply = live_call_result(
        Some(frame(dir.path())),
        Some(status(
            dir.path(),
            r#"{"state":"on","device":"ACER","at":1}"#,
        )),
    )
    .expect("fresh frame");
    assert!(reply.contains("live_call_camera"), "got: {reply}");
}

#[test]
fn on_without_a_fresh_frame_falls_through() {
    let dir = tempfile::tempdir().unwrap();
    let missing = dir.path().join("camera-frame.jpg");
    let s = status(dir.path(), r#"{"state":"on","device":"ACER","at":1}"#);
    assert!(live_call_result(Some(missing), Some(s)).is_none());
}

#[test]
fn no_status_file_is_todays_behaviour() {
    let dir = tempfile::tempdir().unwrap();
    let reply = live_call_result(
        Some(frame(dir.path())),
        Some(dir.path().join("camera-status.json")),
    )
    .expect("fresh frame");
    assert!(reply.contains("live_call_camera"));
    assert!(live_call_result(None, None).is_none());
}

/// A call that ended leaves its last status behind; it must not make a later
/// CLI session claim the camera is off.
#[test]
fn a_stale_or_unreadable_status_is_ignored() {
    let dir = tempfile::tempdir().unwrap();
    let s = status(dir.path(), r#"{"state":"off","device":"","at":1}"#);
    let old = SystemTime::now() - Duration::from_secs(120);
    std::fs::File::options()
        .write(true)
        .open(&s)
        .unwrap()
        .set_modified(old)
        .unwrap();
    let reply = live_call_result(Some(frame(dir.path())), Some(s)).expect("frame wins");
    assert!(reply.contains("live_call_camera"), "got: {reply}");

    let junk = status(dir.path(), "not json");
    let reply = live_call_result(Some(frame(dir.path())), Some(junk)).expect("frame wins");
    assert!(reply.contains("live_call_camera"));
}
