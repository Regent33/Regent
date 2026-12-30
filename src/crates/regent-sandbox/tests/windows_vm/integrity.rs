//! Corrupt only private fixture copies. A bad image must fail before grants
//! and again when a stopped session tries to reuse its original grants.
use super::support::*;
use regent_sandbox::{VmHost, VmSession, VmStatus};
use std::fs::OpenOptions;
use std::io::{Read, Seek, Write};
use std::time::Duration;

fn corrupt(f: &Fixture, name: &str) {
    let path = f.home.join("sandbox/vm/image").join(name);
    let mut file = OpenOptions::new()
        .read(true)
        .write(true)
        .open(path)
        .unwrap();
    let mut byte = [0];
    file.read_exact(&mut byte).unwrap();
    file.rewind().unwrap();
    file.write_all(&[!byte[0]]).unwrap();
}

#[tokio::test]
#[ignore = "needs REGENT_VM_TEST_IMAGE"]
async fn changed_boot_bytes_are_refused_before_grants() {
    let p = proxy(&[]).await;
    for name in ["kernel", "initrd.img"] {
        let f = fixture();
        let host = host(&f, &p);
        corrupt(&f, name);
        let status = host.status();
        assert!(
            matches!(&status, VmStatus::Unavailable(s) if s.contains(name)),
            "{status:?}"
        );
        assert!(host.start_vm(&f.spec()).await.is_err());
        assert!(!f.home.join("sandbox/vm/grants.json").exists());
        assert_eq!(leftover_aces(&f.watched()), vec![]);
    }
}

#[tokio::test]
#[ignore = "starts a VM; needs REGENT_VM_TEST_IMAGE"]
async fn restart_rechecks_the_image_before_booting() {
    let (f, p) = (fixture(), proxy(&[]).await);
    let vm = host(&f, &p).start_vm(&f.spec()).await.unwrap();
    vm.stop().await;
    corrupt(&f, "initrd.img");
    let error = vm
        .run("true", "/work", Duration::from_secs(5))
        .await
        .err()
        .unwrap();
    assert!(error.to_string().contains("initrd.img"), "{error}");
    vm.release().await;
    assert_eq!(leftover_aces(&f.watched()), vec![]);
}

#[tokio::test]
#[ignore = "needs REGENT_VM_TEST_IMAGE"]
async fn setup_verifies_both_files_and_never_replaces_an_install() {
    let f = fixture();
    let home = f.dir.path().join("new");
    std::fs::create_dir(&home).unwrap();
    let src = f.home.join("sandbox/vm/image");
    let bad = src.join("initrd.img");
    corrupt(&f, "initrd.img");
    assert!(regent_sandbox::HcsHost::setup(&home, &src).is_err());
    assert!(!home.join("sandbox/vm/image").exists());
    assert!(bad.exists());
    regent_sandbox::HcsHost::setup(&home, &image_dir()).unwrap();
    assert_eq!(regent_sandbox::HcsHost::inspect(&home), VmStatus::Ready);
    assert!(regent_sandbox::HcsHost::setup(&home, &image_dir()).is_err());
    let dir = home.join("sandbox/vm/image");
    assert!(dir.join("kernel").exists());
    std::fs::remove_file(dir.join("installed-x64")).unwrap();
    assert_eq!(regent_sandbox::HcsHost::inspect(&home), VmStatus::NotSetUp);
}

#[tokio::test]
#[ignore = "needs REGENT_VM_TEST_IMAGE"]
async fn setup_preserves_unmanaged_files_and_refuses_linked_inputs() {
    let f = fixture();
    let home = f.dir.path().join("empty");
    let target = home.join("sandbox/vm/image");
    std::fs::create_dir_all(&target).unwrap();
    std::fs::write(target.join("kernel"), b"keep").unwrap();
    assert!(regent_sandbox::HcsHost::setup(&home, &image_dir()).is_err());
    assert_eq!(std::fs::read(target.join("kernel")).unwrap(), b"keep");
    let src = f.home.join("sandbox/vm/image");
    std::fs::hard_link(src.join("kernel"), f.dir.path().join("linked")).unwrap();
    assert!(regent_sandbox::HcsHost::setup(&f.ws, &src).is_err());
    assert!(!f.ws.join("sandbox").exists());
}

#[tokio::test]
#[ignore = "starts a VM; needs REGENT_VM_TEST_IMAGE"]
async fn a_replaced_disk_is_neither_booted_nor_deleted() {
    let (f, p) = (fixture(), proxy(&[]).await);
    let host = host(&f, &p);
    let vm = host.start_vm(&f.spec()).await.unwrap();
    let file = f
        .home
        .join("sandbox/vm")
        .join(format!("scratch-{}.vhdx", vm.id()));
    let original = file.with_extension("saved");
    vm.stop().await;
    std::fs::rename(&file, &original).unwrap();
    std::fs::write(&file, b"keep").unwrap();
    let err = vm
        .run("true", "/work", Duration::from_secs(5))
        .await
        .err()
        .unwrap();
    assert!(err.to_string().contains("replaced"), "{err}");
    assert!(!compute_systems().contains(vm.id()));
    vm.release().await;
    assert!(host.remove().await.is_err());
    assert_eq!(std::fs::read(&file).unwrap(), b"keep");
    assert!(original.exists());
    // Restoring the original file lets a retry finish the pending cleanup.
    std::fs::remove_file(&file).unwrap();
    std::fs::rename(&original, &file).unwrap();
    host.remove().await.unwrap();
    assert!(!file.exists());
}
