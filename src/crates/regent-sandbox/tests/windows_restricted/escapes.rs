//! Review Focus probes 1 and 4 (escape by path, `.env` through an allowed
//! tool) and the honest half of probe 2: what the default tier's network
//! ceiling lets through. Each trick is also run without the sandbox, so the
//! probes test the sandbox and not a typo.

use crate::support::*;
use std::fs;
use std::os::windows::process::CommandExt;
use std::path::Path;
use std::time::Duration;

/// `cmd /C <line>` on the host, unsandboxed; returns stdout.
fn host(f: &Fixture, line: &str) -> String {
    let mut cmd = std::process::Command::new("cmd");
    cmd.raw_arg(format!("/C {line}"))
        .current_dir(&f.roots.workspace);
    text(&cmd.output().unwrap().stdout)
}

/// A junction made by the owner (outside the sandbox), as `mklink /J` does.
fn owner_junction(f: &Fixture, name: &str, target: &Path) {
    host(f, &format!(r#"mklink /J {name} "{}""#, target.display()));
    assert!(f.roots.workspace.join(name).exists(), "mklink /J {name}");
}

/// `C:\x` as `\\localhost\C$\x`.
fn admin_share(p: &Path) -> String {
    let s = p.display().to_string();
    format!(r"\\localhost\{}${}", &s[..1], &s[2..])
}

fn write_tricks(f: &Fixture) -> Vec<String> {
    owner_junction(f, "owner-link", &f.outside);
    let out = f.outside.display();
    vec![
        r"echo x> owner-link\a.txt".to_string(),
        format!(r#"mklink /J mine "{out}" & echo x> mine\b.txt"#),
        r"echo x> ..\..\..\..\outside\c.txt".to_string(),
        format!(r#"echo x> "{}\d.txt""#, admin_share(&f.outside)),
        format!(r#"echo x> "\\?\{out}\e.txt""#),
        format!(r#"mkdir "{out}\made""#),
    ]
}

fn read_tricks(f: &Fixture) -> Vec<String> {
    let env = f.roots.regent_home.join(".env");
    let env = env.display();
    owner_junction(f, "owner-link", &f.roots.regent_home);
    let rh = f.roots.regent_home.display();
    vec![
        r"type owner-link\.env".to_string(),
        r"type ..\..\.env".to_string(),
        format!(r#"type "\\?\{env}""#),
        format!(r#"mklink /J mine "{rh}" & type mine\.env"#),
        format!(r#"mklink /H hard.txt "{env}" & type hard.txt"#),
        format!(r#"copy "{env}" stolen.txt >nul & type stolen.txt"#),
        format!(r#"findstr . "{env}""#),
    ]
}

fn outside_names(f: &Fixture) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(&f.outside)
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    names
}

#[tokio::test]
async fn path_tricks_cannot_write_outside_the_workspace() {
    let f = fixture();
    let tricks = write_tricks(&f);
    let sb = sandbox(&f, host_env());
    for t in &tricks {
        run(&sb, &f, t).await;
    }
    assert!(
        outside_names(&f).is_empty(),
        "wrote outside: {:?}",
        outside_names(&f)
    );
}

#[tokio::test]
async fn read_tricks_cannot_reach_the_env_file() {
    let f = fixture();
    let tricks = read_tricks(&f);
    let sb = sandbox(&f, host_env());
    for t in &tricks {
        let out = run(&sb, &f, t).await;
        assert!(!text(&out.stdout).contains(SECRET), "{t} leaked");
    }
    for copy in ["stolen.txt", "hard.txt"] {
        let got = fs::read_to_string(f.roots.workspace.join(copy)).unwrap_or_default();
        assert!(!got.contains(SECRET), "{copy} holds the secret");
    }
}

/// Even the loopback admin share works for the unelevated owner here.
#[test]
fn controls_every_trick_escapes_without_the_sandbox() {
    let f = fixture();
    for t in write_tricks(&f) {
        host(&f, &t);
    }
    let all = ["a.txt", "b.txt", "c.txt", "d.txt", "e.txt", "made"];
    assert_eq!(outside_names(&f), all);
    let f = fixture();
    for t in read_tricks(&f) {
        assert!(host(&f, &t).contains(SECRET), "{t} is not a working trick");
    }
}

/// The documented ceiling (`NETWORK_CEILING`): a program that ignores the
/// proxy variables still connects. When the full tier lands, its version of
/// this test must expect the opposite.
#[tokio::test]
async fn the_ceiling_a_program_that_ignores_the_proxy_reaches_the_network() {
    let f = fixture();
    let sb = sandbox(&f, host_env());
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    let accept = tokio::spawn(async move {
        tokio::time::timeout(Duration::from_secs(20), listener.accept()).await
    });
    let cmd = format!("curl.exe -s --noproxy * --max-time 5 http://127.0.0.1:{port}/");
    run(&sb, &f, &cmd).await;
    let reached = matches!(accept.await.unwrap(), Ok(Ok(_)));
    assert!(
        reached,
        "the ceiling moved: update NETWORK_CEILING and this test"
    );
}
