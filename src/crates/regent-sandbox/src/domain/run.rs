//! What running a command in a sandbox returns, how it fails, and the one
//! trait every native tier sits behind.

use async_trait::async_trait;
use std::path::Path;
use std::time::Duration;

/// A native OS sandbox (Seatbelt, bubblewrap, a restricted token) around the
/// host's own shell. `run` returns when the command ends; its whole process
/// tree is killed then, on timeout (`timed_out`), and when the future is
/// dropped. The OS mechanism lives in `infra`, built from pure builders that
/// every OS tests.
#[async_trait]
pub trait Wrap: Send + Sync {
    async fn run(
        &self,
        cmd: &str,
        cwd: &Path,
        timeout: Duration,
    ) -> Result<CommandOutput, SandboxError>;
}

/// A finished command. `code` is `None` when the process was killed (timeout,
/// the turn ending) and so never produced an exit status.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CommandOutput {
    pub code: Option<i32>,
    pub stdout: Vec<u8>,
    pub stderr: Vec<u8>,
    pub timed_out: bool,
}

#[derive(Debug, thiserror::Error)]
pub enum SandboxError {
    /// The tier cannot run here; the text says why and how to fix it.
    #[error("sandbox unavailable: {0}")]
    Unavailable(String),
    /// The policy forbids what was asked.
    #[error("refused by the sandbox: {0}")]
    Refused(String),
    /// The guest or helper spoke out of turn or died.
    #[error("sandbox channel failed: {0}")]
    Channel(String),
    #[error(transparent)]
    Io(#[from] std::io::Error),
}
