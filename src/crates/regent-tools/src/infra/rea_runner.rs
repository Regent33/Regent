//! The commands `setup_rea` runs, behind a trait so tests never touch npm.

use async_trait::async_trait;
use regent_kernel::helper::{find, helper};
use std::process::Stdio;
use std::time::Duration;

/// What a finished command said.
pub struct Output {
    pub success: bool,
    pub stdout: String,
    pub stderr: String,
}

/// Runs the commands this tool needs. The real one spawns processes; tests
/// script the answers.
#[async_trait]
pub trait CommandRunner: Send + Sync {
    fn on_path(&self, program: &str) -> bool;
    async fn run(
        &self,
        program: &str,
        args: &[String],
        timeout: Duration,
    ) -> Result<Output, String>;
}

pub struct SystemRunner;

#[async_trait]
impl CommandRunner for SystemRunner {
    fn on_path(&self, program: &str) -> bool {
        find(program).is_some()
    }

    async fn run(
        &self,
        program: &str,
        args: &[String],
        timeout: Duration,
    ) -> Result<Output, String> {
        let mut command = tokio::process::Command::from(helper(program));
        command
            .args(args)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .kill_on_drop(true);
        let child = command
            .spawn()
            .map_err(|e| format!("could not start {program}: {e}"))?;
        // Dropped on timeout, and `kill_on_drop` ends the process with it.
        let done = tokio::time::timeout(timeout, child.wait_with_output())
            .await
            .map_err(|_| format!("{program} timed out after {}s", timeout.as_secs()))?
            .map_err(|e| format!("{program} failed: {e}"))?;
        Ok(Output {
            success: done.status.success(),
            stdout: String::from_utf8_lossy(&done.stdout).into_owned(),
            stderr: String::from_utf8_lossy(&done.stderr).into_owned(),
        })
    }
}
