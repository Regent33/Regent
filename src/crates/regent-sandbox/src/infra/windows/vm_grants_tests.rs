use super::*;

#[test]
fn legacy_grants_without_a_holder_survive_a_journal_read() {
    let dir = tempfile::tempdir().unwrap();
    let vm = vm_dir(dir.path());
    std::fs::create_dir_all(&vm).unwrap();
    std::fs::write(
        vm.join("grants.json"),
        br#"{"grants":[{"vm":"old","path":"C:\\work"}]}"#,
    )
    .unwrap();
    let locked = open(dir.path()).unwrap();
    let grants = locked.grants();
    assert_eq!(grants.len(), 1);
    assert_eq!(grants[0].vm, "old");
    let live = Listed {
        id: "OLD".into(),
        owner: "regent-sandbox".into(),
    };
    assert!(!grants[0].expired(&[live]));
    assert!(grants[0].expired(&[]));
}

#[test]
fn a_corrupt_journal_cannot_be_opened_for_writing() {
    let dir = tempfile::tempdir().unwrap();
    let vm = vm_dir(dir.path());
    std::fs::create_dir_all(&vm).unwrap();
    let file = vm.join("grants.json");
    std::fs::write(&file, b"{").unwrap();
    assert!(open(dir.path()).is_err());
    assert_eq!(std::fs::read(file).unwrap(), b"{");
}

#[test]
fn a_failed_revoke_is_retried_without_disturbing_an_idle_session() {
    let dir = tempfile::tempdir().unwrap();
    let vm = vm_dir(dir.path());
    std::fs::create_dir_all(&vm).unwrap();
    let mut locked = open(dir.path()).unwrap();
    for id in ["idle", "ended"] {
        locked.record.grants.push(Grant {
            vm: id.to_owned(),
            path: dir.path().to_owned(),
            disk: None,
            holder: Some(Holder::mine()),
        });
    }
    locked.save().unwrap();
    assert!(locked.grants().iter().all(|g| !g.expired(&[])));
    let revoked = locked
        .revoke_where(
            |g| g.vm == "ended",
            |_| Err(io::ErrorKind::PermissionDenied.into()),
        )
        .unwrap();
    assert!(revoked.is_empty());
    drop(locked);

    let mut retry = open(dir.path()).unwrap();
    assert_eq!(retry.grants().len(), 2);
    let done = retry.revoke_where(|g| g.expired(&[]), |_| Ok(())).unwrap();
    assert_eq!(done.len(), 1);
    assert_eq!(done[0].vm, "ended");
    assert_eq!(retry.grants().len(), 1);
    assert_eq!(retry.grants()[0].vm, "idle");
}

#[test]
#[ignore = "creates temporary dynamic disks without attaching them"]
fn a_crash_before_finalizing_the_grant_only_removes_the_reserved_disk() {
    let dir = tempfile::tempdir().unwrap();
    let home = dir.path();
    let vm = super::super::vm_hcs::new_id().unwrap();
    let file = vm_disk::path(&vm_dir(home), &vm).unwrap();
    std::fs::create_dir_all(vm_dir(home)).unwrap();
    let pending = open(home).unwrap().reserve(&vm, &file).unwrap();
    // Lose every in-memory record before the final save.
    pending.create(&file).unwrap();
    let saved = file.with_extension("saved");
    std::fs::rename(&file, &saved).unwrap();
    let other = Disk::reserve().unwrap().create(&file).unwrap();
    let clean = || {
        open(home)
            .unwrap()
            .revoke_where(|_| true, |_| panic!("no ACL changes expected"))
            .unwrap()
    };
    assert!(clean().is_empty());
    assert!(file.exists());
    other.discard(&file).unwrap();
    std::fs::rename(saved, &file).unwrap();
    assert_eq!(clean().len(), 1);
    assert!(!file.exists());
    assert!(open(home).unwrap().grants().is_empty());
}
