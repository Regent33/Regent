//! The VM tier's budgets: cold start p50 ≤ 1 s over 5 runs, a warm round
//! trip p50 ≤ 100 ms, ≤ 300 MB resident; and what granting (and revoking) a
//! real repo's worth of workspace costs.

use crate::support::*;
use regent_sandbox::VmSession;
use std::time::{Duration, Instant};

fn p50(mut v: Vec<Duration>) -> Duration {
    v.sort();
    v[v.len() / 2]
}

#[tokio::test]
#[ignore = "starts five VMs; needs REGENT_VM_TEST_IMAGE"]
async fn cold_start_warm_round_trip_and_memory_meet_their_budgets() {
    let (f, p) = (fixture(), proxy(&[]).await);
    let host = host(&f, &p);
    let (mut cold, mut warm, mut resident) = (Vec::new(), Vec::new(), 0u64);
    let mut restart = Vec::new();
    for i in 0..5 {
        let before: Vec<u32> = vm_processes().iter().map(|(_, pid, _)| *pid).collect();
        let t = Instant::now();
        let vm = host.start_vm(&f.spec()).await.unwrap();
        cold.push(t.elapsed());
        if i == 4 {
            for _ in 0..20 {
                let t = Instant::now();
                assert_eq!(run(&vm, "true").await.code, Some(0));
                warm.push(t.elapsed());
            }
            let ours: Vec<_> = vm_processes()
                .into_iter()
                .filter(|(_, pid, _)| !before.contains(pid))
                .collect();
            eprintln!("this VM's processes: {ours:?}");
            resident = ours.iter().map(|(_, _, ws)| ws).sum();
            // After an idle stop, the next command starts the VM again.
            for _ in 0..5 {
                vm.stop().await;
                let t = Instant::now();
                assert_eq!(run(&vm, "true").await.code, Some(0));
                restart.push(t.elapsed());
            }
        }
        vm.release().await;
    }
    eprintln!(
        "idle restart + one command {restart:?}, p50 {:?}",
        p50(restart.clone())
    );
    let (cold50, warm50) = (p50(cold.clone()), p50(warm.clone()));
    eprintln!("cold starts {cold:?}, p50 {cold50:?}");
    eprintln!(
        "warm round trips p50 {warm50:?}, max {:?}",
        warm.iter().max()
    );
    eprintln!("resident {} MB", resident >> 20);
    assert!(
        cold50 <= Duration::from_secs(1),
        "cold start p50 {cold50:?}"
    );
    assert!(warm50 <= Duration::from_millis(100), "warm p50 {warm50:?}");
    assert!(resident > 0 && resident <= 300 << 20, "resident {resident}");
}

#[tokio::test]
#[ignore = "copies this repo's tracked files and starts a VM on them"]
async fn a_real_repo_workspace_is_granted_and_fully_revoked() {
    let (f, p) = (fixture(), proxy(&[]).await);
    // This repo's tracked files at HEAD, as the workspace.
    let repo = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..");
    let archive = f.dir.path().join("repo.tar");
    let ok = std::process::Command::new("git")
        .arg("-C")
        .arg(&repo)
        .args(["archive", "--format=tar", "-o"])
        .arg(&archive)
        .arg("HEAD")
        .status()
        .unwrap()
        .success()
        && std::process::Command::new("tar")
            .arg("-xf")
            .arg(&archive)
            .arg("-C")
            .arg(&f.ws)
            .status()
            .unwrap()
            .success();
    assert!(ok);
    let files = tree(&f.ws).len();
    let t = Instant::now();
    let vm = host(&f, &p).start_vm(&f.spec()).await.unwrap();
    let start = t.elapsed();
    let out = run(&vm, "find . -type f | wc -l").await;
    let seen: usize = text(&out.stdout).trim().parse().unwrap();
    let t = Instant::now();
    vm.release().await;
    let stop = t.elapsed();
    eprintln!(
        "{files} paths in the workspace ({seen} files seen by the guest): start {start:?}, release {stop:?}"
    );
    assert_eq!(leftover_aces(&f.watched()), vec![]);
}

#[tokio::test]
#[ignore = "writes 20,000 files and starts a VM on them"]
async fn on_a_large_workspace_only_the_first_start_and_the_release_walk() {
    let (f, p) = (fixture(), proxy(&[]).await);
    for d in 0..200 {
        let dir = f.ws.join(format!("d{d}"));
        std::fs::create_dir(&dir).unwrap();
        for i in 0..100 {
            std::fs::write(dir.join(format!("f{i}.txt")), b"x").unwrap();
        }
    }
    let timed = Instant::now();
    let vm = host(&f, &p).start_vm(&f.spec()).await.unwrap();
    let start = timed.elapsed();
    let timed = Instant::now();
    vm.stop().await;
    let stop = timed.elapsed();
    let timed = Instant::now();
    assert_eq!(run(&vm, "cat d199/f99.txt").await.stdout, b"x");
    let restart = timed.elapsed();
    let timed = Instant::now();
    vm.release().await;
    let release = timed.elapsed();
    let paths = tree(&f.ws).len();
    eprintln!(
        "{paths} paths: first start {start:?}, idle stop {stop:?}, \
         restart + command {restart:?}, release {release:?}"
    );
    // No second walk: the restart costs a cold boot, not the grant.
    assert!(restart < Duration::from_millis(1500), "restart {restart:?}");
    assert!(
        restart * 2 < start,
        "start {start:?} vs restart {restart:?}"
    );
    assert_eq!(leftover_aces(&f.watched()), vec![]);
}

/// Compare executor latency separately from model, UI, tool dispatch and image installation.
/// Use the same commands in any other backend, counting every incorrect result as a failure.
#[tokio::test]
#[ignore = "starts five private sessions; needs REGENT_VM_TEST_IMAGE"]
async fn executor_latency_and_recovery() {
    let (f, p) = (fixture(), proxy(&[]).await);
    let host = host(&f, &p);
    let mut spec = f.spec();
    spec.workspace = f.dir.path().join("empty");
    spec.workspace_read_only = true;
    std::fs::create_dir(&spec.workspace).unwrap();
    let mut first = Vec::new();
    let mut warm = Vec::new();

    for _ in 0..5 {
        let t = Instant::now();
        let vm = host.start_vm(&spec).await.unwrap();
        let out = run(&vm, "true").await;
        assert_eq!(
            (out.code, out.stdout.len(), out.stderr.len()),
            (Some(0), 0, 0)
        );
        first.push(t.elapsed());
        for _ in 0..10 {
            let t = Instant::now();
            let out = run(&vm, "true").await;
            assert_eq!(
                (out.code, out.stdout.len(), out.stderr.len()),
                (Some(0), 0, 0)
            );
            warm.push(t.elapsed());
        }
        for (command, code, expected) in [
            ("printf ok", 0, "ok"),
            ("false", 1, ""),
            ("printf recovered", 0, "recovered"),
        ] {
            let out = run(&vm, command).await;
            assert_eq!(out.code, Some(code));
            assert_eq!(out.stdout, expected.as_bytes());
            assert!(out.stderr.is_empty());
        }
        vm.release().await;
    }
    for (label, mut samples) in [("first", first), ("warm", warm)] {
        samples.sort_unstable();
        let n = samples.len();
        eprintln!(
            "{label} n={n} p50={:?} p95={:?} max={:?}",
            samples[(n - 1) / 2],
            samples[(n * 95).div_ceil(100) - 1],
            samples[n - 1]
        );
    }
}
