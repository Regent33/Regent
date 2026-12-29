use crate::domain::contracts::{TerminalBackend, ToolExecutor};
use crate::domain::entities::ToolContext;
use crate::domain::guard::detect_dangerous_command;
use crate::infra::backends::LocalBackend;
use crate::infra::files::under;
use async_trait::async_trait;
use regent_kernel::{RegentError, ToolDefinition, tool_error_json};
use serde_json::{Value, json};
use std::sync::{Arc, Mutex};
use std::time::Duration;

mod asked;
mod hints;
mod own_cli;
mod script;
use asked::wanted_by_a_page;
pub use asked::{
    files_deleted, jobs_run_programs, let_jobs_run_programs, may_start, program_waits,
};
use own_cli::{invokes_regent_cli, is_deacon_free_regent_command, unlocks_the_keys};

const DEFAULT_TIMEOUT_SECS: u64 = 60;
const MAX_TIMEOUT_SECS: u64 = 600;
const MAX_STREAM_CHARS: usize = 24_000;

#[cfg(windows)]
const SHELL: &str = " in cmd.exe (dir, type, findstr; a script: python - <<'PY')";
#[cfg(not(windows))]
const SHELL: &str = "";

// How to launch a desktop app / open a file or URL, per OS — surfaced in the
// tool description so the agent knows it *can* open things on the machine.
#[cfg(windows)]
const LAUNCH_HINT: &str = "`start <app>` — e.g. `start chrome`, `start notepad`, or `start \"\" \"<path>\"` for a file/URL";
#[cfg(target_os = "macos")]
const LAUNCH_HINT: &str = "`open <app/file/url>` — e.g. `open -a Safari` or `open ~/file.pdf`";
#[cfg(all(not(windows), not(target_os = "macos")))]
const LAUNCH_HINT: &str = "`xdg-open <file/url>` (or run the app's binary directly)";

#[must_use]
pub fn definition() -> ToolDefinition {
    ToolDefinition {
        name: "terminal".into(),
        description: format!(
            "Run a shell command{SHELL}. Returns exit code, stdout and stderr. To open a desktop app, file, or \
             URL on this machine, use the OS launcher: {LAUNCH_HINT}."
        ),
        parameters: json!({
            "type": "object",
            "properties": {
                "command": {"type": "string", "description": "The command to run."},
                "cwd": {"type": "string", "description": "Working directory (default: the session's)."},
                "timeout_secs": {"type": "integer", "description": "Kill after N seconds (default 60, max 600)."}
            },
            "required": ["command"]
        }),
        toolset: "terminal".into(),
    }
}

/// The terminal tool: guard + approval + truncation live here; execution is
/// the backend's job (local by default; docker/ssh via `backends`).
pub struct TerminalTool {
    backend: Arc<dyn TerminalBackend>,
    /// What the model was last told about the sandbox.
    told: Mutex<String>,
}

impl Default for TerminalTool {
    fn default() -> Self {
        Self::with_backend(Arc::new(LocalBackend))
    }
}

impl TerminalTool {
    #[must_use]
    pub fn with_backend(backend: Arc<dyn TerminalBackend>) -> Self {
        let told = Mutex::default();
        Self { backend, told }
    }
}

#[async_trait]
impl ToolExecutor for TerminalTool {
    async fn execute(&self, args: Value, ctx: &ToolContext) -> Result<String, RegentError> {
        let Some(command) = args.get("command").and_then(Value::as_str) else {
            return Ok(tool_error_json("missing required parameter: command"));
        };
        // The jail gap (flagged 2026-07-13): `resolve` jails paths, but a
        // SHELL COMMAND is not a path — `type C:\...\.env` or `cd .. &&`
        // reads anywhere regardless of cwd. So a session whose input came from
        // OUTSIDE the user (platform/webhook turns, REGENT_SANDBOX) gets no
        // LOCAL shell; an isolated backend (docker/ssh) is the sanctioned way
        // to give it a terminal — the container IS its jail.
        //
        // This keys off `is_untrusted()`, NOT `is_sandboxed()`. Every session
        // is path-jailed since `64aad1f`, and reading the jail as "untrusted"
        // banned the shell everywhere for a day (see docs/adr/ADR-042).
        if ctx.is_untrusted() && self.backend.describe() == "local" {
            return Ok(tool_error_json(
                "terminal is unavailable in this externally-triggered session: \
                 the turn came from outside the user, and local shell commands \
                 can reach outside the filesystem jail. Use the file/document \
                 tools (they respect the jail), configure an isolated terminal \
                 backend (REGENT_TERMINAL_BACKEND=docker), or ask the user to \
                 run the command on their machine.",
            ));
        }
        if invokes_regent_cli(command) && !is_deacon_free_regent_command(command) {
            // The agent IS the running deacon. Spawning the `regent` CLI here boots
            // a SECOND deacon that deadlocks on the shared SQLite store — the
            // "terminal hit a snag" the user saw. Return guidance instead of hanging.
            return Ok(tool_error_json(
                "You ARE the running Regent deacon — running the `regent` CLI from \
                 your terminal would spawn a second deacon that deadlocks on the \
                 shared database (that is the 'snag'). Do the task with your own \
                 tools instead (manage_keys, update_persona, kanban, memory, skills, \
                 files, web), or tell the user the exact `regent <command>` (or \
                 in-chat `/<command>`) to run themselves.",
            ));
        }
        // Not even with an approval: the owner types this one themselves.
        if unlocks_the_keys(command) {
            return Ok(tool_error_json(
                "Only the owner unlocks Regent's keys: tell them to run \
                 `regent keys unlock` in their own terminal.",
            ));
        }
        let named = args.get("cwd").and_then(Value::as_str);
        let here = named.and_then(|cwd| ctx.resolve(cwd).ok());
        let here = here.unwrap_or_else(|| ctx.cwd.clone());
        let reason =
            detect_dangerous_command(command).or_else(|| wanted_by_a_page(command, &here, ctx));
        if reason.is_none()
            && let Err(why) = may_start(self.backend.as_ref(), command, ctx).await
        {
            return Ok(tool_error_json(why));
        }
        if let Some(reason) = reason {
            let decision = ctx.ask_final("terminal", command, reason).await;
            if decision.denied() {
                let message = match decision.feedback() {
                    Some(feedback) => format!("command denied: {feedback}"),
                    None => format!("command denied by approval policy ({reason})"),
                };
                return Ok(tool_error_json(message));
            }
        }
        let cwd = match args.get("cwd").and_then(Value::as_str) {
            Some(p) => match ctx.resolve(p) {
                Ok(resolved) => resolved,
                Err(error) => return Ok(tool_error_json(error.to_string())),
            },
            None => ctx.cwd.clone(),
        };
        let timeout_secs = args
            .get("timeout_secs")
            .and_then(Value::as_u64)
            .unwrap_or(DEFAULT_TIMEOUT_SECS)
            .min(MAX_TIMEOUT_SECS);

        let on_one_line = match cfg!(windows)
            .then(|| script::on_one_line(command))
            .flatten()
        {
            Some(Err(why)) => return Ok(tool_error_json(why)),
            Some(Ok(line)) => Some(line),
            None => None,
        };
        let command = on_one_line.as_deref().unwrap_or(command);
        let started = std::time::Instant::now();
        let timeout = Duration::from_secs(timeout_secs);
        match self.backend.run_for(command, &cwd, timeout, ctx).await {
            Err(error) => Ok(tool_error_json(error.to_string())),
            Ok(output) => {
                let mut result = json!({
                    "exit_code": output.exit_code,
                    "duration_ms": started.elapsed().as_millis() as u64,
                    "backend": self.backend.describe(),
                });
                if let Some(hint) = hints::hint(&output) {
                    result["hint"] = hint.into();
                }
                // The model must know it ran sandboxed and what that means: once,
                // and again when it changes. It was 215 tokens behind each `echo`.
                if let Some(note) = output.sandbox {
                    let mut told = self.told.lock().unwrap_or_else(|e| e.into_inner());
                    if !told.contains(&note) {
                        result["sandbox"] = note.clone().into();
                        *told = note;
                    }
                }
                let mut said = truncate_stream(&output.stdout);
                if !output.stderr.trim().is_empty() {
                    said.push_str(STDERR);
                    said.push_str(&truncate_stream(&output.stderr));
                }
                Ok(under(&result, &said))
            }
        }
    }
}

/// Between what a command said and what it complained about.
const STDERR: &str = "\n[stderr]\n";

/// Without what only a terminal understands: colours, and orders to it.
fn plain(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '\u{1b}' => match chars.next() {
                Some('[') => {
                    chars.find(|c| ('@'..='~').contains(c));
                }
                // A title or a link ends with a bell or another escape.
                Some(']') => {
                    chars.find(|c| matches!(c, '\u{7}' | '\u{1b}'));
                }
                _ => {}
            },
            '\n' | '\t' => out.push(c),
            '\r' if chars.peek() == Some(&'\n') => {}
            // A bar that is drawn over itself: each state is a line.
            '\r' => out.push('\n'),
            c if c.is_control() => {}
            c => out.push(c),
        }
    }
    out
}

fn truncate_stream(text: &str) -> String {
    let text = plain(text);
    if text.chars().count() <= MAX_STREAM_CHARS {
        return text;
    }
    let truncated: String = text.chars().take(MAX_STREAM_CHARS).collect();
    format!("{truncated}\n… [output truncated at {MAX_STREAM_CHARS} chars]")
}

#[cfg(test)]
#[path = "tests/terminal.rs"]
mod tests;

#[cfg(test)]
#[path = "tests/terminal_outside.rs"]
mod outside_tests;
