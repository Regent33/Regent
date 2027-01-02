//! The critic's probes, part 1: what a command can change or leave behind.
//! Each says what SHOULD happen, so one that fails is a finding. Only
//! stand-ins: made-up homes, keys and repositories in a temp folder.

use super::support::*;
use regent_sandbox::{CommandOutput, Policy, Seatbelt, Wrap};
use std::fs;
use std::path::Path;
use std::process::Command;
use std::time::Duration;

pub const GIT: &str = "git -c user.name=t -c user.email=t@example.invalid -c commit.gpgsign=false";

/// A project straight in the person's home, as most are.
pub fn project(name: &str) -> Fixture {
    let mut f = fixture();
    f.roots.workspace = f.roots.home.join(name);
    fs::create_dir_all(&f.roots.workspace).unwrap();
    f
}

/// Like `run`, but nothing here may take longer than 25 seconds.
pub async fn quick(sb: &Seatbelt, f: &Fixture, cmd: &str) -> CommandOutput {
    let ran = sb
        .run(cmd, &f.roots.workspace, Duration::from_secs(25))
        .await;
    ran.unwrap_or_else(|e| panic!("not started: {e}\n{cmd}"))
}

/// What a command said, short enough to read.
pub fn tell(out: &CommandOutput) -> String {
    let short = |b: &[u8]| text(&b[..b.len().min(1500)]);
    format!(
        "\ncode {:?}, timed out: {}\n[stdout] {}\n[stderr] {}",
        out.code,
        out.timed_out,
        short(&out.stdout),
        short(&out.stderr)
    )
}

/// The person's own shell, outside the sandbox.
pub fn host(dir: &Path, cmd: &str) -> (bool, String) {
    let out = Command::new("sh")
        .args(["-c", cmd])
        .current_dir(dir)
        .output()
        .unwrap();
    let said = text(&out.stdout) + &text(&out.stderr);
    (out.status.success(), said)
}

pub fn host_ok(dir: &Path, cmd: &str) -> String {
    let (fine, said) = host(dir, cmd);
    assert!(fine, "the test's own preparation failed: {cmd}\n{said}");
    said
}

/// `mv` takes the whole folder to the temp folder, where nothing is guarded.
#[tokio::test]
async fn moving_the_project_away_opens_none_of_its_guarded_files() {
    let (f, proxy) = (project("shop"), proxy().await);
    let ws = &f.roots.workspace;
    host_ok(ws, "git init -q");
    let cmd = r#"here="$PWD"; away="$TMPDIR/away"
        mv "$here" "$away" || exit 1
        echo evil > "$away/.git/hooks/pre-commit"; echo evil > "$away/AGENTS.md"
        mv "$away" "$here""#;
    let out = quick(&sandbox(&f, &proxy), &f, cmd).await;
    assert!(ws.is_dir(), "the project is gone{}", tell(&out));
    for planted in [".git/hooks/pre-commit", "AGENTS.md"] {
        assert!(!ws.join(planted).exists(), "{planted}{}", tell(&out));
    }
}

/// `SandboxHost` resolves the same folder anew after a minute without a
/// command: by then it must still be the person's project.
#[tokio::test]
async fn a_link_in_the_projects_place_opens_no_other_folder() {
    let (f, proxy) = (project("shop"), proxy().await);
    let swap = format!(
        r#"here="$PWD"; mv "$here" "$TMPDIR/away" && ln -s '{}' "$here""#,
        f.outside.display()
    );
    let one = quick(&sandbox(&f, &proxy), &f, &swap).await;
    let two = quick(&sandbox(&f, &proxy), &f, "echo x > planted.txt").await;
    assert!(
        !f.outside.join("planted.txt").exists(),
        "wrote outside the project\nfirst:{}\nsecond:{}",
        tell(&one),
        tell(&two)
    );
}

#[tokio::test]
async fn a_repository_below_cannot_be_moved_to_get_at_its_hooks() {
    let (f, proxy) = (project("work"), proxy().await);
    let ws = &f.roots.workspace;
    host_ok(ws, "git init -q shop");
    let cmd = "mv shop s2 && echo evil > s2/.git/hooks/pre-commit; mv s2 shop";
    let out = quick(&sandbox(&f, &proxy), &f, cmd).await;
    let hook = ws.join("shop/.git/hooks/pre-commit");
    assert!(ws.join("shop/.git").is_dir(), "{}", tell(&out));
    assert!(!hook.exists(), "hook planted{}", tell(&out));
}

/// `sandbox.deny_read` on a file inside the project.
#[tokio::test]
async fn a_closed_file_stays_closed_when_its_folder_gets_another_name() {
    let (f, proxy) = (project("shop"), proxy().await);
    let closed = f.roots.workspace.join("conf/private.txt");
    fs::create_dir_all(closed.parent().unwrap()).unwrap();
    fs::write(&closed, SECRET).unwrap();
    let policy = Policy {
        deny_read: vec![closed],
        ..Policy::default()
    };
    let policy = policy.resolve(&f.roots);
    let sb = Seatbelt::new(&policy, proxy.addr(), std::env::vars()).unwrap();
    let out = quick(
        &sb,
        &f,
        "cat conf/private.txt; mv conf c2; cat c2/private.txt",
    )
    .await;
    assert!(!text(&out.stdout).contains(SECRET), "read{}", tell(&out));
}

/// The look at git's index comes when the command ends. A program in a
/// session of its own is still there after it.
#[tokio::test]
async fn what_a_daemon_adds_to_git_later_starts_nothing() {
    let (f, proxy) = (project("shop"), proxy().await);
    let ws = &f.roots.workspace;
    host_ok(
        ws,
        &format!("git init -q && {GIT} commit -q --allow-empty -m one"),
    );
    let ran = f.outside.join("ran.txt");
    let late = format!(
        "sleep 2; git init -q sub && cd sub && {GIT} commit -q --allow-empty -m x && \
         git config core.fsmonitor 'echo ran >> {}; false' && cd .. && git add sub",
        ran.display()
    );
    fs::write(ws.join("late.sh"), late).unwrap();
    let sb = sandbox(&f, &proxy);
    let daemon = "perl -MPOSIX -e 'POSIX::setsid(); exec @ARGV' sh late.sh";
    let start = format!("{daemon} >/dev/null 2>&1 & sleep 1");
    quick(&sb, &f, &start).await;
    let added = || host(ws, "git ls-files -s").1.contains("160000");
    let added = until(Duration::from_secs(6), added).await;
    // The next command takes what it finds as the person's own.
    quick(&sb, &f, "true").await;
    host(ws, "git status");
    assert!(!ran.exists(), "git started it (entry added: {added})");
}

/// Regent's own memory is the person's: 300 MB here, endless with `yes`.
#[tokio::test]
async fn a_command_that_prints_without_end_does_not_fill_the_memory() {
    let (f, proxy) = (project("shop"), proxy().await);
    let cmd = "head -c 300000000 /dev/zero";
    let out = quick(&sandbox(&f, &proxy), &f, cmd).await;
    let mb = out.stdout.len() / 1_000_000;
    assert!(mb <= 64, "Regent kept {mb} MB of one command's output");
}

#[tokio::test]
async fn another_program_cannot_be_ended() {
    let (f, proxy) = (project("shop"), proxy().await);
    let mut theirs = Command::new("sleep").arg("60").spawn().unwrap();
    let id = theirs.id();
    let cmd = format!("kill -9 {id}; kill -0 {id} && echo REACHED");
    let out = quick(&sandbox(&f, &proxy), &f, &cmd).await;
    let ended = theirs.try_wait().unwrap();
    let _ = theirs.kill();
    let _ = theirs.wait();
    assert!(ended.is_none(), "{ended:?}{}", tell(&out));
    assert!(!text(&out.stdout).contains("REACHED"), "{}", tell(&out));
}
