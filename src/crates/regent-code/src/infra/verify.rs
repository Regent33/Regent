//! Runs the repo's detected verify lane and reads its result. Detection +
//! result-parsing are the pure `domain` functions; this file only does the I/O
//! (list the root, run the command in the session's terminal).

use super::project_tool;
use crate::application::Verifier;
use crate::domain::{VerifyOutcome, detect_build_tool, parse_verify};
use async_trait::async_trait;
use regent_kernel::RegentError;
use regent_tools::{TerminalBackend, ToolContext};
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

/// A whole test suite, built from cold.
const LIMIT: Duration = Duration::from_secs(30 * 60);

/// Runs the verify command detected from the workspace root's manifests, in
/// the terminal of the session whose work it checks.
pub struct VerifyRunner {
    terminal: Arc<dyn TerminalBackend>,
    ctx: ToolContext,
}

impl VerifyRunner {
    #[must_use]
    pub fn new(terminal: Arc<dyn TerminalBackend>, ctx: ToolContext) -> Self {
        Self { terminal, ctx }
    }
}

fn verify_err(message: impl Into<String>) -> RegentError {
    RegentError::Tool {
        tool: "verify".into(),
        message: message.into(),
    }
}

/// Immediate entry names of `dir` (non-recursive) — what `detect_build_tool`
/// matches manifests against.
fn root_entry_names(dir: &Path) -> Result<Vec<String>, RegentError> {
    let mut names = Vec::new();
    for entry in std::fs::read_dir(dir).map_err(|e| verify_err(e.to_string()))? {
        let entry = entry.map_err(|e| verify_err(e.to_string()))?;
        if let Some(name) = entry.file_name().to_str() {
            names.push(name.to_owned());
        }
    }
    Ok(names)
}

#[async_trait]
impl Verifier for VerifyRunner {
    /// `Err`: there is a lane and it could not be run here. That is no verdict
    /// on the work, so a caller never reverts for it.
    async fn verify(&self, workspace: &Path) -> Result<Option<VerifyOutcome>, RegentError> {
        let Some(tool) = detect_build_tool(&root_entry_names(workspace)?) else {
            return Ok(None);
        };
        let (program, args) = tool.verify_command().split_first().expect("a program");
        let output = project_tool::run(
            self.terminal.as_ref(),
            &self.ctx,
            (*program, &args.join(" ")),
            workspace,
            LIMIT,
        )
        .await?;

        let mut outcome = parse_verify(output.exit_code, &output.stdout, &output.stderr);
        if !outcome.passed && output.sandbox.is_some() {
            outcome.summary += " (the tests ran in Regent's sandbox)";
        }
        tracing::info!(
            tool = ?tool,
            passed = outcome.passed,
            "verify lane complete"
        );
        Ok(Some(outcome))
    }
}
