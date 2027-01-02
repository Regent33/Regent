//! Regent killed without a goodbye: its commands end, and the next start clears
//! up after it, without touching a Regent that still lives.

use super::critic::*;
use super::support::*;
use regent_sandbox::infra::macos::sweep;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::Duration;

/// Not a test by itself: the Regent that the others kill. Its command has a
/// program in its group and one in a session of its own, and a folder that
/// nobody may write, as Go's module cache is.
#[tokio::test]
#[ignore = "started by the tests below"]
async fn stand_in_for_regent() {
    let Ok(mark) = std::env::var("CRITIC_MARK") else {
        return;
    };
    let (f, proxy) = (fixture(), proxy().await);
    let (near, far) = (looping(&mark), looping(&format!("{mark}-daemon")));
    let far = own_session(&far);
    let cmd = format!(
        "mkdir -p \"$TMPDIR/go/mod\"; echo x > \"$TMPDIR/go/mod/x\"; chmod -R a-w \"$TMPDIR/go\"
         {far} >/dev/null 2>&1 & {near}"
    );
    quick(&sandbox(&f, &proxy), &f, &cmd).await;
}

/// The stand-in, with its command at work, and its fixture's folder in `dir`.
async fn begin(dir: &Path, mark: &str) -> (Child, PathBuf) {
    let (_, here) = module_path!().split_once("::").unwrap();
    let regent = Command::new(std::env::current_exe().unwrap())
        .args([
            &format!("{here}::stand_in_for_regent"),
            "--exact",
            "--ignored",
        ])
        .env("CRITIC_MARK", mark)
        .env("TMPDIR", dir)
        .stdout(Stdio::null())
        .spawn()
        .unwrap();
    let daemon = format!("{mark}-daemon");
    let began = || alive(&daemon) > 0 && alive(mark) > alive(&daemon);
    assert!(
        until(Duration::from_secs(15), began).await,
        "the command never started"
    );
    let fixture = fs::read_dir(dir).unwrap().flatten().map(|e| e.path());
    let fixture = fixture.into_iter().find(|p| p.join("home").is_dir());
    (regent, fixture.expect("no fixture"))
}

fn kill(regent: &mut Child) {
    regent.kill().unwrap(); // SIGKILL
    regent.wait().unwrap();
}

#[tokio::test]
async fn a_killed_regent_leaves_no_program_running() {
    let (dir, mark) = (tempfile::tempdir().unwrap(), mark("killed"));
    let (mut regent, fixture) = begin(dir.path(), &mark).await;
    let (home, temp) = (fixture.join("home/.regent"), fixture.join("turn"));
    assert_eq!(sweep(&home), 0, "a living Regent's sandbox was swept");
    let daemon = format!("{mark}-daemon");
    assert!(alive(&daemon) > 0 && temp.join("go").is_dir());
    kill(&mut regent);
    // Without anybody's help: its command's group.
    let gone = || alive(&mark) == alive(&daemon);
    let gone = until(Duration::from_secs(3), gone).await;
    // At the next start: the daemon, and the temp folder.
    let swept = sweep(&home);
    let left = alive(&mark);
    host(dir.path(), &format!("pkill -9 -f {mark}"));
    assert!(gone, "the command runs on without Regent");
    assert_eq!((swept, left), (1, 0), "swept, and programs left");
    assert!(!temp.exists(), "the temp folder is still there");
    assert_eq!(sweep(&home), 0);
}

#[tokio::test]
async fn another_programs_sandbox_is_never_taken_for_ones_own() {
    let (dir, mark) = (tempfile::tempdir().unwrap(), mark("theirs"));
    // One that may look up every service, one that may look up none.
    let mut theirs: Vec<Child> = ["(allow default)", "(allow default)(deny mach-lookup)"]
        .map(|rules| {
            let cmd = format!("exec {}", looping(&mark));
            let profile = format!("(version 1){rules}");
            let args = ["-p", &profile, "/bin/sh", "-c", &cmd];
            Command::new("/usr/bin/sandbox-exec")
                .args(args)
                .spawn()
                .unwrap()
        })
        .into();
    let both = until(Duration::from_secs(5), || alive(&mark) >= 2).await;
    let (f, proxy) = (fixture(), proxy().await);
    quick(&sandbox(&f, &proxy), &f, "true").await;
    let ended: Vec<_> = theirs.iter_mut().map(|t| t.try_wait().unwrap()).collect();
    host(dir.path(), &format!("pkill -9 -f {mark}"));
    for mut child in theirs {
        let _ = child.wait();
    }
    assert!(both, "they never started");
    assert!(ended.iter().all(Option::is_none), "{ended:?}");
}
