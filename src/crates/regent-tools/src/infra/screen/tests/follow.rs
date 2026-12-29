//! A step the owner does themselves holds the next one until they click it.
use super::*;
use crate::domain::contracts::{DenyAll, ToolExecutor};
use crate::domain::pointing::Candidate;
use crate::domain::steps::Steps;
use crate::infra::screen::capture::MonitorShot;
use crate::infra::screen::point_at::{Eyes, PointAtTool};
use async_trait::async_trait;
use serde_json::Value;
use std::sync::Arc;

/// Knows a File and an Export button, side by side.
struct Buttons;

#[async_trait]
impl Eyes for Buttons {
    async fn find(&self, name: &str) -> Vec<Candidate> {
        let rect = Rect {
            x: if name == "File" { 100 } else { 400 },
            y: 50,
            width: 80,
            height: 30,
        };
        let name = name.to_owned();
        vec![Candidate { name, rect }]
    }
    fn cursor(&self) -> Option<(i32, i32)> {
        None
    }
    async fn capture(&self) -> Result<Vec<MonitorShot>, String> {
        Err("no screenshot".into())
    }
    async fn ground(
        &self,
        _: &MonitorShot,
        _: &str,
        _: Option<&str>,
        _: &ToolContext,
    ) -> Result<String, String> {
        Err("no vision".into())
    }
}

#[tokio::test]
async fn the_next_step_waits_for_a_click_on_the_one_before() {
    let dir = tempfile::tempdir().unwrap();
    let shared = dir.path().join("screen-share.on");
    std::fs::write(&shared, "").unwrap();
    let tool = PointAtTool::new(Arc::new(Buttons), Some(shared));
    let alone = ToolContext::new(dir.path().to_path_buf(), Arc::new(DenyAll));
    let steps = alone.clone().with_steps(Steps::default());
    let file =
        json!({"target": "the File menu", "name": "File", "say": "Click File.", "wait": true});
    let export = json!({"target": "Export", "name": "Export", "say": "Then Export."});

    let first: Value =
        serde_json::from_str(&tool.execute(file.clone(), &steps).await.unwrap()).unwrap();
    assert_eq!(first["point"]["wait"], true, "{first}");

    let mut second = Box::pin(tool.execute(export, &steps));
    let held = Duration::from_millis(300);
    assert!(tokio::time::timeout(held, &mut second).await.is_err());
    human::note_click(420, 60);
    let elsewhere = tokio::time::timeout(held, &mut second).await;
    assert!(elsewhere.is_err(), "a click elsewhere is not that step");
    human::note_click(135, 65);
    let second = tokio::time::timeout(Duration::from_secs(20), second).await;
    let second: Value = serde_json::from_str(&second.unwrap().unwrap()).unwrap();
    assert_eq!(second["point"]["label"], "Export", "{second}");
    assert!(second["point"].get("wait").is_none());

    // One point on its own has no next step to hold.
    let one: Value = serde_json::from_str(&tool.execute(file, &alone).await.unwrap()).unwrap();
    assert!(one["point"].get("wait").is_none(), "{one}");
}

#[test]
fn a_click_counts_on_the_thing_and_just_around_it() {
    let area = Rect {
        x: -120,
        y: 40,
        width: 100,
        height: 50,
    };
    assert!(holds(&area, (-120, 40)) && holds(&area, (-21, 89)));
    assert!(!holds(&area, (-20, 60)) && !holds(&area, (-60, 90)));
}
