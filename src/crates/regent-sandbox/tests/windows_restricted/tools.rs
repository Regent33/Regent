//! Sandbox critic r2 I5: the command's environment broke Rust and Python
//! (rustup found no toolchain; Python's install manager had no
//! `LOCALAPPDATA`). Each tool runs on a tiny project that downloads nothing.
//! A tool this machine lacks is skipped, saying so.

use crate::support::*;
use std::fs;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::Instant;

/// Whether `line` succeeds on the host: the tool is installed.
fn installed(line: &str) -> bool {
    let out = std::process::Command::new("cmd")
        .args(["/C", line])
        .output();
    out.is_ok_and(|o| o.status.success())
}

fn write(dir: &Path, files: &[(&str, &str)]) {
    for (name, body) in files {
        let path = dir.join(name);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, body).unwrap();
    }
}

/// Runs `line` in a sandbox on `f`, printing how long it took.
async fn timed(f: &Fixture, line: &str) -> regent_sandbox::CommandOutput {
    let sb = sandbox(f, host_env());
    let started = Instant::now();
    let out = run(&sb, f, line).await;
    println!("{line}: {:?} in the sandbox", started.elapsed());
    out
}

#[tokio::test]
async fn the_system_folders_reach_a_command_and_what_they_hold_stays_labelled() {
    let f = fixture();
    let local = f.roots.home.join("AppData").join("Local");
    let profile = r"Google\Chrome\User Data\Default\Cookies";
    write(&local, &[(profile, "leak-cookie")]);
    let mut env = host_env();
    env.retain(|(k, _)| !k.eq_ignore_ascii_case("LOCALAPPDATA"));
    env.push(("LOCALAPPDATA".into(), local.display().to_string()));
    let sb = sandbox(&f, env);
    let line =
        format!(r#"echo [%LOCALAPPDATA%] [%ProgramFiles%] & type "%LOCALAPPDATA%\{profile}""#);
    let out = run(&sb, &f, &line).await;
    let said = text(&out.stdout);
    assert!(said.contains(&format!("[{}]", local.display())), "{said}");
    assert!(!said.contains("[%ProgramFiles%]"), "{said}");
    assert!(
        !said.contains("leak-cookie"),
        "read a browser profile: {said}"
    );
}

#[tokio::test]
async fn rustup_finds_the_owners_toolchain() {
    if !installed("rustc --version") {
        return eprintln!("skipped: Rust is not installed");
    }
    let f = fixture();
    let out = timed(&f, "cargo --version && rustc --version").await;
    assert_eq!(out.code, Some(0), "{}", text(&out.stderr));
    assert!(text(&out.stdout).contains("rustc "), "{out:?}");
}

/// Blocked (measured 2026-12-16): rustc creates a named semaphore for its
/// jobserver, and since the logon SID stopped being a restricting SID
/// (r2 I2) no Win32 named object can be created or opened in the sandbox:
/// the session's object directory grants create only to the user and the
/// logon SID, and its `Restricted` fallback grants it to no one. Opening
/// that up lets a sandbox plant names the owner's programs open, so it
/// waits on the lead's ruling. Three ways around it don't work
/// (docs/backlog/builds-in-the-windows-sandbox.md).
#[tokio::test]
#[ignore = "blocked: no named kernel objects in the sandbox (rustc's jobserver)"]
async fn cargo_builds_and_runs_a_crate() {
    if !installed("cargo --version") {
        return eprintln!("skipped: cargo is not installed");
    }
    let f = fixture();
    let toml =
        "[package]\nname = \"tiny\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n[workspace]\n";
    let main = "fn main() { println!(\"tiny ok\"); }\n";
    write(
        &f.roots.workspace,
        &[("Cargo.toml", toml), (r"src\main.rs", main)],
    );
    let out = timed(&f, "cargo run --offline --quiet").await;
    if out.code != Some(0) {
        diagnose_build(&f).await;
    }
    assert_eq!(out.code, Some(0), "{}", text(&out.stderr));
    assert!(text(&out.stdout).contains("tiny ok"), "{out:?}");
    // Cargo's home is the workspace's cache in the Regent home.
    let caches = f.roots.regent_home.join("sandbox-cache");
    let homes: Vec<_> = (fs::read_dir(&caches).unwrap())
        .map(|d| d.unwrap().path().join("cargo"))
        .collect();
    assert!(homes.iter().any(|h| h.exists()), "{homes:?}");
}

#[tokio::test]
async fn npm_ci_installs_a_package_without_dependencies() {
    if !installed("npm --version") {
        return eprintln!("skipped: npm is not installed");
    }
    let f = fixture();
    let package = r#"{"name": "tiny", "version": "1.0.0", "private": true}"#;
    let lock = r#"{"name": "tiny", "version": "1.0.0", "lockfileVersion": 3, "requires": true,
        "packages": {"": {"name": "tiny", "version": "1.0.0"}}}"#;
    write(
        &f.roots.workspace,
        &[("package.json", package), ("package-lock.json", lock)],
    );
    let out = timed(&f, "npm ci --no-audit --no-fund").await;
    assert_eq!(out.code, Some(0), "{}", text(&out.stderr));
    assert!(text(&out.stdout).contains("up to date"), "{out:?}");
    // npm's cache (its logs at least) is the workspace's, not the owner's.
    let caches = f.roots.regent_home.join("sandbox-cache");
    let mut npm = fs::read_dir(&caches)
        .unwrap()
        .map(|d| d.unwrap().path().join("npm"));
    assert!(npm.any(|p| p.exists()), "npm wrote no cache");
}

/// `node --test` starts a Node for each test file and reads it through a pipe.
/// Refused, every project tested that way looked broken, and a finished change
/// was "repaired" or taken back (2026-12-29, 5 of 6 benchmark runs).
/// Blocked: Node reads a child through a named pipe, and Windows gives such a
/// pipe to its owner, the admins and SYSTEM alone, whatever the token's own
/// default says. None of them can be a restricting SID without letting the
/// sandbox write wherever they may.
#[tokio::test]
#[ignore = "blocked: a sandboxed program can't write to a Node pipe"]
async fn node_starts_children_and_reads_what_they_say() {
    if !installed("node --version") {
        return eprintln!("skipped: Node is not installed");
    }
    let f = fixture();
    let test = "require('node:test')('tiny', () => {});\n";
    let probe = "const { spawnSync } = require('child_process');\n\
        for (const stdio of ['ignore', 'inherit', 'pipe', ['ignore', 'pipe', 'inherit']]) {\n\
        const r = spawnSync(process.execPath, ['-e', 'console.log(1)'], { stdio });\n\
        console.log(JSON.stringify(stdio), r.status, r.error?.message ?? 'fine');\n}\n";
    write(
        &f.roots.workspace,
        &[(r"test\tiny.test.js", test), ("probe.js", probe)],
    );
    let probed = timed(&f, "node probe.js").await;
    println!("{}{}", text(&probed.stdout), text(&probed.stderr));
    let out = timed(&f, "node --test").await;
    assert_eq!(out.code, Some(0), "{}", text(&out.stdout));
    assert!(text(&out.stdout).contains("pass 1"), "{out:?}");
}

#[tokio::test]
async fn pytest_runs_a_passing_test() {
    if !installed("python -m pytest --version") {
        return eprintln!("skipped: pytest is not installed for python");
    }
    let f = fixture();
    let test = "def test_tiny():\n    assert 1 + 1 == 2\n";
    write(&f.roots.workspace, &[("test_tiny.py", test)]);
    let out = timed(&f, "python -m pytest -q test_tiny.py").await;
    assert_eq!(
        out.code,
        Some(0),
        "{}{}",
        text(&out.stdout),
        text(&out.stderr)
    );
    assert!(text(&out.stdout).contains("1 passed"), "{out:?}");
}

/// Git for Windows' `usr\bin`, found from `git` on the host's `PATH`.
fn git_usr_bin() -> Option<PathBuf> {
    let out = std::process::Command::new("where")
        .arg("git")
        .output()
        .ok()?;
    let git = PathBuf::from(text(&out.stdout).lines().next()?.trim());
    let bin = git.parent()?.parent()?.join(r"usr\bin");
    bin.join("sh.exe").exists().then_some(bin)
}

/// A stated limit (measured 2026-12-16): Git for Windows' `sh` and `bash`
/// can't start in the sandbox while any msys program of the owner's runs.
/// The msys runtime keeps one machine-wide object directory,
/// `\BaseNamedObjects\msys-2.0S5-<install key>`; the owner's programs made
/// it at Medium integrity, so a Low sandbox may look in it but not create in
/// it. Letting it (a Low label there) would let every sandbox plant the
/// shared memory the owner's msys programs read, so it stays refused.
#[tokio::test]
async fn git_bash_cannot_join_the_owners_msys_namespace() {
    let Some(bin) = git_usr_bin() else {
        return eprintln!("skipped: Git for Windows is not installed");
    };
    // The owner's msys program holds the namespace until its stdin closes.
    let mut owner = std::process::Command::new(bin.join("sh.exe"))
        .args(["-c", "echo up; read x"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut up = String::new();
    BufReader::new(owner.stdout.take().unwrap())
        .read_line(&mut up)
        .unwrap();
    assert_eq!(up.trim(), "up", "the owner's sh didn't start");
    let f = fixture();
    let line = format!(r#"set "PATH={};%PATH%" && sh -c "echo ok""#, bin.display());
    let out = timed(&f, &line).await;
    drop(owner.stdin.take());
    owner.wait().unwrap();
    let said = text(&out.stderr);
    assert_ne!(out.code, Some(0), "{said}");
    assert!(
        said.contains(r"NtCreateDirectoryObject(\BaseNamedObjects\msys-"),
        "{said}"
    );
}

// Separate compiler access, project resolution and Cargo execution. Keep
// these probes offline and inside the same native sandbox and tool cache.
async fn diagnose_build(f: &Fixture) {
    let sb = sandbox(f, host_env());
    for line in [
        "cargo locate-project --offline",
        "rustc --edition=2021 --emit=metadata src\\main.rs",
        "cargo check --offline -j 1 -v",
        "cargo build --offline -j 1 -v",
    ] {
        let out = run(&sb, f, line).await;
        eprintln!("{line} => {:?}", out.code);
        if out.code != Some(0) {
            eprintln!(
                "{}",
                text(&out.stderr).chars().take(900).collect::<String>()
            );
        }
    }
}
