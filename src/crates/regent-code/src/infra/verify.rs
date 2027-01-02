//! Runs the project's own tests and reads their result. Which they are and what
//! they say is pure (`domain`); this file only does the I/O (list the folders,
//! run the command in the session's terminal).

use super::project_tool;
use crate::application::Verifier;
use crate::domain::{BuildTool, Lane, VerifyOutcome, lane_for, parse_verify};
use async_trait::async_trait;
use regent_kernel::RegentError;
use regent_tools::{TerminalBackend, ToolContext};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

/// How pytest ends when it found no test to run.
const NO_TESTS: i32 = 5;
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

/// So many parts of a project are checked, when its top folder has no check.
const PARTS: usize = 4;
/// Folders that hold no part of the project's own.
const NOT_OURS: [&str; 7] = [
    "node_modules",
    "target",
    "vendor",
    "dist",
    "build",
    "venv",
    "out",
];

/// The names in `dir`, and the folders among them.
fn entries(dir: &Path) -> std::io::Result<(Vec<String>, Vec<PathBuf>)> {
    let (mut names, mut folders) = (Vec::new(), Vec::new());
    for entry in std::fs::read_dir(dir)? {
        let entry = entry?;
        let Ok(name) = entry.file_name().into_string() else {
            continue;
        };
        let ours = !name.starts_with('.') && !NOT_OURS.contains(&name.as_str());
        if ours && entry.file_type().is_ok_and(|kind| kind.is_dir()) {
            folders.push(entry.path());
        }
        names.push(name);
    }
    folders.sort();
    Ok((names, folders))
}

/// Where and how the project in `root` is checked: in its top folder, else in the
/// parts up to two folders below it (`web/` beside `api/`).
fn lanes_in(root: &Path) -> std::io::Result<Vec<(PathBuf, Lane)>> {
    let mut level = vec![root.to_path_buf()];
    for _ in 0..3 {
        let (mut found, mut below) = (Vec::new(), Vec::new());
        for dir in level {
            let (names, folders) = match entries(&dir) {
                Err(e) if dir == root => return Err(e),
                read => read.unwrap_or_default(),
            };
            let read = |name: &str| std::fs::read_to_string(dir.join(name)).unwrap_or_default();
            match lane_for(&names, &read) {
                Some(lane) => found.push((dir, lane)),
                None => below.extend(folders),
            }
        }
        if !found.is_empty() {
            found.truncate(PARTS);
            return Ok(found);
        }
        level = below;
    }
    Ok(Vec::new())
}

impl VerifyRunner {
    /// `None`: it ran, and there was no test in it.
    async fn check(&self, dir: &Path, lane: &Lane) -> Result<Option<VerifyOutcome>, RegentError> {
        let command = (lane.program.as_str(), lane.args.as_str());
        let run = project_tool::run(self.terminal.as_ref(), &self.ctx, command, dir, LIMIT);
        let output = run.await?;
        if lane.tool == BuildTool::Pytest && output.exit_code == Some(NO_TESTS) {
            return Ok(None);
        }
        let mut outcome = parse_verify(output.exit_code, &output.stdout, &output.stderr);
        if !outcome.passed && output.sandbox.is_some() {
            outcome.summary += " (the tests ran in Regent's sandbox)";
        }
        tracing::info!(tool = ?lane.tool, passed = outcome.passed, "verify lane complete");
        Ok(Some(outcome))
    }
}

#[async_trait]
impl Verifier for VerifyRunner {
    /// `Err`: there is a lane and it could not be run here. That is no verdict
    /// on the work, so a caller never reverts for it. Of several parts the first
    /// red one is the verdict; one that couldn't be checked is named.
    async fn verify(&self, workspace: &Path) -> Result<Option<VerifyOutcome>, RegentError> {
        let lanes = lanes_in(workspace).map_err(|e| verify_err(e.to_string()))?;
        let several = lanes.len() > 1;
        let (mut said, mut green, mut unchecked) = (Vec::new(), false, None);
        for (dir, lane) in &lanes {
            let part = dir.strip_prefix(workspace).unwrap_or(dir).display();
            let named = |words: &str| match several {
                true => format!("{part}: {words}"),
                false => words.to_owned(),
            };
            match self.check(dir, lane).await {
                Ok(Some(mut outcome)) => {
                    outcome.summary = named(&outcome.summary);
                    if !outcome.passed {
                        return Ok(Some(outcome));
                    }
                    green = true;
                    said.push(outcome.summary);
                }
                Ok(None) => {}
                Err(why) => {
                    unchecked = Some(why);
                    said.push(named("could not be checked here"));
                }
            }
        }
        match unchecked {
            Some(why) if !green => Err(why),
            _ if said.is_empty() => Ok(None),
            _ => Ok(Some(VerifyOutcome {
                passed: true,
                summary: said.join("; "),
                output: String::new(),
            })),
        }
    }
}
