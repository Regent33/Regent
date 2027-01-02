//! A command outside the sandbox, and what it starts.

use super::*;

/// Whether what a shell had started is still at work after `KillTree` went.
async fn went_on(leave: bool) -> bool {
    let dir = tempfile::tempdir().unwrap();
    let late = dir.path().join("late");
    let mut shell = Command::new("/bin/sh");
    shell
        .args(["-c", "(sleep 1; echo > \"$0\") & wait"])
        .arg(&late);
    let child = shell.process_group(0).spawn().unwrap();
    sleep(Duration::from_millis(300)).await;
    let started = KillTree::of(&child);
    match leave {
        true => started.leave(),
        false => drop(started),
    }
    sleep(Duration::from_millis(1200)).await;
    late.exists()
}

#[tokio::test]
async fn what_a_stopped_command_had_started_ends_too() {
    let (stopped, left) = tokio::join!(went_on(false), went_on(true));
    assert!(!stopped, "it went on after the stop");
    assert!(left, "one that was let be was ended");
}
