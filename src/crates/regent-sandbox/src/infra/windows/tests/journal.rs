//! The grant journal's lock (sandbox critic r2 I4): a file lock whose wait
//! is bounded, released by Windows when its holder dies.

use super::*;
use crate::infra::windows::lockfile;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

const SHORT: Duration = Duration::from_millis(300);

fn lock_file(home: &Path) -> PathBuf {
    home.join("sandbox").join("grants.lock")
}

/// Whether another locker of the journal gives up with a timeout, quickly.
fn times_out(home: &Path) -> bool {
    let started = Instant::now();
    let err = lockfile::lock(&lock_file(home), SHORT).err();
    assert!(started.elapsed() < Duration::from_secs(5), "it blocked");
    err.is_some_and(|e| e.kind() == io::ErrorKind::TimedOut)
}

/// Sandbox critic r2 M7: a workspace's seed is drawn once and kept, and no
/// two workspaces share one, even when a draw repeats.
#[test]
fn a_seed_is_kept_per_workspace_and_never_shared() {
    let mut j = Journal::default();
    let mut draws = [[1, 1, 1], [1, 1, 1], [2, 2, 2]].into_iter();
    let a = j.seed(Path::new(r"C:\w\a"), || draws.next().unwrap());
    assert_eq!(a, [1, 1, 1]);
    let again = j.seed(Path::new(r"c:\W\A"), || unreachable!("redrawn"));
    assert_eq!(again, a, "kept, without case");
    let b = j.seed(Path::new(r"C:\w\b"), || draws.next().unwrap());
    assert_eq!(b, [2, 2, 2], "a repeated draw is drawn again");
}

/// A record giving two workspaces one seed (written by hand, or a bug): the
/// workspace being built gets a new seed and the other keeps its own.
#[test]
fn a_forced_collision_gives_the_workspace_being_built_a_new_seed() {
    let mut j = Journal::default();
    for w in ["a", "b"] {
        j.seeds.push(Seed {
            workspace: PathBuf::from(w),
            seed: [7, 7, 7],
        });
    }
    assert_eq!(j.seed(Path::new("b"), || [8, 8, 8]), [8, 8, 8]);
    assert_eq!(
        j.seed(Path::new("a"), || unreachable!("redrawn")),
        [7, 7, 7]
    );
    assert_eq!(j.seeds.len(), 2, "{:?}", j.seeds);
}

#[test]
fn a_seed_is_kept_in_the_journal_across_processes() {
    let home = tempfile::tempdir().unwrap();
    let a = workspace_seed(home.path(), Path::new(r"C:\w\a")).unwrap();
    let b = workspace_seed(home.path(), Path::new(r"C:\w\b")).unwrap();
    assert_ne!(a, b);
    assert_eq!(
        workspace_seed(home.path(), Path::new(r"C:\w\a")).unwrap(),
        a
    );
}

#[test]
fn a_held_journal_makes_the_next_locker_time_out() {
    let home = tempfile::tempdir().unwrap();
    let held = lock(home.path()).unwrap();
    assert!(times_out(home.path()), "a second locker got the journal");
    drop(held);
    assert!(!times_out(home.path()), "the lock outlived its holder");
}

/// Started in a child process by the test below: holds the journal of the
/// home in `RC_JOURNAL_HOME` until it is killed.
#[test]
#[ignore = "a helper the crash test starts in a child process"]
fn holder() {
    let Ok(home) = std::env::var("RC_JOURNAL_HOME") else {
        return;
    };
    let _held = lock(Path::new(&home)).unwrap();
    std::fs::write(Path::new(&home).join("ready"), "1").unwrap();
    std::thread::sleep(Duration::from_secs(60));
}

#[test]
fn a_killed_holders_lock_is_released() {
    let home = tempfile::tempdir().unwrap();
    let mut child = Command::new(std::env::current_exe().unwrap());
    child
        .args([
            "--exact",
            "infra::windows::journal::tests::holder",
            "--ignored",
        ])
        .env("RC_JOURNAL_HOME", home.path())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    let mut child = child.spawn().unwrap();
    let started = Instant::now();
    while !home.path().join("ready").exists() {
        assert!(started.elapsed() < Duration::from_secs(30), "no holder");
        std::thread::sleep(Duration::from_millis(20));
    }
    let held = times_out(home.path());
    child.kill().unwrap();
    child.wait().unwrap();
    assert!(
        held,
        "the holder in the other process didn't hold the journal"
    );
    assert!(!times_out(home.path()), "a dead holder's lock stayed");
}
