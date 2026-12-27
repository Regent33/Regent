//! Real owner and remote routes on an explicitly provisioned, disposable profile.
#![cfg(windows)]
use regent_sandbox::{Policy, SessionTrust, Tier, VmStatus, Wrap};
use regent_tools::infra::sandboxed::SandboxHost;
use std::path::PathBuf;
use std::time::Duration;

#[tokio::test]
#[ignore = "uses HCS and REGENT_VM_TEST_IMAGE"]
async fn installed_vm_routes_sessions_and_stops_on_removal() {
    use std::fs;
    let tmp = tempfile::tempdir().unwrap();
    let owner = tmp.path().to_path_buf();
    let home = owner.join("profile");
    let work = owner.join("work");
    fs::create_dir(&home).unwrap();
    fs::create_dir(&work).unwrap();
    fs::write(work.join("AGENTS.md"), "owner").unwrap();
    let host = SandboxHost::new(owner, home.clone(), Policy::default());
    assert!(host.tier(SessionTrust::ChatPlatform).is_err());
    let image = PathBuf::from(std::env::var_os("REGENT_VM_TEST_IMAGE").unwrap());
    host.setup_vm(image).await.unwrap();
    assert_eq!(host.vm_status(), VmStatus::Ready);
    for (key, trust) in [
        ("local", SessionTrust::Local),
        ("chat", SessionTrust::ChatPlatform),
    ] {
        let vm = host.sandbox(key, trust, &work).await.unwrap().unwrap();
        assert_eq!(vm.tier(), Tier::Vm);
        let out = vm.run(
            "test \"$(uname)\" = Linux && test \"$(cat AGENTS.md)\" = owner && ! (echo overwrite > AGENTS.md) && ! touch new && touch /tmp/scratch",
            &work, Duration::from_secs(5)
        ).await.unwrap();
        assert_eq!(
            out.code,
            Some(0),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
        assert_eq!(fs::read(work.join("AGENTS.md")).unwrap(), b"owner");
        let again = host.sandbox(key, trust, &work).await.unwrap().unwrap();
        assert!(std::sync::Arc::ptr_eq(&vm, &again));
    }
    let other = tmp.path().join("other");
    fs::create_dir(&other).unwrap();
    fs::hard_link(work.join("AGENTS.md"), other.join("linked")).unwrap();
    assert!(
        host.sandbox("other", SessionTrust::ChatPlatform, &other)
            .await
            .is_err()
    );
    let mut policy = Policy::default();
    policy.deny_read.push(work.join("secret"));
    host.apply(&policy);
    assert!(
        host.sandbox("chat", SessionTrust::ChatPlatform, &work)
            .await
            .is_err()
    );
    host.apply(&Policy::default());
    assert!(!host.remove_vm().await.unwrap().is_empty());
    assert!(
        host.sandbox("chat", SessionTrust::ChatPlatform, &work)
            .await
            .is_err()
    );
    assert!(!home.join("sandbox/vm").exists());
}

#[tokio::test]
async fn remote_without_an_artifact_folder_never_inherits_the_owners_cwd() {
    use regent_tools::infra::sandboxed::SandboxedBackend;
    use regent_tools::{DenyAll, TerminalBackend, ToolContext};
    use std::sync::{Arc, OnceLock};
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().to_owned();
    let host = SandboxHost::new(root.clone(), root.join("home"), Policy::default());
    let terminal = SandboxedBackend::new(Arc::new(host), Arc::new(OnceLock::new()));
    let ctx = ToolContext::new(root.clone(), Arc::new(DenyAll)).untrusted();
    let err = terminal
        .run_for("echo blocked", &root, Duration::from_secs(1), &ctx)
        .await
        .err()
        .unwrap();
    assert!(
        err.to_string().contains("dedicated chat artifacts"),
        "{err}"
    );
}
