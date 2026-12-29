//! Review Focus probe 3 (a child that forks a grandchild), the ceiling (a
//! daemon in a session of its own), and the overhead budget.

use super::support::*;
use regent_sandbox::Wrap;
use std::time::{Duration, Instant};

#[tokio::test]
async fn a_grandchild_dies_with_the_timeout() {
    let (f, proxy) = (fixture(), proxy().await);
    let sb = sandbox(&f, &proxy);
    let mark = mark("timeout");
    let cmd = format!("{} & sleep 300", looping(&mark));
    let running = sb.run(&cmd, &f.roots.workspace, Duration::from_secs(3));
    let seen = until(Duration::from_secs(3), || alive(&mark) > 0);
    let (out, seen) = tokio::join!(running, seen);
    let out = out.unwrap();
    assert!(seen, "the grandchild never started: {out:?}");
    assert!(out.timed_out && out.code.is_none(), "{out:?}");
    assert!(
        until(Duration::from_secs(1), || alive(&mark) == 0).await,
        "it survived"
    );
}

#[tokio::test]
async fn dropping_a_running_command_kills_its_tree() {
    let (f, proxy) = (fixture(), proxy().await);
    let sb = sandbox(&f, &proxy);
    let mark = mark("drop");
    let cmd = format!("{} & sleep 300", looping(&mark));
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

/// The documented ceiling (`MACOS_LIMITS`): a program that starts a
/// session of its own leaves the process group, so it outlives the
/// command. If this starts failing, the ceiling moved: update the limits.
#[tokio::test]
async fn the_ceiling_a_daemon_in_its_own_session_outlives_the_command() {
    let (f, proxy) = (fixture(), proxy().await);
    let sb = sandbox(&f, &proxy);
    let mark = mark("daemon");
    let daemon = format!(
        "perl -MPOSIX -e 'POSIX::setsid(); exec @ARGV' {}",
        looping(&mark)
    );
    let out = run(&sb, &f, &format!("{daemon} & sleep 1; echo started")).await;
    assert_eq!(text(&out.stdout).trim(), "started", "{out:?}");
    let survived = until(Duration::from_secs(1), || alive(&mark) > 0).await;
    let _ = std::process::Command::new("pkill")
        .args(["-f", &mark])
        .status();
    assert!(
        survived,
        "the ceiling moved: update MACOS_LIMITS and this test"
    );
}

/// At most 100 ms a command over a plain spawn (p50 of 20). The H plan said
/// 50, with 40 closed places; there are over a hundred since 2026-12-28, and
/// macOS reads them all for each command. Ignored by default; run alone:
/// `cargo test -p regent-sandbox --test macos_seatbelt --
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
    assert!(over <= Duration::from_millis(100), "over budget: {over:?}");
}
