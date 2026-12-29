//! Butler's camera-button state, read from the status file the voice server
//! writes, as a `camera_capture` verdict.

use serde_json::Value;
use std::path::PathBuf;

use super::{FRESH_FRAME_SECS, frame_age_secs};

/// What Butler's camera button says, as a tool result: an error when the
/// camera is off or only sending black, `None` when it is on, when there is
/// no status, or when the status is stale (the Desktop repeats it while a
/// call runs, so an old file means the call is over) or unreadable.
pub(super) fn camera_status_error(path: Option<PathBuf>) -> Option<String> {
    let path = path?;
    (frame_age_secs(&path)? <= FRESH_FRAME_SECS).then_some(())?;
    let v: Value = serde_json::from_slice(&std::fs::read(&path).ok()?).ok()?;
    match v.get("state")?.as_str()? {
        "off" => {
            Some("Butler's camera is off: ask them to tap the camera button, then try again".into())
        }
        "black" => {
            let device = v.get("device").and_then(Value::as_str).unwrap_or("");
            let name = if device.is_empty() { "camera" } else { device };
            Some(format!(
                "their camera ({name}) is only sending black: ask them to pick another \
                 camera from the camera button"
            ))
        }
        _ => None,
    }
}
