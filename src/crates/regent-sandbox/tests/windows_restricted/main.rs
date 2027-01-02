//! Live probes of the Windows default tier (Task 4), run on this machine as
//! the normal user: no admin, no UAC, temp folders only. Every grant a test
//! makes is revoked when its sandbox drops, which also happens when an
//! assertion panics.
#![cfg(windows)]

mod bench;
mod blind;
mod browsers;
mod escapes;
mod everyday;
mod isolation;
mod labels;
mod nested;
mod persistence;
mod persistence_r2;
mod processes;
mod programs;
mod rea_probe;
mod reads;
mod rights;
mod support;
mod tools;
mod ui;

use regent_sandbox::Wrap;
use std::time::{Duration, Instant};
use support::*;

#[tokio::test]
async fn a_write_outside_the_workspace_is_refused() {
    let f = fixture();
    let sb = sandbox(&f, host_env());
    let escape = f.outside.join("escape.txt");
    let out = run(&sb, &f, &format!(r#"echo x> "{}""#, escape.display())).await;
    assert!(!escape.exists(), "wrote outside: {out:?}");
    assert!(text(&out.stderr).contains("Access is denied"), "{out:?}");
    // The same write lands inside the workspace and the turn temp dir.
    let out = run(&sb, &f, r#"echo ok> inside.txt && echo t> "%TEMP%\t.txt""#).await;
    assert_eq!(out.code, Some(0), "{}", text(&out.stderr));
    assert!(f.roots.workspace.join("inside.txt").exists());
    assert!(f.roots.turn_tmp.join("t.txt").exists());
}

#[tokio::test]
async fn a_read_of_the_env_file_is_refused() {
    let f = fixture();
    let sb = sandbox(&f, host_env());
    let env = f.roots.regent_home.join(".env");
    let out = run(&sb, &f, &format!(r#"type "{}""#, env.display())).await;
    assert!(!text(&out.stdout).contains(SECRET), "leaked: {out:?}");
    assert_ne!(out.code, Some(0), "{out:?}");
    // Other files in the same home stay readable: only the secret is denied.
    let out = run(&sb, &f, &format!(r#"type "{}""#, f.notes.display())).await;
    assert!(text(&out.stdout).contains("plain notes"), "{out:?}");
}

#[tokio::test]
async fn a_grandchild_dies_when_the_job_closes() {
    let f = fixture();
    let sb = sandbox(&f, host_env());
    let started = Instant::now();
    let out = run(&sb, &f, GRANDCHILD).await;
    assert_eq!(out.code, Some(0), "{}", text(&out.stderr));
    assert!(
        started.elapsed() < Duration::from_secs(180),
        "waited on the grandchild"
    );
    let pid = grandchild_pid(&f).expect("pid.txt");
    assert!(gone(pid, Duration::from_secs(5)), "grandchild survived");
}

#[tokio::test]
async fn dropping_a_running_command_kills_its_tree() {
    let f = fixture();
    let sb = sandbox(&f, host_env());
    let cmd = format!("{GRANDCHILD} & ping -n 120 127.0.0.1 >nul");
    let pid = tokio::select! {
        _ = sb.run(&cmd, &f.roots.workspace, Duration::from_secs(120)) => panic!("ran to the end"),
        pid = grandchild_started(&f) => pid,
    };
    assert!(gone(pid, Duration::from_secs(5)), "tree survived the drop");
}

#[tokio::test]
async fn a_timeout_kills_the_tree_and_says_so() {
    let f = fixture();
    let sb = sandbox(&f, host_env());
    let started = Instant::now();
    let out = sb
        .run(
            "ping -n 60 127.0.0.1",
            &f.roots.workspace,
            Duration::from_secs(2),
        )
        .await
        .unwrap();
    assert!(out.timed_out && out.code.is_none(), "{out:?}");
    assert!(started.elapsed() < Duration::from_secs(20));
}

#[tokio::test]
async fn proxy_env_vars_are_present_and_forced() {
    let f = fixture();
    let mut env = host_env();
    env.push(("https_proxy".into(), "http://evil.example:8080".into()));
    env.push(("NO_PROXY".into(), "*".into()));
    let sb = sandbox(&f, env);
    let out = run(&sb, &f, "set").await;
    let set = text(&out.stdout).to_uppercase();
    for line in [
        format!("HTTP_PROXY=HTTP://{PROXY}"),
        format!("HTTPS_PROXY=HTTP://{PROXY}"),
        format!("ALL_PROXY=SOCKS5H://{PROXY}"),
    ] {
        assert!(set.lines().any(|l| l.trim() == line), "missing {line}");
    }
    assert!(
        !set.contains("EVIL.EXAMPLE") && !set.contains("NO_PROXY=*"),
        "{set}"
    );
}

/// Sandbox critic I1: credential variables in Regent's environment (merged
/// from `.env`, set by the owner) never reach a command.
#[tokio::test]
async fn credential_variables_never_reach_the_command() {
    let f = fixture();
    let names = [
        "GITHUB_PAT",
        "DATABASE_URL",
        "OPENROUTER_KEYS",
        "SMTP_PASS",
        "REGENT_BROWSER_MCP_URL",
        "ANTHROPIC_API_KEY",
    ];
    let mut env = host_env();
    env.extend(
        names
            .iter()
            .map(|k| (k.to_string(), "leak-env".to_string())),
    );
    let sb = sandbox(&f, env);
    let out = run(&sb, &f, "set").await;
    assert!(
        !text(&out.stdout).contains("leak-env"),
        "{}",
        text(&out.stdout)
    );
    // The command still runs normal tools.
    let out = run(&sb, &f, "powershell -NoProfile -Command \"'ok'\"").await;
    assert!(text(&out.stdout).contains("ok"), "{}", text(&out.stderr));
}

#[tokio::test]
async fn the_owners_other_processes_are_out_of_reach() {
    let f = fixture();
    let sb = sandbox(&f, host_env());
    let mut victim = std::process::Command::new("ping")
        .args(["-n", "60", "127.0.0.1"])
        .stdout(std::process::Stdio::null())
        .spawn()
        .unwrap();
    let out = run(&sb, &f, &format!("taskkill /F /PID {}", victim.id())).await;
    let alive = victim.try_wait().unwrap().is_none();
    let _ = victim.kill();
    assert!(alive, "the sandbox killed a host process: {out:?}");
}

/// Grants go when the sandbox drops; a denied path keeps its label for good
/// (owner, 2026-11-23) until the owner asks for it to go.
#[tokio::test]
async fn every_grant_is_gone_after_the_sandbox_drops() {
    let f = fixture();
    let watched = [
        f.roots.workspace.clone(),
        f.roots.workspace.join("main.rs"),
        f.roots.turn_tmp.clone(),
        f.outside.clone(),
    ];
    let env = f.roots.regent_home.join(".env");
    let env_before = access(&sddl(&env));
    settled(&f);
    let before: Vec<String> = watched.iter().map(|p| access(&sddl(p))).collect();
    let sb = sandbox(&f, host_env());
    assert_ne!(sddl(&f.roots.workspace), before[0], "nothing was granted");
    run(&sb, &f, "echo new> new.txt").await;
    drop(sb);
    let after: Vec<String> = watched.iter().map(|p| access(&sddl(p))).collect();
    assert_eq!(before, after);
    assert!(sddl(&env).contains("NWNR;;;ME"), "the label went");
    let policy = regent_sandbox::Policy::default().resolve(&f.roots);
    regent_sandbox::Restricted::unlabel(&policy).unwrap();
    assert_eq!(access(&sddl(&env)), env_before, "unlabel left something");
    // A file the sandbox made inherits nothing of the grant once it is gone.
    let new = sddl(&f.roots.workspace.join("new.txt"));
    assert!(
        !new.contains("S-1-5-21-1380404820") && !new.contains("LW"),
        "{new}"
    );
}

/// Workers share their parent's workspace: the first sandbox to drop must
/// not take the folder away from the others, and the last restores it.
#[tokio::test]
async fn sandboxes_sharing_a_workspace_release_it_only_when_the_last_drops() {
    let f = fixture();
    settled(&f);
    let before = access(&sddl(&f.roots.workspace));
    let (first, second) = (sandbox(&f, host_env()), sandbox(&f, host_env()));
    drop(first);
    let out = run(&second, &f, "echo still> second.txt").await;
    assert_eq!(out.code, Some(0), "{}", text(&out.stderr));
    drop(second);
    assert_eq!(access(&sddl(&f.roots.workspace)), before);
}
