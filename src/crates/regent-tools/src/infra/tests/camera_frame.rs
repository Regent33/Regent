//! Unit tests for `camera_capture`'s live-call frame (file-size rule; #[path]).

use super::{live_frame_result, readable};

/// "Can you see me?" (live, 2026-12-17): the webcam frame landed in the
/// system temp and a call's frame in `$REGENT_HOME/voice`, and every jailed
/// session's `vision_analyze` refused both. The result now names a copy in
/// the session's scratch area; the call's own frame stays for the next look.
#[test]
fn the_frame_vision_reads_is_in_the_session_scratch_area() {
    let dir = tempfile::tempdir().unwrap();
    let frame = dir.path().join("voice").join("camera-frame.jpg");
    std::fs::create_dir_all(frame.parent().unwrap()).unwrap();
    std::fs::write(&frame, [0xff, 0xd8, 0xff, 0xd9]).unwrap();
    let scratch = dir.path().join("artifacts").join("tool-output");
    let result = live_frame_result(Some(frame.clone())).unwrap();

    let moved: serde_json::Value =
        serde_json::from_str(&readable(result.clone(), Some(&scratch))).unwrap();
    let path = std::path::PathBuf::from(moved["path"].as_str().unwrap());
    assert!(path.starts_with(&scratch), "{path:?}");
    assert_eq!(std::fs::read(&path).unwrap(), [0xff, 0xd8, 0xff, 0xd9]);
    assert!(frame.exists(), "the call's own frame stays");
    assert_eq!(readable(result.clone(), None), result);
    let failed = r#"{"error":"no camera frame available"}"#.to_owned();
    assert_eq!(readable(failed.clone(), Some(&scratch)), failed);
}

/// A fresh live-call frame is returned directly (no ffmpeg involved);
/// a missing frame falls through to the capture path.
#[test]
fn fresh_live_frame_wins() {
    let dir = tempfile::tempdir().unwrap();
    let frame = dir.path().join("camera-frame.jpg");
    std::fs::write(&frame, [0xff, 0xd8, 0xff, 0xd9]).unwrap();

    let reply = live_frame_result(Some(frame)).expect("fresh frame is used");
    assert!(reply.contains("live_call_camera"), "got: {reply}");
    assert!(reply.contains("vision_analyze"));

    assert!(live_frame_result(Some(dir.path().join("missing.jpg"))).is_none());
    assert!(live_frame_result(None).is_none());
}
