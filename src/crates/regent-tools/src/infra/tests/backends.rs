//! Unit tests for `backends` (extracted for the file-size rule; same
//! module tree via #[path] — `use super::*` still sees the parent).

use super::*;

// Regression: a quoted Windows command must reach cmd.exe verbatim, not get
// mangled into backslashes by Rust's arg escaping (the `start "" "url"` →
// `\\` bug). cmd echoes the quotes literally; what matters is no stray `\`.
#[cfg(windows)]
#[tokio::test]
async fn windows_quoted_command_is_not_mangled() {
    let out = LocalBackend
        .run(
            "echo \"hello world\"",
            &std::env::temp_dir(),
            Duration::from_secs(30),
        )
        .await
        .unwrap();
    assert_eq!(out.exit_code, Some(0));
    assert!(out.stdout.contains("hello world"), "stdout: {}", out.stdout);
    assert!(
        !out.stdout.contains('\\'),
        "quotes mangled to backslashes: {}",
        out.stdout
    );
}

#[test]
fn docker_and_ssh_argv_shapes() {
    assert_eq!(
        build_docker_args("dev", Some("/work"), "echo hi"),
        [
            "docker", "exec", "-w", "/work", "dev", "sh", "-c", "echo hi"
        ]
    );
    assert_eq!(
        build_docker_args("dev", None, "ls"),
        ["docker", "exec", "dev", "sh", "-c", "ls"]
    );
    assert_eq!(
        build_ssh_args("me@box", "uptime"),
        ["ssh", "-o", "BatchMode=yes", "me@box", "uptime"]
    );
}

#[test]
fn backend_env_parsing() {
    assert_eq!(parse_backend("local").unwrap().describe(), "local");
    assert_eq!(
        parse_backend("docker:dev").unwrap().describe(),
        "docker:dev"
    );
    assert_eq!(
        parse_backend("docker:dev:/srv").unwrap().describe(),
        "docker:dev"
    );
    assert_eq!(
        parse_backend("ssh:me@box").unwrap().describe(),
        "ssh:me@box"
    );
    assert!(parse_backend("kubernetes:pod").is_err());
}

/// A command sees the environment, and none of the keys in it.
#[tokio::test]
async fn a_command_gets_no_keys() {
    // SAFETY: names no other test reads, never removed.
    unsafe {
        std::env::set_var("CHILD_ENV_FIXTURE_PLAIN", "visible");
        std::env::set_var("CHILD_ENV_FIXTURE_TOKEN", "a-key-of-regents");
    }
    let list = if cfg!(windows) {
        "set CHILD_ENV_FIXTURE_"
    } else {
        "env | grep CHILD_ENV_FIXTURE_"
    };
    let out = LocalBackend
        .run(list, &std::env::temp_dir(), Duration::from_secs(30))
        .await
        .unwrap();
    assert!(out.stdout.contains("visible"), "{}", out.stdout);
    assert!(!out.stdout.contains("a-key-of-regents"), "a key leaked");
}

/// Runs `command`, waits for it `patience` at most, and says whether what it
/// started was still at work two seconds later (`late.txt`).
async fn went_on(command: &str, patience: Duration) -> bool {
    let dir = tempfile::tempdir().unwrap();
    let run = LocalBackend.run(command, dir.path(), Duration::from_secs(30));
    let _ = tokio::time::timeout(patience, run).await;
    tokio::time::sleep(Duration::from_secs(4)).await;
    dir.path().join("late.txt").exists()
}

/// Stop drops the command's future. The shell ended, and what it had started
/// (a build, a server) went on by itself.
#[tokio::test]
async fn stop_ends_what_the_command_started_too() {
    let command = match cfg!(windows) {
        true => "cmd /C \"ping -n 4 127.0.0.1 >nul & echo late> late.txt\"",
        false => "(sleep 3; echo late > late.txt) & wait",
    };
    assert!(!went_on(command, Duration::from_secs(1)).await);
}

/// One that ended by itself may leave an app or a server open: as asked.
#[tokio::test]
async fn what_a_finished_command_left_open_stays_open() {
    let command = match cfg!(windows) {
        true => "start \"\" /b cmd /C \"ping -n 3 127.0.0.1 >nul & echo late> late.txt\" >nul 2>&1",
        false => "(sleep 2; echo late > late.txt) > /dev/null 2>&1 &",
    };
    assert!(went_on(command, Duration::from_secs(20)).await);
}
