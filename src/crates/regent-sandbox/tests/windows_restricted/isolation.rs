//! Sandbox critic I3: one sandbox could open another's process with the
//! rights to start a child under it (and so write the other's workspace)
//! or to inject a thread. Two chats' sessions must not touch each other.

use crate::support::*;
use regent_sandbox::{Policy, Restricted, Roots, Wrap};
use std::fs;
use std::os::windows::process::CommandExt;
use std::path::Path;
use std::time::Duration;

/// PowerShell that opens `pid` with `rights` and prints OPENED or REFUSED.
pub fn open_probe(pid: u32, rights: u32) -> String {
    format!(
        r#"powershell -NoProfile -Command "$k = Add-Type -PassThru -Name K -Namespace W -MemberDefinition '[DllImport(\"kernel32.dll\")] public static extern IntPtr OpenProcess(uint a, bool i, int p);'; if ($k::OpenProcess({rights}, $false, {pid}) -ne [IntPtr]::Zero) {{ 'OPENED' }} else {{ 'REFUSED' }}""#
    )
}

/// CREATE_PROCESS | CREATE_THREAD | VM_OPERATION | VM_WRITE.
const TAMPER: u32 = 0x0080 | 0x0002 | 0x0008 | 0x0020;
const IDLE: &str = r#"powershell -NoProfile -Command "Set-Content pid.txt $PID; Start-Sleep 60""#;

async fn pid_in(dir: &Path) -> u32 {
    loop {
        if let Some(pid) = fs::read_to_string(dir.join("pid.txt"))
            .ok()
            .and_then(|s| s.trim().parse().ok())
        {
            return pid;
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
}

#[tokio::test]
async fn one_sandbox_cannot_open_anothers_process() {
    let f = fixture();
    let s2 = f.roots.regent_home.join("workspaces").join("s2");
    fs::create_dir_all(&s2).unwrap();
    let a = sandbox(&f, host_env());
    let roots = Roots {
        workspace: s2.clone(),
        ..f.roots.clone()
    };
    let b = Restricted::new(&Policy::default().resolve(&roots), proxy(), host_env()).unwrap();
    let idle = b.run(IDLE, &s2, Duration::from_secs(90));
    tokio::pin!(idle);
    let pid = tokio::select! {
        _ = &mut idle => panic!("the idle sandbox ended"),
        pid = pid_in(&s2) => pid,
    };
    let out = run(&a, &f, &open_probe(pid, TAMPER)).await;
    assert!(
        text(&out.stdout).contains("REFUSED"),
        "{}{}",
        text(&out.stdout),
        text(&out.stderr)
    );
    // Limit: read access (PROCESS_VM_READ) still opens, measured 2026-11-24:
    // reads aren't checked against restricting SIDs, and the user stays in
    // the DACL so a process can open itself.
    // The owner (unsandboxed) still can: the probe works.
    let host = std::process::Command::new("cmd")
        .raw_arg(format!("/C {}", open_probe(pid, TAMPER)))
        .output()
        .unwrap();
    assert!(text(&host.stdout).contains("OPENED"), "the probe is broken");
}

/// Sandbox critic r2 M7: the turn temp was granted to the workspace's SID,
/// so another session on the same workspace could write it.
#[tokio::test]
async fn a_sandbox_cannot_write_another_sessions_turn_temp() {
    let f = fixture();
    let a = sandbox(&f, host_env());
    let roots = Roots {
        turn_tmp: f.dir().join("turn2"),
        ..f.roots.clone()
    };
    fs::create_dir_all(&roots.turn_tmp).unwrap();
    let b = Restricted::new(&Policy::default().resolve(&roots), proxy(), host_env()).unwrap();
    let theirs = roots.turn_tmp.join("from-a.txt");
    let out = run(&a, &f, &format!(r#"echo a> "{}""#, theirs.display())).await;
    assert!(!theirs.exists(), "wrote the other session's temp: {out:?}");
    let own = r#"echo b> "%TEMP%\own.txt""#;
    let out = b
        .run(own, &f.roots.workspace, Duration::from_secs(60))
        .await;
    assert_eq!(out.unwrap().code, Some(0), "lost its own temp");
    assert!(roots.turn_tmp.join("own.txt").exists());
}
