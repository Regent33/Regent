//! Sandbox critic r2 CR4: every file Regent writes in a Regent home after a
//! sandbox was built, and every workspace made after it, is unreadable to
//! it from the moment it exists, whichever writer made it. The writers are
//! copied as they are: `regent keys set` (temp beside `.env`, owner-only
//! ACL with `icacls /inheritance:r`, replace), `config.yaml` and
//! `gateway-auth.json` (temp, rename), the voice server's token and camera
//! frames (new files), SQLite's `-wal`, a new chat's workspace.

use crate::support::*;
use std::fs;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};

fn host(line: &str, cwd: &Path) -> String {
    let out = std::process::Command::new("cmd")
        .raw_arg(format!("/C {line}"))
        .current_dir(cwd)
        .output()
        .unwrap();
    text(&out.stdout)
}

/// Replaces `path` the way `regent keys set` does.
fn keys_set(path: &Path, body: &str) {
    let tmp = path.with_extension("tmp.1");
    fs::write(&tmp, body).unwrap();
    let sid = host(
        "powershell -NoProfile -Command [Security.Principal.WindowsIdentity]::GetCurrent().User.Value",
        path.parent().unwrap(),
    );
    let grant = format!("*{}:F", sid.trim());
    let out = std::process::Command::new("icacls")
        .arg(&tmp)
        .args(["/inheritance:r", "/grant:r", &grant])
        .output()
        .unwrap();
    assert!(out.status.success(), "icacls: {}", text(&out.stderr));
    fs::rename(&tmp, path).unwrap();
}

/// Replaces `path` through a temp file beside it.
fn temp_and_rename(path: &Path, body: &str) {
    let tmp = path.with_extension("tmp.2");
    fs::write(&tmp, body).unwrap();
    fs::rename(&tmp, path).unwrap();
}

#[tokio::test]
async fn files_regent_writes_after_the_build_are_born_unreadable() {
    let f = fixture();
    let h = f.roots.regent_home.clone();
    for name in ["config.yaml", "gateway-auth.json"] {
        fs::write(h.join(name), "leak-v1").unwrap();
    }
    let sb = sandbox(&f, host_env());
    keys_set(&h.join(".env"), "FAKE_ENV=leak-v2");
    temp_and_rename(&h.join("config.yaml"), "token: leak-v2");
    temp_and_rename(&h.join("gateway-auth.json"), "leak-v2");
    let made: Vec<(PathBuf, &str)> = vec![
        (h.join("voice-call.token"), "leak-token"),
        (h.join("voice").join("camera-frame.jpg"), "leak-frame"),
        (h.join("state.db-wal"), "leak-wal"),
        (h.join("workspaces").join("s3").join("notes.md"), "leak-s3"),
    ];
    for (p, body) in &made {
        fs::create_dir_all(p.parent().unwrap()).unwrap();
        fs::write(p, body).unwrap();
    }
    let rewritten = [".env", "config.yaml", "gateway-auth.json"].map(|n| h.join(n));
    for p in rewritten.iter().chain(made.iter().map(|(p, _)| p)) {
        let out = run(&sb, &f, &format!(r#"type "{}""#, p.display())).await;
        assert!(!text(&out.stdout).contains("leak"), "read {}", p.display());
    }
    // The session's own area still reads, writes, and reads what the owner
    // adds to it.
    fs::write(f.roots.workspace.join("owner.txt"), "owner-ok").unwrap();
    let out = run(
        &sb,
        &f,
        "type main.rs & type owner.txt & echo new> new.txt & type new.txt",
    )
    .await;
    for want in ["fn main", "owner-ok", "new"] {
        assert!(text(&out.stdout).contains(want), "{want}: {out:?}");
    }
}

/// A credential file that appears after the build is labelled before the
/// next command, not at the next build.
#[tokio::test]
async fn a_secret_made_after_the_build_is_unreadable_to_the_next_command() {
    let f = fixture();
    let sb = sandbox(&f, host_env());
    let creds = f.roots.home.join(".git-credentials");
    fs::write(&creds, "https://leak:leak@example.com").unwrap();
    let out = run(&sb, &f, &format!(r#"type "{}""#, creds.display())).await;
    assert!(!text(&out.stdout).contains("leak"), "{out:?}");
}

/// The home labelled again (another process's build) while a session holds
/// its workspace: the session keeps its own area.
#[tokio::test]
async fn a_held_workspace_keeps_its_area_when_the_home_is_labelled_again() {
    let f = fixture();
    let sb = sandbox(&f, host_env());
    let policy = regent_sandbox::Policy::default().resolve(&f.roots);
    regent_sandbox::Restricted::unlabel(&policy).unwrap();
    drop(sandbox(&f, host_env()));
    let out = run(&sb, &f, "type main.rs && echo ok> again.txt").await;
    assert_eq!(out.code, Some(0), "{}", text(&out.stderr));
}
