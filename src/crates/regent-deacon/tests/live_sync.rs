//! Does an action land on the screen it is read from? Bug A1: computer-use and
//! vision out of sync. A test window ("Regent Sync Test", see
//! `fixtures/sync_window.ps1`) answers a click with a spinner at once and a
//! fresh word 100-800 ms later, as real apps do. Twenty trials each click
//! "Next" and read the screen; a trial passes when the read shows that
//! trial's word.
//!
//! `#[ignore]`d: it CLICKS ON THE REAL DESKTOP and spends vision calls. Warn
//! the owner, keep their hands off the mouse and keyboard, then:
//!
//!   cargo test -p regent-deacon -j 4 --test live_sync -- --ignored --nocapture
//!
//! `REGENT_SYNC_MODE=baseline` is the old way: click by x,y with `look:false`,
//! then take a screenshot straight away. The default is the new way: one
//! `click target="Next"` and the read it returns.
//!
//! The vision route is the owner's own, built the way the deacon builds it at
//! boot: config.yaml is copied into a temp home before Regent's loader reads
//! it, keys are merged from the real home's env file, and the deacon's
//! `export_vision_route` turns them into the `REGENT_VISION_*` variables the
//! screen read uses. Nothing is written to the real home; no key is printed.
//!
//! It writes `target/live_sync_report.json` (override the folder with
//! `CARGO_TARGET_DIR`): pass count and p50/p95 act-to-read milliseconds.
#![cfg(windows)]

use regent_tools::domain::contracts::AllowAll;
use regent_tools::domain::entities::ToolContext;
use regent_tools::infra::computer_use::{
    Action, ComputerBackend, ComputerUseTool, PowerShellBackend,
};
use regent_tools::infra::screen::DesktopEyes;
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Arc;
use std::time::{Duration, Instant};

#[path = "live_sync/support.rs"]
mod support;
use support::*;

const TITLE: &str = "Regent Sync Test";
const TRIALS: usize = 20;
const QUESTION: &str = "What exact text does the large label in the Regent Sync Test window show?";

#[tokio::test]
#[ignore = "clicks on the real desktop and spends vision calls; run by hand"]
async fn twenty_clicks_each_read_back_the_screen_they_produced() {
    let baseline = std::env::var("REGENT_SYNC_MODE").as_deref() == Ok("baseline");
    let scratch = tempfile::tempdir().unwrap();
    // The one test in this binary: nothing else reads the environment yet.
    export_owner_vision_route(scratch.path());
    // SAFETY: set before any other thread reads it.
    unsafe { std::env::set_var("REGENT_COMPUTER_USE", "1") };
    let log = scratch.path().join("words.log");
    let script = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/sync_window.ps1"
    );
    let _window = Fixture(
        Command::new("powershell")
            .args([
                "-NoProfile",
                "-ExecutionPolicy",
                "Bypass",
                "-STA",
                "-File",
                script,
            ])
            .arg("-Log")
            .arg(&log)
            .spawn()
            .expect("powershell starts"),
    );

    let backend = Arc::new(PowerShellBackend::default());
    let eyes = DesktopEyes;
    let bounds = window_bounds(&log).await;
    let listing = backend.act(&Action::ListWindows).await.unwrap().note;
    let rows: Value = serde_json::from_str(&listing).unwrap();
    let window_id = rows
        .as_array()
        .and_then(|rows| {
            rows.iter().find_map(|r| {
                r["title"]
                    .as_str()?
                    .contains(TITLE)
                    .then(|| r["window_id"].as_i64())?
            })
        })
        .expect("the test window is listed");
    backend
        .act(&Action::FocusWindow { window_id })
        .await
        .unwrap();
    tokio::time::sleep(Duration::from_millis(600)).await;
    assert_eq!(
        front_title(),
        TITLE,
        "the test window is not in front: refusing to click"
    );

    let tool = ComputerUseTool::new(backend.clone(), Arc::new(DesktopEyes));
    // Shots go where a session's do: under artifacts/. The scratch root is
    // this run's REGENT_HOME, whose own files vision never reads, and every
    // look was refused there (first live run, 2026-11-03).
    let shots = scratch.path().join("artifacts").join("live-sync");
    let ctx = ToolContext::new(std::env::temp_dir(), Arc::new(AllowAll)).with_scratch_dir(shots);
    let (cx, cy) = button_centre(&eyes, bounds).await;

    // A coordinate click on the rectangle UI Automation reported must land.
    let before = words(&log).len();
    call(
        &tool,
        &ctx,
        json!({"action": "click", "x": cx, "y": cy, "look": false}),
    )
    .await;
    let uia_click_hit = next_word(&log, before).await.is_some();

    let (mut times, mut trials) = (Vec::new(), Vec::new());
    for n in 1..=TRIALS {
        assert_eq!(
            front_title(),
            TITLE,
            "trial {n}: the test window lost focus"
        );
        let before = words(&log).len();
        let started = Instant::now();
        let seen = if baseline {
            let args = json!({"action": "click", "x": cx, "y": cy, "look": false});
            call(&tool, &ctx, args).await;
            call(
                &tool,
                &ctx,
                json!({"action": "screenshot", "question": QUESTION}),
            )
            .await
        } else {
            let args =
                json!({"action": "click", "target": "Next", "name": "Next", "question": QUESTION});
            call(&tool, &ctx, args).await
        };
        let ms = started.elapsed().as_millis();
        let word = next_word(&log, before).await;
        let read = seen["vision"]["analysis"]
            .as_str()
            .unwrap_or_default()
            .to_owned();
        let pass = word
            .as_ref()
            .is_some_and(|w| read.to_uppercase().contains(w));
        times.push(ms);
        println!(
            "trial {n:>2}: {} {ms:>5} ms  word={word:?} read={read:?}",
            if pass { "PASS" } else { "FAIL" }
        );
        trials.push(json!({
            "n": n, "pass": pass, "ms": ms, "word": word, "read": read,
            "settled": seen["settled"], "waited_ms": seen["waited_ms"],
            "look_error": seen["look_error"], "error": seen["error"],
        }));
    }

    times.sort_unstable();
    let passed = trials.iter().filter(|t| t["pass"] == true).count();
    let report = json!({
        "mode": if baseline { "baseline" } else { "target" },
        "trials": TRIALS, "passed": passed, "uia_click_hit": uia_click_hit,
        "p50_ms": percentile(&times, 0.5), "p95_ms": percentile(&times, 0.95),
        "detail": trials,
    });
    let dir = std::env::var_os("CARGO_TARGET_DIR").map_or_else(
        || Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../target"),
        PathBuf::from,
    );
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        dir.join("live_sync_report.json"),
        serde_json::to_string_pretty(&report).unwrap(),
    )
    .unwrap();
    println!(
        "{passed}/{TRIALS} passed; p50 {} ms, p95 {} ms",
        report["p50_ms"], report["p95_ms"]
    );

    assert!(
        uia_click_hit,
        "a click on the UI Automation rectangle's centre did not land"
    );
    if !baseline {
        assert_eq!(
            passed, TRIALS,
            "every read must show the word its click produced"
        );
    }
}
