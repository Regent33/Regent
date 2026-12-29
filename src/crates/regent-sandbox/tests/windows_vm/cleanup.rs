//! Session end stops the VM and removes every ACE `HcsGrantVmAccess`
//! added (`NT VIRTUAL MACHINE\<id>`, `S-1-15-3-1024-...`) on the kernel, the
//! initrd, the scratch disk or any workspace file, on every way out.

use crate::support::*;
use regent_sandbox::{HcsHost, VmHost, VmSession, VmSpec};
use std::path::Path;
use std::time::Duration;

fn assert_clean(f: &Fixture, id: &str) {
    assert!(!compute_systems().contains(id), "VM {id} still listed");
    assert!(
        !f.home
            .join("sandbox/vm")
            .join(format!("scratch-{id}.vhdx"))
            .exists()
    );
    assert_eq!(leftover_aces(&f.watched()), vec![], "VM ACEs left behind");
}

#[tokio::test]
#[ignore = "starts a VM; needs REGENT_VM_TEST_IMAGE"]
async fn stop_keeps_the_grant_and_release_and_drop_give_it_back() {
    let (f, p) = (fixture(), proxy(&[]).await);
    let host = host(&f, &p);
    let vm = host.start_vm(&f.spec()).await.unwrap();
    let id = vm.id().to_string();
    // Files the guest creates inherit the grant: the revoke must reach them.
    let out = run(&vm, "mkdir -p deep/er && echo x > deep/er/new.txt").await;
    assert_eq!(out.code, Some(0));
    assert!(compute_systems().contains(&id));
    let sid = vm_sid(&id);
    assert!(
        vm_aces(&f.ws).iter().any(|a| a.contains(&sid)),
        "{sid} not granted"
    );
    // An idle stop ends the VM and keeps the grant; the next command starts
    // the same VM id again.
    vm.stop().await;
    assert!(!compute_systems().contains(&id));
    assert!(
        vm_aces(&f.ws).iter().any(|a| a.contains(&sid)),
        "grant dropped at stop"
    );
    assert_eq!(run(&vm, "cat deep/er/new.txt").await.stdout, b"x\n");
    assert!(compute_systems().contains(&id));
    // Release (session end) gives everything back.
    vm.release().await;
    assert_clean(&f, &id);
    assert!(
        vm.run("true", "/work", Duration::from_secs(5))
            .await
            .is_err()
    );
    // A stopped session can also be dropped without explicit release.
    let vm = host.start_vm(&f.spec()).await.unwrap();
    let id = vm.id().to_string();
    vm.stop().await;
    drop(vm);
    assert_clean(&f, &id);
}

#[tokio::test]
#[ignore = "starts two VMs; needs REGENT_VM_TEST_IMAGE"]
async fn an_idle_sessions_grant_survives_another_sessions_start() {
    let (f, p) = (fixture(), proxy(&[]).await);
    let host = host(&f, &p);
    let a = host.start_vm(&f.spec()).await.unwrap();
    assert_eq!(run(&a, "echo private > /tmp/marker").await.code, Some(0));
    a.stop().await;
    // B's start sweeps grants whose holder is gone; A's holder is alive.
    let b = host.start_vm(&f.spec()).await.unwrap();
    assert_eq!(
        run(&b, "test ! -e /tmp/marker && echo other > /tmp/marker")
            .await
            .code,
        Some(0)
    );
    assert_eq!(run(&a, "cat /tmp/marker").await.stdout, b"private\n");
    let sid = vm_sid(a.id());
    assert!(
        vm_aces(&f.ws).iter().any(|x| x.contains(&sid)),
        "A's grant was swept"
    );
    assert_eq!(run(&a, "cat src/main.rs").await.code, Some(0));
    let ids = [a.id().to_string(), b.id().to_string()];
    a.release().await;
    b.release().await;
    for id in &ids {
        assert_clean(&f, id);
    }
}

#[tokio::test]
#[ignore = "starts a VM; needs REGENT_VM_TEST_IMAGE"]
async fn a_crashed_regents_grants_are_swept_at_the_next_start() {
    let (f, p) = (fixture(), proxy(&[]).await);
    let child = std::process::Command::new(std::env::current_exe().unwrap())
        .args([
            "--ignored",
            "--exact",
            "cleanup::crash_child",
            "--nocapture",
        ])
        .env("REGENT_VM_CRASH_DIR", f.dir.path())
        .output()
        .unwrap();
    let said = text(&child.stdout);
    let dead = said
        .split("VMID ")
        .nth(1)
        .and_then(|s| s.lines().next())
        .expect(&said)
        .trim()
        .to_string();
    // The VM died with its process; its ACEs did not (the case this guards).
    tokio::time::sleep(Duration::from_secs(1)).await;
    assert!(
        !compute_systems().contains(&dead),
        "{dead} outlived its process"
    );
    let disk = f
        .home
        .join("sandbox/vm")
        .join(format!("scratch-{dead}.vhdx"));
    assert!(disk.is_file());
    let left = leftover_aces(&f.watched());
    assert!(
        left.iter()
            .any(|(_, a)| a.iter().any(|a| a.contains("S-1-5-83-"))),
        "{left:?}"
    );
    let vm = host(&f, &p).start_vm(&f.spec()).await.unwrap();
    let id = vm.id().to_string();
    assert!(!disk.exists(), "the crashed session left a disk behind");
    vm.release().await;
    assert_clean(&f, &id);
}

/// Run only as the child of the test above: starts a VM and exits the way
/// a crash does, with no stop and no drop.
#[tokio::test]
#[ignore = "the crash test's child"]
async fn crash_child() {
    let Ok(dir) = std::env::var("REGENT_VM_CRASH_DIR") else {
        return;
    };
    let dir = Path::new(&dir);
    let p = proxy(&[]).await;
    let host = HcsHost::new(&dir.join("home"), p.addr());
    let spec = VmSpec {
        workspace: dir.join("ws"),
        memory_mb: 512,
        cpus: 2,
        workspace_read_only: false,
    };
    let vm = host.start_vm(&spec).await.unwrap();
    assert_eq!(run(&vm, "echo up").await.stdout, b"up\n");
    println!("VMID {}", vm.id());
    std::process::exit(0);
}

#[tokio::test]
#[ignore = "starts a VM; needs REGENT_VM_TEST_IMAGE"]
async fn remove_stops_the_vm_and_takes_everything_away() {
    let (f, p) = (fixture(), proxy(&[]).await);
    let host = host(&f, &p);
    let vm = host.start_vm(&f.spec()).await.unwrap();
    let id = vm.id().to_string();
    let watched = f.watched();
    let report = host.remove().await.unwrap();
    let vm_dir = f.home.join("sandbox").join("vm");
    for want in [
        format!("VM {id}"),
        vm_dir.join("image").join("kernel").display().to_string(),
    ] {
        assert!(
            report.removed.contains(&want),
            "{want} not in {:#?}",
            report.removed
        );
    }
    assert!(
        report
            .removed
            .iter()
            .any(|r| r.starts_with(&format!("VM {id} access to")))
    );
    assert!(!vm_dir.exists());
    assert!(!compute_systems().contains(&id));
    assert_eq!(leftover_aces(&watched), vec![]);
    // The session finds its VM gone, and dropping it makes nothing again.
    assert!(
        vm.run("true", "/work", Duration::from_secs(5))
            .await
            .is_err()
    );
    drop(vm);
    assert!(!vm_dir.exists(), "a late stop re-created the tier's folder");
}

#[tokio::test]
#[ignore = "starts two VMs; needs REGENT_VM_TEST_IMAGE"]
async fn a_second_vm_on_the_same_workspace_keeps_working_when_the_first_stops() {
    let (f, p) = (fixture(), proxy(&[]).await);
    let host = host(&f, &p);
    let a = host.start_vm(&f.spec()).await.unwrap();
    let b = host.start_vm(&f.spec()).await.unwrap();
    a.release().await;
    std::fs::write(f.ws.join("late.txt"), "late").unwrap();
    let out = run(&b, "cat late.txt src/main.rs && echo b > b.txt").await;
    assert_eq!(out.code, Some(0), "{}", text(&out.stderr));
    assert_eq!(std::fs::read_to_string(f.ws.join("b.txt")).unwrap(), "b\n");
    let id = b.id().to_string();
    b.release().await;
    assert_clean(&f, &id);
}
