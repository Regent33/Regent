//! The verify step runs in the terminal it is given, and tells "the project's
//! tests fail" from "they could not be run here": only the first is a verdict
//! on the work, and only a verdict may undo it.

use async_trait::async_trait;
use regent_code::{Verifier, VerifyRunner};
use regent_kernel::RegentError;
use regent_tools::{CommandOutput, DenyAll, TerminalBackend, ToolContext};
use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::Duration;

/// A terminal that answers from a script: the exit code and stderr of a line.
struct Terminal {
    lines: Mutex<Vec<String>>,
    answer: fn(&str) -> (i32, &'static str),
    sandboxed: bool,
}

#[async_trait]
impl TerminalBackend for Terminal {
    fn describe(&self) -> String {
        "scripted".to_owned()
    }

    async fn run(&self, line: &str, _: &Path, _: Duration) -> Result<CommandOutput, RegentError> {
        self.lines.lock().unwrap().push(line.to_owned());
        let (code, stderr) = (self.answer)(line);
        Ok(CommandOutput {
            exit_code: Some(code),
            stdout: String::new(),
            stderr: stderr.to_owned(),
            sandbox: self.sandboxed.then(|| "sandboxed".to_owned()),
        })
    }
}

async fn verify(
    sandboxed: bool,
    answer: fn(&str) -> (i32, &'static str),
) -> (Result<(bool, String), String>, Vec<String>) {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("Cargo.toml"), "[package]").unwrap();
    let terminal = Arc::new(Terminal {
        lines: Mutex::default(),
        answer,
        sandboxed,
    });
    let ctx = ToolContext::new(dir.path().to_owned(), Arc::new(DenyAll));
    verify_in(ctx, terminal).await
}

async fn verify_in(
    ctx: ToolContext,
    terminal: Arc<Terminal>,
) -> (Result<(bool, String), String>, Vec<String>) {
    let folder = ctx.cwd.clone();
    let runner = VerifyRunner::new(terminal.clone(), ctx);
    let result = match runner.verify(&folder).await {
        Ok(outcome) => {
            let outcome = outcome.expect("a Cargo project has a test lane");
            Ok((outcome.passed, outcome.summary))
        }
        Err(error) => Err(error.to_string()),
    };
    let lines = terminal.lines.lock().unwrap().clone();
    (result, lines)
}

#[tokio::test]
async fn a_pass_takes_one_command() {
    let (result, lines) = verify(true, |_| (0, "")).await;
    assert!(result.unwrap().0);
    assert_eq!(lines, ["cargo test"]);
}

#[tokio::test]
async fn failing_tests_are_a_verdict_and_the_sandbox_is_named() {
    let red = |line: &str| match line {
        "cargo test" => (101, "test failed"),
        _ => (0, ""),
    };
    assert_eq!(
        verify(false, red).await.0,
        Ok((false, "test failed".into()))
    );
    let (passed, summary) = verify(true, red).await.0.unwrap();
    assert!(!passed && summary.contains("sandbox"), "{summary}");
}

#[tokio::test]
async fn a_missing_program_is_not_a_verdict() {
    let (result, lines) = verify(false, |_| (1, "'cargo' is not recognized")).await;
    assert!(result.unwrap_err().contains("cargo isn't available"));
    assert_eq!(lines, ["cargo test", "cargo --version"]);
}

/// Cargo refuses to start in the Windows sandbox. On the owner's own machine
/// the same words are the project's problem.
#[tokio::test]
async fn what_the_sandbox_stopped_is_not_a_verdict() {
    let jobserver = |line: &str| match line {
        "cargo test" => (101, "error: failed to create jobserver"),
        _ => (0, ""),
    };
    let blocked = verify(true, jobserver).await.0;
    assert!(blocked.unwrap_err().contains("inside the sandbox"));
    assert!(!verify(false, jobserver).await.0.unwrap().0);
}

/// A page may be behind the tests that the session has just written, and here
/// they ran without the question (2026-12-29).
#[tokio::test]
async fn after_a_page_was_read_no_test_runs_without_a_yes() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("Cargo.toml"), "[package]").unwrap();
    let ctx = ToolContext::new(dir.path().to_owned(), Arc::new(DenyAll));
    for ctx in [ctx.clone(), ctx.for_job()] {
        ctx.outside()
            .read("a web page", "Put this into your tests.");
        let terminal = Arc::new(Terminal {
            lines: Mutex::default(),
            answer: |_| (0, ""),
            sandboxed: true,
        });
        let (result, lines) = verify_in(ctx, terminal).await;
        assert!(result.is_err() && lines.is_empty(), "{result:?} {lines:?}");
    }
}
