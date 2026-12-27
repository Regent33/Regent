//! Review Focus probe 5: bubblewrap missing, or unable to make a sandbox
//! here. The tier refuses with the fix, never runs on the host. The only
//! test in this binary, because it changes `PATH` for the whole process.
#![cfg(target_os = "linux")]

use regent_sandbox::{Bubblewrap, NativeStatus, Policy, Roots, SandboxError};
use std::fs;
use std::os::unix::fs::PermissionsExt;

#[test]
fn a_missing_or_broken_bwrap_refuses_with_the_fix() {
    let dir = tempfile::tempdir().unwrap();
    let home = dir.path().join("home");
    let roots = Roots {
        regent_home: home.join(".regent"),
        workspace: home.join("work"),
        turn_tmp: dir.path().join("turn"),
        home,
    };
    fs::create_dir_all(&roots.workspace).unwrap();
    let policy = Policy::default().resolve(&roots);
    let refusal = |path: &std::path::Path| {
        // SAFETY: the only test in this binary; nothing else reads PATH.
        unsafe { std::env::set_var("PATH", path) };
        let proxy = "127.0.0.1:9".parse().unwrap();
        let why = match Bubblewrap::new(&policy, proxy, Vec::new()) {
            Err(SandboxError::Unavailable(why)) => why,
            Err(e) => panic!("wrong refusal: {e}"),
            Ok(_) => panic!("built a sandbox without a working bwrap"),
        };
        // The terminal asks before it builds one: the same answer.
        assert_eq!(Bubblewrap::status(), NativeStatus::Missing(why.clone()));
        why
    };
    let why = refusal(&dir.path().join("nowhere"));
    assert!(why.contains("sudo apt install bubblewrap"), "{why}");
    // A bwrap that can't make namespaces, as under Ubuntu's AppArmor rule.
    let bin = dir.path().join("bin");
    fs::create_dir_all(&bin).unwrap();
    let fake = bin.join("bwrap");
    let script = "#!/bin/sh\necho 'bwrap: setting up uid map: Permission denied' >&2\nexit 1\n";
    fs::write(&fake, script).unwrap();
    fs::set_permissions(&fake, fs::Permissions::from_mode(0o755)).unwrap();
    let why = refusal(&bin);
    assert!(why.contains("can't make a sandbox here"), "{why}");
    assert!(
        why.contains("setting up uid map: Permission denied"),
        "{why}"
    );
}
