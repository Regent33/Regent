use super::*;
use std::time::{Duration, Instant};

fn alive(pid: u32) -> bool {
    let out = if cfg!(windows) {
        std::process::Command::new("tasklist")
            .args(["/FI", &format!("PID eq {pid}"), "/NH"])
            .output()
    } else {
        std::process::Command::new("ps")
            .args(["-p", &pid.to_string()])
            .output()
    }
    .unwrap();
    String::from_utf8_lossy(&out.stdout).contains(&pid.to_string())
}

/// The lines the system has about `pid` and TCP; `None` when it can't be asked.
fn on_tcp(pid: u32) -> Option<String> {
    let (tool, args) = match cfg!(windows) {
        true => ("netstat", vec!["-ano", "-p", "TCP"]),
        false => ("lsof", vec!["-nP", "-iTCP", "-sTCP:LISTEN"]),
    };
    let out = std::process::Command::new(tool).args(args).output().ok()?;
    let pid = pid.to_string();
    let text = String::from_utf8_lossy(&out.stdout).into_owned();
    let theirs = |line: &&str| line.split_whitespace().any(|word| word == pid);
    Some(text.lines().filter(theirs).collect())
}

#[tokio::test]
async fn the_browser_dies_with_its_owner() {
    let _env = crate::infra::test_support::env_read().await;
    let Ok(_) = discover_browser() else {
        eprintln!("skipped: no Chrome/Edge/Chromium found");
        return;
    };
    let browser = Browser::launch(640, 360).await.expect("launch");
    let pid = browser.pid().expect("pid");
    let profile = browser.profile.clone();
    assert!(alive(pid));
    assert!(profile.is_dir(), "{profile:?}");
    // No port: any program on this computer, sandboxed or not, could use it.
    assert!(!profile.join("DevToolsActivePort").exists());
    let _ours = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    if let (Some(ours), Some(its)) = (on_tcp(std::process::id()), on_tcp(pid)) {
        assert!(!ours.is_empty(), "a port of our own is seen");
        assert!(its.is_empty(), "the browser listens: {its}");
    }
    let dropped = Instant::now();
    drop(browser);
    // Lead review m1: the wait for the exit runs on a thread of its own, so
    // dropping a browser never blocks the async worker.
    let took = dropped.elapsed();
    assert!(
        took < Duration::from_millis(100),
        "drop blocked for {took:?}"
    );
    let start = Instant::now();
    while alive(pid) {
        assert!(
            start.elapsed() < Duration::from_secs(20),
            "browser {pid} outlived its owner"
        );
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    // Its throwaway profile goes with it (about 10 MB each, one per render).
    let start = Instant::now();
    while profile.exists() {
        assert!(
            start.elapsed() < Duration::from_secs(10),
            "profile {profile:?} outlived its browser"
        );
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
}

#[test]
fn an_override_that_does_not_exist_is_a_clear_error() {
    // No browser test may launch while the override points nowhere.
    let _env = crate::infra::test_support::ENV.blocking_write();
    let before = std::env::var_os("REGENT_CHROMIUM_PATH");
    unsafe { std::env::set_var("REGENT_CHROMIUM_PATH", "Z:\\no\\such\\browser.exe") };
    let err = discover_browser().unwrap_err().to_string();
    crate::infra::test_support::restore_env("REGENT_CHROMIUM_PATH", before);
    assert!(err.contains("REGENT_CHROMIUM_PATH"), "{err}");
}
