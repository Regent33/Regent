use super::*;
use crate::infra::windows::vm_doc::{created_paths, vm_dir};

#[tokio::test]
async fn remove_report_lists_every_created_path() {
    let dir = tempfile::tempdir().unwrap();
    let home = dir.path();
    // What the tier makes: the image (V5's) and the grant record with its
    // lock.
    let (kernel, initrd) = image(home);
    std::fs::create_dir_all(kernel.parent().unwrap()).unwrap();
    for f in [&kernel, &initrd] {
        std::fs::write(f, b"boot").unwrap();
    }
    let vm = vm_dir(home);
    std::fs::write(
        vm.join("image")
            .join(crate::infra::windows::vm_doc::INSTALLED),
        b"",
    )
    .unwrap();
    std::fs::write(vm.join("grants.json"), br#"{"grants":[]}"#).unwrap();
    std::fs::write(vm.join("grants.lock"), b"").unwrap();
    let made: Vec<_> = created_paths(home)
        .into_iter()
        .filter(|p| p.exists())
        .collect();
    assert_eq!(made.len(), 7, "{made:?}");
    let report = HcsHost::new(home, "127.0.0.1:9".parse().unwrap())
        .remove()
        .await
        .unwrap();
    for p in made {
        let p = p.display().to_string();
        assert!(
            report.removed.contains(&p),
            "{p} missing from {:#?}",
            report.removed
        );
    }
    assert!(!vm.exists());
    // Only the tier's own folder goes: the sandbox folder around it stays.
    assert!(home.join("sandbox").exists());
    // A second removal finds nothing and says so.
    let again = HcsHost::new(home, "127.0.0.1:9".parse().unwrap())
        .remove()
        .await
        .unwrap();
    assert!(again.removed.is_empty(), "{:?}", again.removed);
}

#[test]
fn a_new_vm_id_is_a_guid_the_socket_can_parse() {
    let (a, b) = (new_id().unwrap(), new_id().unwrap());
    assert_ne!(a, b);
    assert_eq!(a.len(), 36);
    let g = guid(&a).unwrap();
    assert_eq!(format!("{:08x}", g.data1), a[..8]);
    assert!(guid("not-a-guid").is_err());
    assert_eq!(guid(&vsock_service(5000)).unwrap().data1, 0x1388);
}

#[test]
fn the_group_check_reads_this_processs_token() {
    assert!(in_group("S-1-1-0"), "Everyone");
    assert!(!in_group("S-1-5-32-551"), "Backup Operators");
    assert!(!in_group("not a sid"));
}

#[test]
fn status_is_never_ready_without_the_image() {
    let dir = tempfile::tempdir().unwrap();
    let host = HcsHost::new(dir.path(), "127.0.0.1:9".parse().unwrap());
    match host.status() {
        VmStatus::NotSetUp | VmStatus::Unavailable(_) => {}
        VmStatus::Ready => panic!("ready with no kernel or initrd"),
    }
    // Starting is refused with the reason, and nothing is created.
    let spec = VmSpec {
        workspace: dir.path().into(),
        memory_mb: 512,
        cpus: 2,
        workspace_read_only: false,
    };
    let rt = tokio::runtime::Runtime::new().unwrap();
    let err = rt.block_on(host.start(&spec)).err().unwrap();
    assert!(matches!(err, SandboxError::Unavailable(_)), "{err}");
    assert!(!vm_dir(dir.path()).exists());
}
