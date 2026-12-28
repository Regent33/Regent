//! The plan's speed budgets for this tier ("Superior: secure and fast"),
//! p50 over 20 runs. Ignored by default (timing under a parallel test run is
//! noise); run them alone:
//!
//! ```text
//! cargo test -p regent-sandbox --test windows_restricted --test proxy_budget -- --ignored --test-threads=1 --nocapture
//! ```

use crate::support::*;
use regent_sandbox::{Restricted, Wrap};
use std::fs;
use std::time::{Duration, Instant};

const RUNS: usize = 20;
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

fn p50(mut samples: Vec<Duration>) -> Duration {
    samples.sort();
    samples[samples.len() / 2]
}

/// p50 of `line` run plainly and in `sb`, both in the workspace, after two
/// warm-up rounds; prints them and returns the difference.
pub(crate) async fn overhead(f: &Fixture, sb: &Restricted, what: &str, line: &str) -> Duration {
    let (mut host, mut boxed) = (Vec::new(), Vec::new());
    for i in 0..RUNS + 2 {
        let mut cmd = tokio::process::Command::new("cmd");
        cmd.raw_arg(format!("/C {line}"))
            .creation_flags(CREATE_NO_WINDOW);
        let t = Instant::now();
        let plain = cmd.current_dir(&f.roots.workspace).output().await.unwrap();
        let h = t.elapsed();
        let t = Instant::now();
        let got = run(sb, f, line).await;
        assert_eq!(
            got.code,
            plain.status.code(),
            "{what}: {}",
            text(&got.stderr)
        );
        if i >= 2 {
            host.push(h);
            boxed.push(t.elapsed());
        }
    }
    let (host, boxed) = (p50(host), p50(boxed));
    let over = boxed.saturating_sub(host);
    println!("{what}: plain {host:?}, sandboxed {boxed:?}, overhead {over:?}");
    over
}

/// Budget: at most 50 ms per command over a plain spawn, the token and the
/// grants made once per turn.
#[tokio::test]
#[ignore = "bench: run alone with --ignored"]
async fn budget_native_overhead_per_command_is_at_most_50ms() {
    let f = fixture();
    let started = Instant::now();
    let sb = sandbox(&f, host_env());
    println!("native: setup per turn {:?}", started.elapsed());
    let over = overhead(&f, &sb, "native, empty workspace", "exit 0").await;
    assert!(over <= Duration::from_millis(50), "overhead {over:?}");
}

/// The same budget on a real repo (sandbox critic r2 I3): `.git`, `.vscode`,
/// `AGENTS.md`, `.cargo`, an `.idea` of 200 x 2 KB plus a 400 KB
/// `workspace.xml`, and a `.regent` of 2,000 x 2 KB, all protected.
#[tokio::test]
#[ignore = "bench: run alone with --ignored"]
async fn budget_native_overhead_on_a_real_repo_is_at_most_50ms() {
    let f = fixture();
    let ws = &f.roots.workspace;
    crate::persistence::project(&f);
    let kb2 = "x".repeat(2048);
    for (dir, n) in [(".idea", 200), (".regent", 2000)] {
        for i in 0..n {
            let sub = ws.join(dir).join(format!("d{}", i / 100));
            fs::create_dir_all(&sub).unwrap();
            fs::write(sub.join(format!("f{i}.xml")), &kb2).unwrap();
        }
    }
    fs::write(
        ws.join(".idea").join("workspace.xml"),
        "x".repeat(400 << 10),
    )
    .unwrap();
    let started = Instant::now();
    let sb = sandbox(&f, host_env());
    let first = run(&sb, &f, "exit 0").await;
    println!("real repo: setup + first command {:?}", started.elapsed());
    assert!(
        !text(&first.stderr).contains("put back"),
        "{}",
        text(&first.stderr)
    );
    let over = overhead(&f, &sb, "native, real repo", "exit 0").await;
    assert!(over <= Duration::from_millis(50), "overhead {over:?}");
}

/// Budget: the whole tree gone within 1 s of the turn ending (the `run`
/// future dropped while a grandchild runs).
#[tokio::test]
#[ignore = "bench: run alone with --ignored"]
async fn budget_turn_end_to_tree_gone_is_at_most_1s() {
    let mut samples = Vec::new();
    for _ in 0..RUNS {
        let f = fixture();
        let sb = sandbox(&f, host_env());
        let cmd = format!("{GRANDCHILD} & ping -n 120 127.0.0.1 >nul");
        let pid = tokio::select! {
            _ = sb.run(&cmd, &f.roots.workspace, Duration::from_secs(120)) => panic!("ran to the end"),
            pid = grandchild_started(&f) => pid,
        };
        let ended = Instant::now(); // the run future was dropped as select! returned
        while !gone(pid, Duration::ZERO) {
            assert!(ended.elapsed() < Duration::from_secs(5), "tree survived");
            tokio::time::sleep(Duration::from_millis(1)).await;
        }
        samples.push(ended.elapsed());
    }
    let max = *samples.iter().max().unwrap();
    let p = p50(samples);
    println!("turn end to tree gone: p50 {p:?}, max {max:?}");
    assert!(p <= Duration::from_secs(1), "p50 {p:?}");
}

/// Budget (sandbox rulings r1, perf): while one sandbox holds a 50,000-file
/// workspace, another sandbox on it builds in at most 50 ms, and the denied
/// paths, labelled once, cost nothing more. Prints the first grant and the
/// last holder's undo too.
#[tokio::test]
#[ignore = "bench: run alone with --ignored"]
async fn budget_second_build_on_a_50k_file_workspace_is_at_most_50ms() {
    let f = fixture();
    let ssh = f.roots.home.join(".ssh");
    for (root, dirs) in [(&f.roots.workspace, 500), (&ssh, 50)] {
        for d in 0..dirs {
            let dir = root.join(format!("d{d}"));
            fs::create_dir_all(&dir).unwrap();
            for i in 0..100 {
                fs::write(dir.join(format!("f{i}.txt")), "x").unwrap();
            }
        }
    }
    let t = Instant::now();
    let first = sandbox(&f, host_env());
    let cold = t.elapsed();
    let mut samples = Vec::new();
    for _ in 0..RUNS {
        let t = Instant::now();
        let second = sandbox(&f, host_env());
        samples.push(t.elapsed());
        drop(second);
    }
    let t = Instant::now();
    drop(first);
    let undo = t.elapsed();
    let p = p50(samples);
    println!(
        "50k files + 5k denied: first build {cold:?}; second build p50 {p:?}; last undo {undo:?}"
    );
    assert!(p <= Duration::from_millis(50), "second build p50 {p:?}");
}

/// No budget in the plan: what the per-turn grant costs as the workspace
/// grows (the grant and its undo walk the whole tree). Printed for Task 6.
#[tokio::test]
#[ignore = "bench: run alone with --ignored"]
async fn measure_grant_cost_on_a_large_workspace() {
    let f = fixture();
    let files = 5_000;
    for d in 0..50 {
        let dir = f.roots.workspace.join(format!("d{d}"));
        fs::create_dir_all(&dir).unwrap();
        for i in 0..files / 50 {
            fs::write(dir.join(format!("f{i}.txt")), "x").unwrap();
        }
    }
    let t = Instant::now();
    let sb = sandbox(&f, host_env());
    let grant = t.elapsed();
    let t = Instant::now();
    drop(sb);
    println!("grant on {files} files: {grant:?}; undo: {:?}", t.elapsed());
}
