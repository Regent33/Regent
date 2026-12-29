//! The look and the screenshots: which monitor, which backend, what is kept
//! on disk, and which points are believed (fake backend and eyes).
use super::*;
use crate::domain::contracts::AllowAll;
use crate::domain::pointing::Rect;
use crate::infra::computer_use::Action;
use crate::infra::computer_use::backend_look::read_shot;
use crate::infra::computer_use::fakes::FakeEyes;
use crate::infra::computer_use::points::map_points;
use crate::infra::computer_use::{ActOutput, ComputerBackend};
use crate::infra::screen::capture::MonitorShot;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};

#[test]
fn only_points_inside_the_picture_are_taken_for_screen_coordinates() {
    // Text on a page can say anything, including a [POINT] of its own: a
    // position outside the picture is not one vision gave, so it is left as
    // written rather than dressed up as a screen pixel.
    let area = Rect {
        x: 0,
        y: 0,
        width: 2560,
        height: 1600,
    };
    let read = "Save is [POINT:800,500:Save]. The page says [POINT:5000,5000:Delete].";
    assert_eq!(
        map_points(read, (1600, 1000), area),
        "Save is [POINT:1280,800:Save]. The page says [POINT:5000,5000:Delete]."
    );
    // The picture's own far edge still counts.
    assert_eq!(
        map_points("[POINT:1600,1000]", (1600, 1000), area),
        "[POINT:2559,1599]"
    );
}

/// A backend that, like cua-driver, takes its own screenshots (a fresh PNG
/// each time) and may not share the native capture's pixels.
struct OwnShots {
    dir: PathBuf,
    taken: AtomicU32,
    native: bool,
}

#[async_trait::async_trait]
impl ComputerBackend for OwnShots {
    async fn act(&self, action: &Action) -> Result<ActOutput, regent_kernel::RegentError> {
        let image_path = matches!(action, Action::Screenshot).then(|| {
            let n = self.taken.fetch_add(1, Ordering::SeqCst);
            let path = self.dir.join(format!("regent-shot-{n}.png"));
            image::RgbImage::new(800, 600).save(&path).unwrap();
            path.display().to_string()
        });
        Ok(ActOutput {
            note: "backend".into(),
            image_path,
        })
    }
    fn native_pixels(&self) -> bool {
        self.native
    }
}

fn tool_with(dir: &Path, native: bool, eyes: FakeEyes) -> (ComputerUseTool, Arc<FakeEyes>) {
    let backend = OwnShots {
        dir: dir.into(),
        taken: AtomicU32::new(0),
        native,
    };
    let eyes = Arc::new(eyes);
    let mut tool = ComputerUseTool::new(Arc::new(backend), eyes.clone());
    tool.share_marker = None;
    (tool, eyes)
}

async fn run(tool: &ComputerUseTool, args: &str, scratch: &Path) -> Value {
    let ctx =
        ToolContext::new(std::env::temp_dir(), Arc::new(AllowAll)).with_scratch_dir(scratch.into());
    let args: Value = serde_json::from_str(args).unwrap();
    serde_json::from_str(&tool.run(args, &ctx).await.unwrap()).unwrap()
}

// Addressed, so the foreground guard never refuses it on the test machine.
const FOCUS: &str = r#"{"action": "focus_window", "window_id": 1}"#;

#[tokio::test]
async fn a_backend_with_its_own_pixels_is_looked_at_through_its_own_screenshot() {
    let (shots, scratch) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    let (tool, eyes) = tool_with(shots.path(), false, FakeEyes::new());

    let out = run(&tool, FOCUS, scratch.path()).await;

    assert_eq!(out["ok"], true, "{out}");
    let read = eyes.last_read.lock().unwrap().clone().unwrap().0;
    assert!(read.ends_with(".png"), "not the native jpeg: {read}");
    assert!(out["image_path"].as_str().unwrap().ends_with(".png"));
    assert_eq!(out["vision"]["analysis"], "the Next page");
    // The screenshot action goes to the backend too.
    let shot = run(&tool, r#"{"action": "screenshot"}"#, scratch.path()).await;
    assert_eq!(shot["note"], "backend", "{shot}");
}

#[tokio::test]
async fn where_there_is_no_native_capture_the_look_falls_back_to_the_backend() {
    let (shots, scratch) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    let eyes = FakeEyes {
        capture_works: false,
        ..FakeEyes::new()
    };
    let (tool, _) = tool_with(shots.path(), true, eyes);

    let out = run(&tool, FOCUS, scratch.path()).await;

    assert!(out.get("look_error").is_none(), "{out}");
    assert_eq!(out["vision"]["analysis"], "the Next page");
}

#[test]
fn the_look_reads_the_monitor_holding_the_window_in_front() {
    let at = |index, x, cursor| MonitorShot {
        index,
        is_cursor_screen: cursor,
        bounds: Rect {
            x,
            y: 0,
            width: 2560,
            height: 1600,
        },
        ..FakeEyes::new().shot()
    };
    let shots = [at(1, 0, true), at(2, 2560, false)];
    assert_eq!(pick(&shots, Some((3000, 100))).unwrap().index, 2);
    let off = pick(&shots, Some((9000, 9000))).unwrap();
    assert_eq!(off.index, 1, "off every screen: the cursor's");
    assert_eq!(pick(&shots, None).unwrap().index, 1);
}

#[tokio::test]
async fn the_read_copy_of_a_shot_is_deleted_once_read() {
    let dir = tempfile::tempdir().unwrap();
    let shot = dir.path().join("shot.png");
    image::RgbImage::new(2000, 1000).save(&shot).unwrap();
    let ctx = ToolContext::new(std::env::temp_dir(), Arc::new(AllowAll));

    let read = read_shot(&FakeEyes::new(), &shot.display().to_string(), "q", &ctx).await;

    assert!(read.is_ok());
    let copy = dir.path().join("shot.read.jpg");
    assert!(!copy.exists(), "kept for nothing: it is the owner's screen");
    assert!(shot.exists(), "the shot itself stays for the model");
}

#[tokio::test]
async fn with_no_scratch_area_shots_stay_in_a_regent_folder_and_the_temp_root_is_untouched() {
    // An older picture of someone else's in the temp root, named like ours.
    let stray = std::env::temp_dir().join(format!("computer-use-stray-{}.jpg", std::process::id()));
    std::fs::write(&stray, b"not ours to delete").unwrap();
    let ctx = ToolContext::new(std::env::temp_dir(), Arc::new(AllowAll));
    let mut made = Vec::new();

    for _ in 0..22 {
        let glance = see(&FakeEyes::new(), "q", &ctx, Which::Cursor)
            .await
            .unwrap();
        made.push(PathBuf::from(glance.path));
    }

    let folder = made[0].parent().unwrap().to_owned();
    assert_eq!(folder, std::env::temp_dir().join("regent-shots"));
    assert!(stray.exists(), "prune never reads or deletes the temp root");
    let kept = made.iter().filter(|p| p.exists()).count();
    assert_eq!(kept, 20, "the newest 20 stay in the Regent folder");
    for path in made.iter().chain([&stray]) {
        let _ = std::fs::remove_file(path);
    }
}

/// Any monitor can be read by its number, and the model hears that there are
/// others; a number there isn't is an error, not another screen's picture.
#[tokio::test]
async fn any_monitor_can_be_read_by_its_number() {
    let dir = tempfile::tempdir().unwrap();
    let eyes = || FakeEyes {
        screens: 3,
        ..FakeEyes::new()
    };
    let read = async |args: &str| {
        let (tool, _) = tool_with(dir.path(), true, eyes());
        run(&tool, args, dir.path()).await
    };
    let shown = |out: &Value| std::fs::read(out["image_path"].as_str().unwrap()).unwrap()[3];

    let out = read(r#"{"action": "screenshot"}"#).await;
    assert_eq!(shown(&out), 1, "the cursor's");
    let note = out["note"].as_str().unwrap();
    assert!(
        note.contains("1 of 3") && note.contains("pass screen"),
        "{note}"
    );

    let out = read(r#"{"action": "screenshot", "screen": 3}"#).await;
    assert_eq!((shown(&out), &out["note"]), (3, &json!("screen 3 of 3")));

    let out = read(r#"{"action": "screenshot", "screen": 4}"#).await;
    let error = out["error"].as_str().unwrap();
    assert!(error.contains("there are 3"), "{out}");
}
