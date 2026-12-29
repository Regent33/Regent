//! Only the call which posted a frame can use it. A desktop call never
//! falls through to a direct webcam capture when sharing is off or stale.
use super::*;
use crate::infra::screen::voice::{READ_BUDGET, STILL_ON, brief};
use std::{path::Path, sync::OnceLock};

struct CallCamera(Arc<OnceLock<String>>);

pub fn bind_call(catalog: &mut ToolCatalog, id: &Arc<OnceLock<String>>) {
    catalog.wrap_executor("vision_analyze", |tool| Arc::new(VoiceVision(tool)));
    catalog.wrap_executor("camera_capture", |_| Arc::new(CallCamera(id.clone())));
}

// Camera analysis is a separate tool call from capture. It must not leave the
// voice loop waiting through the standard two-minute document request, so it is
// asked in few words and given a screen read's time.
struct VoiceVision(Arc<dyn ToolExecutor>);

#[async_trait]
impl ToolExecutor for VoiceVision {
    async fn execute(&self, args: Value, ctx: &ToolContext) -> Result<String, RegentError> {
        let args = if args["question"].is_string() {
            brief(args)
        } else {
            args
        };
        tokio::time::timeout(READ_BUDGET, self.0.execute(args, ctx))
            .await
            .unwrap_or_else(|_| {
                Ok(tool_error_json(format!(
                    "Image analysis timed out. Say the picture could not be read in time. {STILL_ON}"
                )))
            })
    }
}

#[async_trait]
impl ToolExecutor for CallCamera {
    async fn execute(&self, _args: Value, ctx: &ToolContext) -> Result<String, RegentError> {
        let scratch = ctx.scratch_dir.clone();
        let dir = std::env::var_os("REGENT_HOME").and_then(|home| {
            regent_kernel::paths::call_camera_dir(Path::new(&home), self.0.get()?)
        });
        tokio::task::spawn_blocking(move || {
            let result=dir.as_deref().and_then(frame_for_call).unwrap_or_else(||tool_error_json(
                "No fresh picture in this call. Turn on the camera in this window and wait for a picture."));
            Ok(readable(result,scratch.as_deref()))
        }).await.map_err(|e| RegentError::Tool{tool:"camera_capture".into(),message:e.to_string()})?
    }
}

fn frame_for_call(dir: &Path) -> Option<String> {
    let status = dir.join("camera-status.json");
    if let Some(error) = camera_status_error(Some(status.clone())) {
        return Some(tool_error_json(error));
    }
    if frame_age_secs(&status)? > FRESH_FRAME_SECS {
        return None;
    }
    let state: Value = serde_json::from_slice(&std::fs::read(status).ok()?).ok()?;
    if state["state"] != "on" {
        return None;
    }
    live_frame_result(Some(dir.join("camera-frame.jpg")))
}

#[test]
fn voice_frame_is_local_to_one_call_and_requires_fresh_consent() {
    use regent_kernel::{SessionId, paths::call_camera_dir};
    let home = tempfile::tempdir().unwrap();
    let dir = || call_camera_dir(home.path(), SessionId::generate().as_str()).unwrap();
    let first = dir();
    let second = dir();
    assert!(call_camera_dir(home.path(), "../another-session").is_none());
    std::fs::create_dir_all(&first).unwrap();
    let status = first.join("camera-status.json");
    std::fs::write(first.join("camera-frame.jpg"), [0xff, 0xd8, 0xff, 0xd9]).unwrap();
    assert!(frame_for_call(&first).is_none());
    std::fs::write(&status, r#"{"state":"on"}"#).unwrap();
    assert!(frame_for_call(&first).unwrap().contains("live_call_camera"));
    assert!(frame_for_call(&second).is_none());
    std::fs::write(&status, r#"{"state":"off"}"#).unwrap();
    assert!(!frame_for_call(&first).unwrap().contains("live_call_camera"));
}

/// The camera was on all along, and Regent told the owner it had been shut
/// down (2026-12-23).
#[tokio::test(start_paused = true)]
async fn a_slow_camera_picture_gets_a_screen_reads_time_and_says_the_camera_is_on() {
    struct Slow(u64);
    #[async_trait]
    impl ToolExecutor for Slow {
        async fn execute(&self, args: Value, _: &ToolContext) -> Result<String, RegentError> {
            tokio::time::sleep(std::time::Duration::from_millis(self.0)).await;
            Ok(args["question"].to_string())
        }
    }
    let ctx = ToolContext::new(std::env::temp_dir(), Arc::new(crate::DenyAll));
    let look = async |ms| {
        let args = json!({"question": "What am I holding?"});
        VoiceVision(Arc::new(Slow(ms))).execute(args, &ctx).await
    };
    // Two seconds for the picture model, then a slow answer from the backup.
    let asked = look(6500).await.unwrap();
    assert!(asked.contains("What am I holding?") && asked.contains("60 words"));
    let late = look(60_000).await.unwrap();
    assert!(late.contains("timed out") && late.contains("camera are as the caller left them"));
}
