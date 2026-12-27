//! Does the mouse really do what it is told, where it is told? Clicks,
//! double-clicks, scrolls, drags, types and points at things in a window this
//! test opens (`fixtures/practice_window.ps1`), then reads what the window
//! says reached it and where its things really are.
//!
//! `#[ignore]`d: it moves the real mouse for a few seconds. No screenshot is
//! sent anywhere: the vision model here is one that always refuses.
//!
//!   cargo test -p regent-tools --test computer_use_mouse -- --ignored --nocapture
#![cfg(windows)]

use async_trait::async_trait;
use regent_tools::domain::contracts::{AllowAll, ToolExecutor};
use regent_tools::domain::entities::ToolContext;
use regent_tools::domain::pointing::Candidate;
use regent_tools::domain::reading::Word;
use regent_tools::infra::computer_use::{
    Action, ClickKind, ComputerBackend, ComputerUseTool, PowerShellBackend,
};
use regent_tools::infra::screen::DesktopEyes;
use regent_tools::infra::screen::capture::MonitorShot;
use regent_tools::infra::screen::point_at::{Eyes, PointAtTool};
use serde_json::{Value, json};
use std::sync::Arc;
use std::time::{Duration, Instant};

#[path = "fixtures/practice.rs"]
mod practice;
use practice::Practice;

/// Reads the real screen on this computer, and never asks a model.
struct Local;

#[async_trait]
impl Eyes for Local {
    async fn find(&self, name: &str) -> Vec<Candidate> {
        DesktopEyes.find(name).await
    }
    fn cursor(&self) -> Option<(i32, i32)> {
        DesktopEyes.cursor()
    }
    async fn capture(&self) -> Result<Vec<MonitorShot>, String> {
        Err("no picture leaves this test".into())
    }
    async fn words(&self, screen: Option<u64>) -> Vec<Word> {
        DesktopEyes.words(screen).await
    }
    async fn ground(
        &self,
        _: &MonitorShot,
        _: &str,
        _: Option<&str>,
        _: &ToolContext,
    ) -> Result<String, String> {
        Err("no model in this test".into())
    }
}

#[tokio::test(flavor = "multi_thread")]
#[ignore = "moves the real mouse; run explicitly with --ignored"]
async fn the_mouse_and_the_pointer_land_where_things_really_are() {
    let window = Practice::open().await;
    let ctx = ToolContext::new(std::env::temp_dir(), Arc::new(AllowAll));
    let hand = PowerShellBackend::default();
    // Their mouse is where it was after every action, or it isn't theirs.
    let mouse = DesktopEyes.cursor();
    let untouched = || assert_eq!(DesktopEyes.cursor(), mouse, "the user's mouse moved");

    // Bare clicks, at known places: right, and quick.
    let (x, y) = window.middle("press");
    let mut times = Vec::new();
    for _ in 0..10 {
        let before = window.log().len();
        let start = Instant::now();
        hand.act(&Action::Click {
            x,
            y,
            kind: ClickKind::LEFT,
        })
        .await
        .unwrap();
        times.push(start.elapsed());
        untouched();
        window.heard("press click", before).await;
    }
    times.sort();
    println!("click: median {:?}, slowest {:?}", times[5], times[9]);

    let (x, y) = window.middle("twice");
    hand.act(&Action::Click {
        x,
        y,
        kind: ClickKind::DOUBLE,
    })
    .await
    .unwrap();
    window.heard("twice double Left", 0).await;
    tokio::time::sleep(Duration::from_millis(600)).await;
    hand.act(&Action::Click {
        x,
        y,
        kind: ClickKind::RIGHT,
    })
    .await
    .unwrap();
    window.heard("twice single Right", 0).await;

    // The tool itself, finding things by the words on them.
    let tool = ComputerUseTool::new(Arc::new(PowerShellBackend::default()), Arc::new(Local));
    let run = async |mut args: Value| {
        args["look"] = json!(false); // the look afterwards needs a model
        let start = Instant::now();
        let out = tool.execute(args.clone(), &ctx).await.unwrap();
        let took = start.elapsed().as_millis();
        let done = serde_json::from_str::<Value>(&out).unwrap();
        println!("{took:>5} ms  {}", done.get("note").unwrap_or(&done));
        untouched();
        out
    };
    let before = window.log().len();
    run(json!({"action": "click", "target": "the Press here button", "name": "Press here"})).await;
    window.heard("press click", before).await;
    let (x, y) = window.middle("wheel");
    run(json!({"action": "scroll", "x": x, "y": y, "direction": "down", "amount": 3})).await;
    window.heard("wheel -", 0).await;
    run(json!({"action": "drag", "target": "Blue card", "to_target": "Drop zone"})).await;
    let up = window.heard("card up", 0).await;
    assert!(up.contains("over-drop=True"), "{up}");
    let [x, y, _, h] = window.places["typed"];
    run(json!({"action": "click", "x": x + 60, "y": y + h / 2})).await;
    run(json!({"action": "type", "text": "100% (+ok) ñ 日本 {x}"})).await;
    window.heard("typed 100% (+ok) ñ 日本 {x}", 0).await;
    run(json!({"action": "key", "keys": "ctrl+a"})).await;
    window.heard("keys ctrl+a", 0).await;
    println!(
        "wheel: {:?}",
        window
            .log()
            .iter()
            .filter(|l| l.starts_with("wheel"))
            .count()
    );

    // Pointing: every edge within a few pixels of where the window drew it.
    let shared = window.dir.path().join("shared");
    std::fs::write(&shared, "").unwrap();
    let pointer = PointAtTool::new(Arc::new(Local), Some(shared));
    let point = async |target: &str, name: &str| {
        let start = Instant::now();
        let args = json!({"target": target, "name": name, "mark": "underline", "say": "Here."});
        let out = pointer.execute(args, &ctx).await.unwrap();
        println!("{:>5} ms  {out}", start.elapsed().as_millis());
        serde_json::from_str::<Value>(&out).unwrap()["point"].clone()
    };
    let rect = |v: &Value| -> [i32; 4] { serde_json::from_value(v.clone()).unwrap() };
    // Letters fill their line only partly, so up and down is looser.
    let on = |found: [i32; 4], name: &str| {
        let real = window.places[name];
        let ends = [found[0] - real[0], found[0] + found[2] - real[0] - real[2]];
        println!("          {name}: off by {ends:?} px left and right");
        assert!(
            ends.iter().all(|d| d.abs() <= 6),
            "{name}: {found:?}, really {real:?}"
        );
        assert!(found[1] >= real[1] - 3 && found[1] + found[3] <= real[1] + real[3] + 3);
    };
    let p = point("the word harbour in the text", "harbour lights were still").await;
    assert_eq!(p["via"], "text");
    let whole = "The harbour lights were still burning when the last boat came home.";
    let p = point("the second sentence", whole).await;
    assert_eq!(p["lines"].as_array().unwrap().len(), 2, "one stroke a line");
    on(rect(&p["lines"][0]), "sentence1");
    on(rect(&p["lines"][1]), "sentence2");
}
