//! The tool settles, then looks, in the same call (fake backend and eyes).
use super::*;
use crate::domain::contracts::AllowAll;
use crate::domain::pointing::Rect;
use crate::domain::pressable::Thing;
use crate::domain::reading::Word;
use crate::infra::computer_use::fakes::{FakeEyes, RecBackend};
use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::Ordering;

fn tool(eyes: FakeEyes) -> (ComputerUseTool, Arc<FakeEyes>) {
    let eyes = Arc::new(eyes);
    let mut tool = ComputerUseTool::new(Arc::new(RecBackend::default()), eyes.clone());
    // Whatever REGENT_HOME says on this machine, nobody is sharing.
    tool.share_marker = None;
    (tool, eyes)
}

fn no_display() -> (ComputerUseTool, Arc<FakeEyes>) {
    tool(FakeEyes {
        capture_works: false,
        ..FakeEyes::new()
    })
}

fn ctx(scratch: &Path) -> ToolContext {
    ToolContext::new(std::env::temp_dir(), Arc::new(AllowAll)).with_scratch_dir(scratch.into())
}

// Addressed, so the foreground guard never refuses it on the test machine.
const FOCUS: &str = r#"{"action": "focus_window", "window_id": 1}"#;

async fn run(tool: &ComputerUseTool, args: &str, dir: &Path) -> Value {
    let args: Value = serde_json::from_str(args).unwrap();
    serde_json::from_str(&tool.run(args, &ctx(dir)).await.unwrap()).unwrap()
}

#[tokio::test]
async fn an_action_waits_for_the_repaint_then_returns_the_screen_as_it_settled() {
    let dir = tempfile::tempdir().unwrap();
    let (tool, eyes) = tool(FakeEyes {
        busy_ms: 600,
        ..FakeEyes::new()
    });
    let out = run(&tool, FOCUS, dir.path()).await;
    assert_eq!(out["ok"], true, "{out}");
    assert_eq!(out["settled"], true);
    // It repainted until 600 ms, then held 300 ms: ~900, never ~300, and not
    // the 2 s it waits at most. A busy computer takes a little longer.
    let waited = out["waited_ms"].as_u64().unwrap();
    assert!((800..=1500).contains(&waited), "waited {waited} ms");
    assert!(
        eyes.read_at_ms.load(Ordering::SeqCst) >= 800,
        "read after the settle"
    );
    assert_eq!(out["vision"]["analysis"], "the Next page");
    // The picture vision read is the one handed back, in the scratch area.
    let image = out["image_path"].as_str().unwrap();
    assert!(image.starts_with(&dir.path().display().to_string()));
    assert_eq!(std::fs::read(image).unwrap(), [0xFF, 0xD8, 0xFF, 1]);
    let read = eyes.last_read.lock().unwrap().clone().unwrap();
    assert_eq!(read.0, image);
}

#[tokio::test]
async fn a_failed_look_never_fails_the_action() {
    let dir = tempfile::tempdir().unwrap();
    let (tool, _) = tool(FakeEyes {
        says: Err("vision is down".into()),
        ..FakeEyes::new()
    });
    let out = run(&tool, FOCUS, dir.path()).await;
    assert_eq!(out["ok"], true, "{out}");
    assert_eq!(out["look_error"], "vision is down");
    assert!(out["vision"].is_null());
    // No display at all: the same.
    let (tool, _) = no_display();
    let out = run(&tool, FOCUS, dir.path()).await;
    assert_eq!(out["ok"], true, "{out}");
    assert_eq!(out["look_error"], "no display");
}

#[tokio::test]
async fn a_frame_error_ends_the_settle_but_the_look_still_happens() {
    let dir = tempfile::tempdir().unwrap();
    let (tool, eyes) = tool(FakeEyes {
        frames_work: false,
        ..FakeEyes::new()
    });
    let out = run(&tool, FOCUS, dir.path()).await;
    assert_eq!(out["settled"], false);
    assert_eq!(eyes.reads.load(Ordering::SeqCst), 1);
    assert_eq!(out["vision"]["success"], true);
}

#[tokio::test]
async fn look_false_skips_the_read_and_the_wait() {
    let dir = tempfile::tempdir().unwrap();
    // A screen that would take ~900 ms to settle: skipping must not wait for it.
    let busy = FakeEyes {
        busy_ms: 600,
        ..FakeEyes::new()
    };
    let (tool, eyes) = tool(busy);
    let args = r#"{"action": "focus_window", "window_id": 1, "look": false}"#;
    let out = run(&tool, args, dir.path()).await;
    assert_eq!(out["ok"], true);
    // Same shape as a settled result; nothing was waited for or sampled.
    assert_eq!(out["settled"], false, "{out}");
    assert_eq!(out["waited_ms"], 0, "{out}");
    assert_eq!(eyes.frames.load(Ordering::SeqCst), 0, "no settle sampling");
    assert!(out["vision"].is_null() && out.get("look_error").is_none());
    assert_eq!(eyes.reads.load(Ordering::SeqCst), 0);
}

/// In the owner's Paint call each click came back empty while the screen was
/// shared, so a screenshot followed every one: 3 seconds more, five times over.
#[tokio::test]
async fn a_shared_screen_is_read_by_this_computer_and_no_picture_is_taken() {
    let dir = tempfile::tempdir().unwrap();
    let eyes = FakeEyes {
        words: ["Untitled", "-", "Paint", "File"].map(word).into(),
        pressable: vec![pressable("Shape fill")],
        ..FakeEyes::new()
    };
    let (tool, eyes) = tool_with_share(dir.path(), eyes);
    let out = run(&tool, FOCUS, dir.path()).await;
    assert_eq!(out["settled"], true, "{out}");
    assert_eq!(out["can_press"], "Shape fill");
    let read = out["vision"]["analysis"].as_str().unwrap();
    assert!(read.contains("Untitled - Paint"), "{read}");
    assert_eq!(eyes.reads.load(Ordering::SeqCst), 0, "no picture is sent");
    assert!(out.get("look_error").is_none() && out["image_path"].is_null());
    // A question needs a picture, and theirs is the screen they share.
    let ask = FOCUS.replace('}', r#", "question": "Is it red?"}"#);
    let out = run(&tool, &ask, dir.path()).await;
    assert_eq!(out["vision"]["success"], true);
    assert_eq!(eyes.reads.load(Ordering::SeqCst), 1);
}

fn word(text: &str) -> Word {
    Word {
        text: text.into(),
        rect: Rect {
            x: 10,
            y: 10,
            width: 60,
            height: 20,
        },
        line: 0,
        front: true,
    }
}

fn pressable(name: &str) -> Thing {
    Thing {
        name: name.into(),
        rect: Rect {
            x: 0,
            y: 0,
            width: 80,
            height: 30,
        },
        enabled: true,
        ..Thing::default()
    }
}

#[tokio::test]
async fn a_look_and_a_screenshot_name_what_can_be_pressed() {
    let dir = tempfile::tempdir().unwrap();
    let (tool, _) = tool(FakeEyes {
        pressable: vec![pressable("Rectangle"), pressable("Shape fill")],
        ..FakeEyes::new()
    });
    for args in [FOCUS, r#"{"action": "screenshot"}"#] {
        let out = run(&tool, args, dir.path()).await;
        assert_eq!(out["can_press"], "Rectangle, Shape fill", "{args}");
        assert_eq!(out["vision"]["success"], true, "{args}");
    }
}

fn tool_with_share(dir: &Path, eyes: FakeEyes) -> (ComputerUseTool, Arc<FakeEyes>) {
    let (mut tool, eyes) = tool(eyes);
    let marker = dir.join("screen-share.on");
    std::fs::write(&marker, "").unwrap();
    tool.share_marker = Some(marker);
    (tool, eyes)
}

#[tokio::test]
async fn a_screenshot_uses_the_native_capture_and_falls_back_to_the_backend() {
    let dir = tempfile::tempdir().unwrap();
    let (tool, eyes) = tool(FakeEyes::new());
    let shot = r#"{"action": "screenshot", "question": "what?"}"#;
    let out = run(&tool, shot, dir.path()).await;
    assert_eq!(out["ok"], true, "{out}");
    assert_eq!(out["vision"]["analysis"], "the Next page");
    assert!(out.get("settled").is_none(), "a screenshot changes nothing");
    assert_eq!(eyes.reads.load(Ordering::SeqCst), 1);

    let (tool, _) = self::tool(FakeEyes {
        says: Err("vision is down".into()),
        ..FakeEyes::new()
    });
    let out = run(&tool, shot, dir.path()).await;
    assert_eq!(out["ok"], false, "a screenshot IS the read: {out}");

    let (tool, eyes) = no_display();
    let out = run(&tool, shot, dir.path()).await;
    assert_eq!(out["ok"], true, "{out}");
    assert_eq!(out["note"], "done", "the backend took it");
    assert_eq!(eyes.reads.load(Ordering::SeqCst), 0, "it had no picture");
}

fn shot(bounds: Rect) -> MonitorShot {
    MonitorShot {
        bounds,
        ..FakeEyes::new().shot()
    }
}

fn at(x: i32, width: i32, height: i32) -> Rect {
    Rect {
        x,
        y: 0,
        width,
        height,
    }
}

#[test]
fn points_in_the_picture_become_points_on_the_screen() {
    // 2560x1600 screen read through a 1600x1000 picture: 1.6 times.
    let s = shot(at(0, 2560, 1600));
    assert_eq!(
        screen_points("Click [POINT:800,500:Save] now", &s, None),
        "Click [POINT:1280,800:Save] now"
    );
    // Every tag, with its label and screen suffix kept; none stays none.
    assert_eq!(
        screen_points(
            "[POINT:0,0] [POINT:1600,1000:a:screen2] [POINT:none]",
            &s,
            None
        ),
        "[POINT:0,0] [POINT:2559,1599:a:screen2] [POINT:none]"
    );
    assert_eq!(screen_points("no point here", &s, None), "no point here");
}

#[test]
fn a_monitor_left_of_the_primary_keeps_its_negative_x() {
    // 1920x1080 at x = -1920, 1600x900 picture: 800 is 960 in, so -960.
    let s = MonitorShot {
        height: 900,
        ..shot(at(-1920, 1920, 1080))
    };
    assert_eq!(
        screen_points("[POINT:800,450:Next]", &s, None),
        "[POINT:-960,540:Next]"
    );
}

#[tokio::test]
async fn the_read_is_told_the_picture_size_and_comes_back_in_screen_pixels() {
    let dir = tempfile::tempdir().unwrap();
    let (tool, eyes) = tool(FakeEyes {
        says: Ok("The button is at [POINT:800,500:Next].".into()),
        ..FakeEyes::new()
    });
    let out = run(&tool, FOCUS, dir.path()).await;
    assert_eq!(
        out["vision"]["analysis"],
        "The button is at [POINT:1280,800:Next]."
    );
    let asked = eyes.last_read.lock().unwrap().clone().unwrap().1;
    assert!(asked.contains("The image is 1600x1000 pixels"), "{asked}");
    assert!(asked.contains("[POINT:x,y:label]"), "{asked}");
}
