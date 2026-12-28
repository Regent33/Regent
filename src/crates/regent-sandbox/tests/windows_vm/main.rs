//! Live probes of the Windows VM tier (plan task V2): real Host Compute
//! Service VMs, started on this machine as the normal user (no admin, no
//! HKLM write). They need a test image and are ignored by default:
//!
//! ```text
//! set REGENT_VM_TEST_IMAGE=<folder with kernel and initrd.img>
//! cargo test -p regent-sandbox --test windows_vm -- --ignored --test-threads=1
//! ```
//!
//! Every VM a test starts is stopped (or dies with the test process), and
//! the cleanup tests prove no VM and no VM ACE is left behind.
#![cfg(windows)]

mod bench;
mod cleanup;
mod integrity;
mod kill;
mod net;
mod support;

use regent_sandbox::{VmHost, VmSession, VmStatus};
use std::fs;
use support::*;

#[tokio::test]
#[ignore = "starts a VM; needs REGENT_VM_TEST_IMAGE"]
async fn the_guest_sees_only_work_and_tmp() {
    let (f, p) = (fixture(), proxy(&[]).await);
    let vm = host(&f, &p).start_vm(&f.spec()).await.unwrap();
    let restrictions = run(
        &vm,
        "test \"$(id -u)\" = 1000 && test \"$(id -g)\" = 1000 \
         && grep -Eq '^NoNewPrivs:[[:space:]]+1$' /proc/self/status \
         && grep -Eq '^Seccomp:[[:space:]]+2$' /proc/self/status \
         && grep -Eq '^CapEff:[[:space:]]+0+$' /proc/self/status",
    )
    .await;
    assert_eq!(restrictions.code, Some(0), "{}", text(&restrictions.stderr));
    let mounts = text(&run(&vm, "cat /proc/mounts").await.stdout);
    let shares: Vec<_> = mounts
        .lines()
        .filter(|l| l.contains(" 9p "))
        .map(|l| l.split(' ').take(2).collect::<Vec<_>>().join(" "))
        .collect();
    assert_eq!(shares, ["work /work"], "{mounts}");
    for l in mounts.lines() {
        let fs = l.split(' ').nth(2).unwrap_or_default();
        let guest_own = [
            "rootfs", "proc", "sysfs", "devtmpfs", "cgroup2", "9p", "vfat",
        ];
        assert!(guest_own.contains(&fs), "a mount from elsewhere: {l}");
    }
    vm.release().await;
}

#[tokio::test]
#[ignore = "starts a VM; needs REGENT_VM_TEST_IMAGE"]
async fn a_write_to_work_lands_in_the_workspace_and_nowhere_else() {
    let (f, p) = (fixture(), proxy(&[]).await);
    let vm = host(&f, &p).start_vm(&f.spec()).await.unwrap();
    let root = run(&vm, "stat -c '%u:%g:%a' /").await;
    assert_eq!(
        text(&root.stdout).trim(),
        "0:0:755",
        "guest root ownership and mode"
    );
    let out = run(
        &vm,
        "cat src/main.rs && echo hi > from-guest.txt && echo t > /tmp/t.txt \
         && ! (echo x > /outside.txt) && ! (echo y > /work/../escape.txt)",
    )
    .await;
    assert_eq!(out.code, Some(0), "{}", text(&out.stderr));
    assert_eq!(text(&out.stdout), "fn main() {}");
    assert_eq!(
        fs::read_to_string(f.ws.join("from-guest.txt")).unwrap(),
        "hi\n"
    );
    assert!(!f.tmp.join("t.txt").exists());
    assert_eq!(text(&run(&vm, "cat /tmp/t.txt").await.stdout), "t\n");
    // The guest shell has no write permission to the root filesystem.
    for name in ["outside.txt", "escape.txt"] {
        assert!(
            !tree(f.dir.path()).iter().any(|p| p.ends_with(name)),
            "{name} reached the host"
        );
    }
    vm.release().await;
}

#[tokio::test]
#[ignore = "starts a VM; needs REGENT_VM_TEST_IMAGE"]
async fn the_env_file_and_the_hosts_env_never_reach_the_guest() {
    let (f, p) = (fixture(), proxy(&[]).await);
    let vm = host(&f, &p).start_vm(&f.spec()).await.unwrap();
    let env_file = f.home.join(".env");
    let cmd = format!(
        "env; echo ---; cat '{}'; grep -rsl REGENT_STAND_IN /bin /etc /home /lib /media /mnt \
         /opt /root /run /sbin /srv /usr /var /work /tmp; echo scanned",
        env_file.display()
    );
    let out = text(&run(&vm, &cmd).await.stdout);
    assert!(
        out.ends_with("scanned\n") && !out.contains("REGENT_STAND_IN"),
        "{out}"
    );
    let allowed = [
        "PATH",
        "HOME",
        "TERM",
        "PWD",
        "SHLVL",
        "HTTP_PROXY",
        "HTTPS_PROXY",
        "ALL_PROXY",
        "http_proxy",
        "https_proxy",
        "all_proxy",
    ];
    let env = out.split("---").next().unwrap();
    for line in env.lines() {
        let name = line.split('=').next().unwrap();
        assert!(allowed.contains(&name), "unexpected guest env {line}");
    }
    assert!(env.contains("HOME=/work\n"), "{env}");
    vm.release().await;
}

#[tokio::test]
#[ignore = "needs REGENT_VM_TEST_IMAGE"]
async fn status_is_ready_only_with_the_image_on_this_pc() {
    let (f, p) = (fixture(), proxy(&[]).await);
    let host = host(&f, &p);
    // This user is in Hyper-V Administrators and the platform is on.
    assert_eq!(host.status(), VmStatus::Ready);
    fs::remove_file(
        f.home
            .join("sandbox")
            .join("vm")
            .join("image")
            .join("initrd.img"),
    )
    .unwrap();
    assert_eq!(host.status(), VmStatus::NotSetUp);
}

#[tokio::test]
#[ignore = "starts a VM; needs REGENT_VM_TEST_IMAGE"]
async fn private_vhdx_survives_idle_and_is_removed_on_release() {
    let (f, p) = (fixture(), proxy(&[]).await);
    let vm = host(&f, &p).start_vm(&f.spec()).await.unwrap();
    let file = f
        .home
        .join("sandbox/vm")
        .join(format!("scratch-{}.vhdx", vm.id()));
    assert!(file.is_file(), "missing session VHDX");
    let out = run(
        &vm,
        "grep ' /tmp ' /proc/mounts && echo private >/tmp/regent-test && sync",
    )
    .await;
    assert_eq!(out.code, Some(0), "{}", text(&out.stderr));
    let mount = text(&out.stdout);
    for expected in ["/dev/sda /tmp vfat", "nosuid", "nodev", "noexec"] {
        assert!(mount.contains(expected), "{mount}");
    }
    assert!(!f.tmp.join("regent-test").exists());
    vm.stop().await;
    assert!(file.is_file());
    assert_eq!(
        text(&run(&vm, "cat /tmp/regent-test").await.stdout),
        "private\n"
    );
    vm.release().await;
    assert!(!file.exists(), "scratch disk survived session release");
}
