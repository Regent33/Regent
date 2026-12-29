//! A command's whole process tree in the guest dies with it: on a timeout,
//! when it ends, and when its future is dropped (the turn ended).

use crate::support::*;
use regent_sandbox::VmSession;
use std::time::{Duration, Instant};

#[tokio::test]
#[ignore = "starts a VM; needs REGENT_VM_TEST_IMAGE"]
async fn kill_ends_the_guest_process_tree() {
    let (f, p) = (fixture(), proxy(&[]).await);
    let vm = host(&f, &p).start_vm(&f.spec()).await.unwrap();
    // A timeout, with a child that left the process group and session.
    let started = Instant::now();
    let out = vm
        .run(
            "setsid sleep 1001 & sleep 1002",
            "/work",
            Duration::from_secs(2),
        )
        .await
        .unwrap();
    assert!(out.timed_out && out.code.is_none(), "{out:?}");
    assert!(
        started.elapsed() < Duration::from_secs(8),
        "{:?}",
        started.elapsed()
    );
    // A command that ends takes its background children with it.
    let out = run(&vm, "setsid sleep 1003 >/dev/null 2>&1 & echo started").await;
    assert_eq!(
        (out.code, text(&out.stdout)),
        (Some(0), "started\n".to_string())
    );
    // A dropped command is killed.
    let dropped = vm.run("sleep 1004", "/work", Duration::from_secs(60));
    assert!(
        tokio::time::timeout(Duration::from_secs(1), dropped)
            .await
            .is_err()
    );
    tokio::time::sleep(Duration::from_millis(500)).await;
    let ps = text(&run(&vm, "ps").await.stdout);
    assert!(!ps.contains("sleep 100"), "{ps}");
    // The VM is still fine after all that.
    assert_eq!(run(&vm, "echo ok").await.stdout, b"ok\n");
    vm.release().await;
}
