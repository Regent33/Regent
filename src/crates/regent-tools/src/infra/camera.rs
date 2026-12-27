//! `camera_capture` — grab the current camera frame so the agent can answer
//! "what am I holding right now?". Two sources, tried in order:
//! 1. The live-call frame: during a `regent call` with camera allowed, the
//!    call UI posts a frame every couple of seconds to the voice server, which
//!    writes `$REGENT_HOME/voice/camera-frame.jpg`. Fresh file → use it.
//! 2. A local webcam via `ffmpeg` (dshow/avfoundation/v4l2) when installed —
//!    covers `regent` CLI sessions outside a call.
//!
//! The tool returns a file path; the agent follows up with `vision_analyze`
//! (which reads local paths) to actually answer the question.

use crate::application::catalog::ToolCatalog;
use crate::domain::contracts::ToolExecutor;
use crate::domain::entities::ToolContext;
use async_trait::async_trait;
use regent_kernel::{RegentError, ToolDefinition, tool_error_json};
use serde_json::{Value, json};
use std::path::PathBuf;
use std::sync::Arc;

mod ffmpeg;
mod status;
mod voice;
pub use voice::bind_call;

use ffmpeg::ffmpeg_capture;
use regent_media::{install_hint, resolve_ffmpeg};
use status::camera_status_error;

/// A live-call frame older than this is considered stale (the call ended or
/// the camera is off) and won't be presented as "what the user sees now".
const FRESH_FRAME_SECS: u64 = 10;

pub fn register_camera_tool(catalog: &mut ToolCatalog) -> Result<(), RegentError> {
    catalog.register(definition(), Arc::new(CameraTool))
}

fn definition() -> ToolDefinition {
    ToolDefinition {
        name: "camera_capture".into(),
        description: "Capture the current camera/webcam frame and return its file path. Use when \
                      the user asks about what they're holding/showing/pointing the camera at \
                      ('what am I holding?', 'can you see this?'). During a live regent call with \
                      camera allowed this is the caller's camera; otherwise it captures the local \
                      webcam via ffmpeg. ALWAYS follow up with vision_analyze on the returned \
                      path, passing the user's question. For the SCREEN use computer_use \
                      screenshot instead."
            .into(),
        parameters: json!({
            "type": "object",
            "properties": {}
        }),
        toolset: "vision".into(),
    }
}

struct CameraTool;

#[async_trait]
impl ToolExecutor for CameraTool {
    async fn execute(&self, _args: Value, ctx: &ToolContext) -> Result<String, RegentError> {
        let scratch = ctx.scratch_dir.clone();
        tokio::task::spawn_blocking(move || Ok(readable(capture(), scratch.as_deref())))
            .await
            .map_err(|e| RegentError::Tool {
                tool: "camera_capture".into(),
                message: e.to_string(),
            })?
    }
}

/// Points a frame result at a copy in the session's scratch area, where
/// `vision_analyze` may read: the webcam frame lands in the system temp and a
/// call's frame in `$REGENT_HOME/voice`, both outside every jailed session
/// (every Butler call), so "can you see me?" was always refused. Copied, so
/// the call's frame stays for the next look; one name, so pictures of the
/// owner don't pile up. As is without a scratch area, or on any failure.
fn readable(result: String, scratch: Option<&std::path::Path>) -> String {
    let Some(dir) = scratch else {
        return result;
    };
    let Ok(mut value) = serde_json::from_str::<Value>(&result) else {
        return result;
    };
    let Some(frame) = value.get("path").and_then(Value::as_str).map(PathBuf::from) else {
        return result;
    };
    let dest = dir.join("camera-frame.jpg");
    if frame == dest
        || std::fs::create_dir_all(dir)
            .and_then(|()| std::fs::copy(&frame, &dest))
            .is_err()
    {
        return result;
    }
    value["path"] = json!(dest.to_string_lossy());
    value.to_string()
}

/// `$REGENT_HOME/voice/camera-frame.jpg` — written by the voice server's
/// `/call/frame` route while a call with camera runs.
fn live_frame_path() -> Option<PathBuf> {
    let home = std::env::var("REGENT_HOME").ok()?;
    Some(PathBuf::from(home).join("voice").join("camera-frame.jpg"))
}

/// `$REGENT_HOME/voice/camera-status.json` — Butler's camera button state,
/// written by the voice server's `/call/camera` route.
fn status_path() -> Option<PathBuf> {
    let home = std::env::var("REGENT_HOME").ok()?;
    Some(PathBuf::from(home).join("voice").join("camera-status.json"))
}

fn frame_age_secs(path: &PathBuf) -> Option<u64> {
    std::fs::metadata(path)
        .and_then(|m| m.modified())
        .ok()
        .and_then(|t| t.elapsed().ok())
        .map(|age| age.as_secs())
}

fn capture() -> String {
    if let Some(result) = live_call_result(live_frame_path(), status_path()) {
        return result;
    }
    let Some(ffmpeg) = resolve_ffmpeg() else {
        return tool_error_json(format!(
            "no camera frame available: local webcam capture needs ffmpeg, which isn't \
             installed or on PATH. Install it and try again — {}. (During a `regent call` with \
             camera allowed, a frame arrives automatically and needs no ffmpeg.)",
            install_hint()
        ));
    };
    match ffmpeg_capture(&ffmpeg) {
        Ok(path) => json!({
            "success": true,
            "path": path.to_string_lossy(),
            "source": "local_webcam",
            "next_step": "call vision_analyze with this path and the user's question",
        })
        .to_string(),
        Err(reason) => tool_error_json(format!(
            "no camera frame available: {reason}. A live frame arrives automatically during a \
             `regent call` when the caller allows camera access; outside a call, a working webcam \
             + ffmpeg is required ({}).",
            install_hint()
        )),
    }
}

/// The live call's answer: the camera button's verdict first, then the
/// fresh frame. `None` falls through to the local webcam, as before.
fn live_call_result(frame: Option<PathBuf>, status: Option<PathBuf>) -> Option<String> {
    camera_status_error(status)
        .map(tool_error_json)
        .or_else(|| live_frame_result(frame))
}

/// The live-call frame as a tool result, if one exists and is fresh.
fn live_frame_result(path: Option<PathBuf>) -> Option<String> {
    let path = path?;
    let age = frame_age_secs(&path)?;
    (age <= FRESH_FRAME_SECS).then(|| {
        json!({
            "success": true,
            "path": path.to_string_lossy(),
            "source": "live_call_camera",
            "next_step": "call vision_analyze with this path and the user's question",
        })
        .to_string()
    })
}

#[cfg(test)]
#[path = "tests/camera_status.rs"]
mod status_tests;

#[cfg(test)]
#[path = "tests/camera_frame.rs"]
mod frame_tests;
