//! The fallback screenshot (the backend's own PNG, read when the native
//! capture is unavailable) is read like the native one: vision is told the
//! picture's size and its points come back in screen pixels.
use super::*;
use crate::domain::contracts::AllowAll;
use crate::infra::computer_use::fakes::{FakeEyes, ShotBackend};
use std::path::Path;
use std::sync::Arc;

/// A `w`x`h` PNG at `dir/shot.png`: what a backend writes for a screen that
/// size.
fn screen_png(dir: &Path, w: u32, h: u32) -> String {
    let path = dir.join("shot.png");
    image::RgbImage::new(w, h).save(&path).unwrap();
    path.display().to_string()
}

/// Reads `shot` with no native capture, so the backend's screenshot is used;
/// returns the result and the question vision was asked.
async fn read_fallback(shot: String, scratch: &Path, says: &str) -> (Value, String) {
    let eyes = Arc::new(FakeEyes {
        capture_works: false,
        says: Ok(says.into()),
        ..FakeEyes::new()
    });
    let mut tool = ComputerUseTool::new(Arc::new(ShotBackend(shot)), eyes.clone());
    tool.share_marker = None;
    let ctx =
        ToolContext::new(std::env::temp_dir(), Arc::new(AllowAll)).with_scratch_dir(scratch.into());
    let args: Value = serde_json::from_str(r#"{"action": "screenshot"}"#).unwrap();
    let out: Value = serde_json::from_str(&tool.run(args, &ctx).await.unwrap()).unwrap();
    let asked = eyes.last_read.lock().unwrap().clone().unwrap().1;
    (out, asked)
}

#[tokio::test]
async fn a_shrunk_backend_shot_reports_its_read_size_and_maps_points_to_the_full_shot() {
    let dirs = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    // 2000x1000 is read at 1600x800: a point at (800,400) is (1000,500) on screen.
    let shot = screen_png(dirs.0.path(), 2000, 1000);
    let (out, asked) = read_fallback(shot, dirs.1.path(), "Next is at [POINT:800,400:Next].").await;
    assert_eq!(out["ok"], true, "{out}");
    assert!(asked.contains("The image is 1600x800 pixels"), "{asked}");
    assert!(asked.contains("[POINT:x,y:label]"), "{asked}");
    assert_eq!(
        out["vision"]["analysis"],
        "Next is at [POINT:1000,500:Next]."
    );
}

#[tokio::test]
async fn a_backend_shot_read_as_it_is_maps_one_to_one() {
    let dirs = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    let shot = screen_png(dirs.0.path(), 800, 600);
    let (out, asked) = read_fallback(shot, dirs.1.path(), "At [POINT:400,300:Save].").await;
    assert!(asked.contains("The image is 800x600 pixels"), "{asked}");
    assert_eq!(out["vision"]["analysis"], "At [POINT:400,300:Save].");
}
