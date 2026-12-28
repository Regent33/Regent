//! Unit tests for `point_at` with fake eyes (file-size rule; #[path]).
use super::*;
use crate::domain::contracts::DenyAll;
use crate::domain::pointing::Rect;
use std::sync::Mutex;

#[derive(Default)]
struct FakeEyes {
    found: Vec<Candidate>,
    answer: String,
    /// The picture model never answers.
    silent: bool,
    /// What the computer reads off the screen itself.
    words: Vec<Word>,
    captures: Mutex<u32>,
    /// What UI Automation was asked for, and what vision was told.
    searched: Mutex<Vec<String>>,
    names: Mutex<Vec<Option<String>>>,
}

#[async_trait]
impl Eyes for FakeEyes {
    async fn find(&self, name: &str) -> Vec<Candidate> {
        self.searched.lock().unwrap().push(name.to_owned());
        self.found.clone()
    }
    fn cursor(&self) -> Option<(i32, i32)> {
        Some((-100, 100))
    }
    async fn words(&self, _: Option<u64>) -> Vec<Word> {
        self.words.clone()
    }
    async fn capture(&self) -> Result<Vec<MonitorShot>, String> {
        *self.captures.lock().unwrap() += 1;
        Ok(vec![MonitorShot {
            index: 1,
            is_cursor_screen: true,
            bounds: Rect {
                x: -2880,
                y: 0,
                width: 2880,
                height: 1620,
            },
            jpeg: vec![0xFF, 0xD8, 0xFF],
            width: 1366,
            height: 768,
        }])
    }
    async fn ground(
        &self,
        _: &MonitorShot,
        _: &str,
        name: Option<&str>,
        _: &ToolContext,
    ) -> Result<String, String> {
        self.names.lock().unwrap().push(name.map(str::to_owned));
        if self.silent {
            std::future::pending::<()>().await;
        }
        Ok(self.answer.clone())
    }
}

fn tool(eyes: FakeEyes, shared: bool) -> (PointAtTool, Arc<FakeEyes>, tempfile::TempDir) {
    let dir = tempfile::tempdir().unwrap();
    let marker = dir.path().join("screen-share.on");
    if shared {
        std::fs::write(&marker, "").unwrap();
    }
    let eyes = Arc::new(eyes);
    let tool = PointAtTool::new(Arc::clone(&eyes) as Arc<dyn Eyes>, Some(marker));
    (tool, eyes, dir)
}

fn ctx() -> ToolContext {
    ToolContext::new(std::env::temp_dir(), Arc::new(DenyAll))
}

async fn point(tool: &PointAtTool, ctx: &ToolContext) -> String {
    tool.execute(json!({"target": "Export"}), ctx)
        .await
        .unwrap()
}

#[tokio::test]
async fn a_chat_platform_session_never_gets_the_screen() {
    let (tool, eyes, _dir) = tool(FakeEyes::default(), true);
    let out = point(&tool, &ctx().untrusted()).await;
    assert!(out.contains("chat-platform"), "{out}");
    assert_eq!(*eyes.captures.lock().unwrap(), 0);
}

#[tokio::test]
async fn with_sharing_off_nothing_is_captured() {
    let (tool, eyes, _dir) = tool(FakeEyes::default(), false);
    let out = point(&tool, &ctx()).await;
    assert!(out.contains("Share screen"), "{out}");
    assert_eq!(*eyes.captures.lock().unwrap(), 0);
}

#[tokio::test]
async fn a_ui_automation_hit_points_at_the_controls_centre_without_a_screenshot() {
    let found = vec![Candidate {
        name: "Export".into(),
        rect: Rect {
            x: -500,
            y: 200,
            width: 100,
            height: 40,
        },
    }];
    let (tool, eyes, _dir) = tool(
        FakeEyes {
            found,
            ..FakeEyes::default()
        },
        true,
    );
    let out: Value = serde_json::from_str(&point(&tool, &ctx()).await).unwrap();
    assert_eq!(out["point"]["x"], -450);
    assert_eq!(out["point"]["y"], 220);
    assert_eq!(out["point"]["via"], "uia");
    // The control's size, for a mark; the plain arrow unless asked.
    assert_eq!(
        (out["point"]["w"].as_i64(), out["point"]["h"].as_i64()),
        (Some(100), Some(40))
    );
    assert_eq!(out["point"]["mark"], "arrow");
    assert_eq!(*eyes.searched.lock().unwrap(), ["Export"]);
}

#[tokio::test]
async fn a_miss_falls_back_to_vision_mapped_onto_the_monitor() {
    let eyes = FakeEyes {
        answer: r#"{"success":true,"analysis":"there [POINT:683,384:export button]"}"#.into(),
        ..FakeEyes::default()
    };
    let (tool, _eyes, _dir) = tool(eyes, true);
    let raw = point(&tool, &ctx()).await;
    assert!(raw.len() < 500, "fits the tool.complete summary: {raw}");
    let out: Value = serde_json::from_str(&raw).unwrap();
    assert_eq!(
        (out["point"]["x"].as_i64(), out["point"]["y"].as_i64()),
        (Some(-1440), Some(810))
    );
    assert_eq!(out["point"]["label"], "export button");
    assert_eq!(out["point"]["via"], "vision");
}

#[tokio::test]
async fn vision_that_cannot_see_it_says_so() {
    let eyes = FakeEyes {
        answer: r#"{"success":true,"analysis":"[POINT:none]"}"#.into(),
        ..FakeEyes::default()
    };
    let (tool, _eyes, _dir) = tool(eyes, true);
    let out = point(&tool, &ctx()).await;
    assert!(out.contains("could not find"), "{out}");
    // Owner repro 2026-10-18: after a miss the model searched folders and
    // told them After Effects "isn't installed" while it sat in the taskbar.
    assert!(out.contains("not whether it is installed"), "{out}");
}

#[tokio::test]
async fn a_mark_goes_round_the_outline_vision_gave() {
    let eyes = FakeEyes {
        answer: "[POINT:683,384:hypotenuse] [BOX:400,200,966,568]".into(),
        ..FakeEyes::default()
    };
    let (tool, _eyes, _dir) = tool(eyes, true);
    let args = json!({"target": "the longest side", "mark": "circle"});
    let out: Value = serde_json::from_str(&tool.execute(args, &ctx()).await.unwrap()).unwrap();
    let p = &out["point"];
    assert_eq!((p["x"].as_i64(), p["y"].as_i64()), (Some(-1440), Some(810)));
    assert_eq!((p["w"].as_i64(), p["h"].as_i64()), (Some(1194), Some(776)));
    assert_eq!(p["mark"], "circle");
    // A mark it doesn't know is the arrow, never an error.
    let args = json!({"target": "the longest side", "mark": "sparkles"});
    let out: Value = serde_json::from_str(&tool.execute(args, &ctx()).await.unwrap()).unwrap();
    assert_eq!(out["point"]["mark"], "arrow");
}

// Live 2026-10-18: every target was a sentence ("the Layout tab in the Word
// ribbon"), which no control is named, so UI Automation never found one.
#[tokio::test]
async fn ui_automation_searches_the_name_and_vision_hears_it_too() {
    let eyes = FakeEyes {
        answer: "[POINT:683,384:Layout]".into(),
        ..FakeEyes::default()
    };
    let (tool, eyes, _dir) = tool(eyes, true);
    let args = json!({"target": "the Layout tab in the Word ribbon", "name": "Layout"});
    let out: Value = serde_json::from_str(&tool.execute(args, &ctx()).await.unwrap()).unwrap();
    assert_eq!(out["point"]["via"], "vision", "UI Automation found nothing");
    assert_eq!(*eyes.searched.lock().unwrap(), ["Layout"]);
    assert_eq!(*eyes.names.lock().unwrap(), [Some("Layout".to_owned())]);
}

#[tokio::test]
async fn a_description_alone_goes_straight_to_vision_and_lines_are_traced() {
    let eyes = FakeEyes {
        answer: "[POINT:683,384:hypotenuse c] [LINE:0,768,1366,0]".into(),
        ..FakeEyes::default()
    };
    let (tool, eyes, _dir) = tool(eyes, true);
    let args = json!({"target": "the slanted side of the triangle", "mark": "underline"});
    let out: Value = serde_json::from_str(&tool.execute(args, &ctx()).await.unwrap()).unwrap();
    let p = &out["point"];
    assert!(
        eyes.searched.lock().unwrap().is_empty(),
        "no name to search"
    );
    assert_eq!(p["line"], json!([-2880, 1619, -1, 0]));
    assert_eq!(p["mark"], "trace", "a side is traced, not underlined");
    assert_eq!(p["label"], "hypotenuse c");
}

fn export_to_pdf() -> Vec<Candidate> {
    vec![Candidate {
        name: "Export to PDF".into(),
        rect: Rect {
            x: -500,
            y: 200,
            width: 100,
            height: 40,
        },
    }]
}

// Live 2026-10-18: "c" (a triangle's side) matched the weather widget's
// "27°C" and won outright; vision had the line. A partial name now has to
// agree with vision.
#[tokio::test]
async fn a_partial_name_vision_disagrees_with_loses_to_vision() {
    let eyes = FakeEyes {
        found: export_to_pdf(),
        answer: "[POINT:683,384:export]".into(),
        ..FakeEyes::default()
    };
    let (tool, _eyes, _dir) = tool(eyes, true);
    let out: Value = serde_json::from_str(&point(&tool, &ctx()).await).unwrap();
    assert_eq!(out["point"]["via"], "vision");
    assert_eq!(
        (out["point"]["x"].as_i64(), out["point"]["y"].as_i64()),
        (Some(-1440), Some(810))
    );
}

#[tokio::test]
async fn a_partial_name_vision_agrees_with_keeps_its_exact_rectangle() {
    // (1153, 104) in the 1366x768 shot is (-448, 219) on screen: on the button.
    let eyes = FakeEyes {
        found: export_to_pdf(),
        answer: "[POINT:1153,104:export]".into(),
        ..FakeEyes::default()
    };
    let (tool, _eyes, _dir) = tool(eyes, true);
    let out: Value = serde_json::from_str(&point(&tool, &ctx()).await).unwrap();
    assert_eq!(out["point"]["via"], "uia");
    assert_eq!(
        (out["point"]["x"].as_i64(), out["point"]["y"].as_i64()),
        (Some(-450), Some(220))
    );
}

// Live 2026-10-19: VS Code's invisible "Extensions" in the top bar matched
// exactly and won; the real icon is on the Activity Bar. Vision referees
// exact names too: the element it lands on wins, whatever its rank.
#[tokio::test]
async fn vision_picks_between_name_matches_even_over_an_exact_one() {
    let mut found = export_to_pdf(); // partial, at (-450, 220)
    found.insert(
        0,
        Candidate {
            name: "Export".into(), // exact, but far from what vision sees
            rect: Rect {
                x: -100,
                y: 1500,
                width: 40,
                height: 40,
            },
        },
    );
    let eyes = FakeEyes {
        found,
        answer: "[POINT:1153,104:export]".into(),
        ..FakeEyes::default()
    };
    let (tool, _eyes, _dir) = tool(eyes, true);
    let out: Value = serde_json::from_str(&point(&tool, &ctx()).await).unwrap();
    assert_eq!(out["point"]["via"], "uia");
    assert_eq!(
        (out["point"]["x"].as_i64(), out["point"]["y"].as_i64()),
        (Some(-450), Some(220)),
        "the element vision landed on, at its exact rectangle"
    );
}

// The same live case: vision got the Activity Bar but an icon off (70 px);
// the named icon nearest its answer wins, at its exact rectangle.
#[tokio::test]
async fn a_near_miss_snaps_to_the_nearest_named_element() {
    // (1153, 140) in the 1366x768 shot is (-448, 295): 55 px below the button.
    let eyes = FakeEyes {
        found: export_to_pdf(),
        answer: "[POINT:1153,140:export]".into(),
        ..FakeEyes::default()
    };
    let (tool, _eyes, _dir) = tool(eyes, true);
    let out: Value = serde_json::from_str(&point(&tool, &ctx()).await).unwrap();
    assert_eq!(out["point"]["via"], "uia");
    assert_eq!(
        (out["point"]["x"].as_i64(), out["point"]["y"].as_i64()),
        (Some(-450), Some(220))
    );
}

// Live, 2026-10-19: the model quoted the button's text in `target` and left
// `name` out. Both now get the quoted text.
#[tokio::test]
async fn a_name_quoted_in_the_target_is_searched_and_told_to_vision() {
    let eyes = FakeEyes {
        answer: "[POINT:683,384:Get started free]".into(),
        ..FakeEyes::default()
    };
    let (tool, eyes, _dir) = tool(eyes, true);
    let args =
        json!({"target": "the black \"Get started free\" button in the top nav", "say": "here"});
    tool.execute(args, &ctx()).await.unwrap();
    assert_eq!(*eyes.searched.lock().unwrap(), ["Get started free"]);
    assert_eq!(
        *eyes.names.lock().unwrap(),
        [Some("Get started free".to_owned())]
    );
}

// No name at all: the label vision read off the thing is searched after it
// answers, and a near miss snaps to that element's exact rectangle.
#[tokio::test]
async fn without_a_name_visions_label_is_searched_and_snapped_to() {
    let eyes = FakeEyes {
        found: export_to_pdf(),
        answer: "[POINT:1153,140:export]".into(),
        ..FakeEyes::default()
    };
    let (tool, eyes, _dir) = tool(eyes, true);
    let args = json!({"target": "the export button near the top right", "say": "here"});
    let out: Value = serde_json::from_str(&tool.execute(args, &ctx()).await.unwrap()).unwrap();
    assert_eq!(*eyes.searched.lock().unwrap(), ["export"]);
    assert_eq!(out["point"]["via"], "uia");
    assert_eq!(
        (out["point"]["x"].as_i64(), out["point"]["y"].as_i64()),
        (Some(-450), Some(220))
    );
}

#[path = "point_at_text.rs"]
mod text;
