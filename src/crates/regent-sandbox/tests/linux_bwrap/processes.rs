//! Review Focus probe 3 (a child that daemonizes or forks a grandchild),
//! and the per-command overhead budget.

use super::support::*;
use regent_sandbox::Wrap;
use std::time::{Duration, Instant};

#[tokio::test]
#[ignore = "live: needs bubblewrap, curl and git (CI: sandbox-linux)"]
async fn a_daemonized_grandchild_dies_with_the_timeout() {
    let (f, proxy) = (fixture(), proxy().await);
    let sb = sandbox(&f, &proxy);
    let mark = mark("timeout");
    // `setsid` leaves the process group and the session: only the PID
    // namespace still holds it.
    let cmd = format!("setsid {} & sleep 300", looping(&mark));
    let running = sb.run(&cmd, &f.roots.workspace, Duration::from_secs(3));
    let seen = until(Duration::from_secs(3), || alive(&mark) > 0);
    let (out, seen) = tokio::join!(running, seen);
    let out = out.unwrap();
    assert!(seen, "the grandchild never started: {out:?}");
    assert!(out.timed_out && out.code.is_none(), "{out:?}");
    let ended = Instant::now();
    assert!(
        until(Duration::from_secs(1), || alive(&mark) == 0).await,
        "it survived"
    );
    eprintln!("timeout to tree gone: {:?}", ended.elapsed());
}

#[tokio::test]
#[ignore = "live: needs bubblewrap, curl and git (CI: sandbox-linux)"]
async fn dropping_a_running_command_kills_its_tree() {
    let (f, proxy) = (fixture(), proxy().await);
    let sb = sandbox(&f, &proxy);
    let mark = mark("drop");
    let cmd = format!("setsid {} & sleep 300", looping(&mark));
    tokio::select! {
        out = sb.run(&cmd, &f.roots.workspace, Duration::from_secs(120)) => {
            panic!("ran to the end: {out:?}")
        }
        true = until(Duration::from_secs(10), || alive(&mark) > 0) => {}
    }
    assert!(
        until(Duration::from_secs(1), || alive(&mark) == 0).await,
        "tree survived the drop"
    );
}

#[tokio::test]
#[ignore = "live: needs bubblewrap, curl and git (CI: sandbox-linux)"]
async fn what_a_command_leaves_running_ends_with_it() {
    let (f, proxy) = (fixture(), proxy().await);
    let sb = sandbox(&f, &proxy);
    let mark = mark("background");
    let cmd = format!("{} & sleep 0.3; echo started", looping(&mark));
    let out = run(&sb, &f, &cmd).await;
    assert_eq!(text(&out.stdout).trim(), "started", "{out:?}");
    assert!(
        until(Duration::from_secs(1), || alive(&mark) == 0).await,
        "it survived"
    );
}

/// The H plan's budget: at most 50 ms a command over a plain spawn (p50 of
/// 20). Ignored by default; run alone:
/// `cargo test -p regent-sandbox --test linux_bwrap --
/// --ignored --test-threads=1 --nocapture overhead`.
#[tokio::test]
#[ignore = "a benchmark: run alone"]
async fn overhead_per_command_is_within_budget() {
    let (f, proxy) = (fixture(), proxy().await);
    let sb = sandbox(&f, &proxy);
    let p50 = |mut v: Vec<Duration>| {
        v.sort();
        v[v.len() / 2]
    };
    let (mut plain, mut boxed) = (Vec::new(), Vec::new());
    for _ in 0..20 {
        let t = Instant::now();
        let status = tokio::process::Command::new("/bin/sh")
            .args(["-c", "true"])
            .status()
            .await
            .unwrap();
        assert!(status.success());
        plain.push(t.elapsed());
        let t = Instant::now();
        assert_eq!(run(&sb, &f, "true").await.code, Some(0));
        boxed.push(t.elapsed());
    }
    let (plain, boxed) = (p50(plain), p50(boxed));
    let over = boxed.saturating_sub(plain);
    eprintln!("plain p50 {plain:?}, sandboxed p50 {boxed:?}, overhead {over:?}");
    assert!(over <= Duration::from_millis(50), "over budget: {over:?}");
}
