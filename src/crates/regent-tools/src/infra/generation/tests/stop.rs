//! Stop, while a clip is being made.

use super::Provider;
use super::rig::*;
use super::video_tests::{FILM, higgsfield, mp4, openrouter, tool};
use serde_json::json;
use std::time::Duration;

/// Stop drops the call. Higgsfield can still call it off while it waits.
#[tokio::test]
async fn stop_calls_the_job_off() {
    let fake = higgsfield(|_| json!({"status": "queued"})).await;
    let (_dir, ctx) = session(&Person::paying());
    let tool = tool(chosen(Provider::Higgsfield, FILM), &fake);
    let waiting = async {
        while !fake.lines().iter().any(|l| l.contains("/status")) {
            tokio::time::sleep(Duration::from_millis(2)).await;
        }
    };
    tokio::select! {
        made = call(&tool, json!({"prompt": "waves"}), &ctx) => panic!("{made}"),
        () = waiting => {}
    }
    for _ in 0..200 {
        if fake.lines().iter().any(|l| l == "POST /requests/r1/cancel") {
            return;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    panic!("never called off: {:?}", fake.lines());
}

/// It can't be called off there, and it is paid for: it isn't thrown away.
#[tokio::test]
async fn a_clip_made_anyway_after_stop_is_kept() {
    let fake = Fake::new(openrouter).await;
    let (dir, ctx) = session(&Person::paying());
    let tool = tool(chosen(Provider::OpenRouter, "maker/film-1"), &fake);
    let waiting = async {
        while !fake.lines().iter().any(|l| l == "GET /videos/vid-1") {
            tokio::time::sleep(Duration::from_millis(1)).await;
        }
    };
    tokio::select! {
        made = call(&tool, json!({"prompt": "waves"}), &ctx) => panic!("{made}"),
        () = waiting => {}
    }
    let folder = dir.path().join("artifacts/video-gen");
    for _ in 0..200 {
        let mut files = std::fs::read_dir(&folder).unwrap().flatten();
        let clip = files.find(|f| f.path().extension().is_some_and(|e| e == "mp4"));
        if let Some(clip) = clip {
            assert_eq!(std::fs::read(clip.path()).unwrap(), mp4());
            return;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    panic!("the clip is gone: {:?}", fake.lines());
}
