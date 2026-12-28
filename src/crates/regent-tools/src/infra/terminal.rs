use crate::domain::contracts::{TerminalBackend, ToolExecutor};
use crate::domain::entities::ToolContext;
use crate::domain::guard::detect_dangerous_command;
use crate::domain::guard_outside::{addresses, deletes_or_sends};
use crate::infra::backends::LocalBackend;
use async_trait::async_trait;
use regent_kernel::{RegentError, ToolDefinition, tool_error_json};
use serde_json::{Value, json};
use std::sync::Arc;
use std::time::Duration;

const DEFAULT_TIMEOUT_SECS: u64 = 60;
const MAX_TIMEOUT_SECS: u64 = 600;
const MAX_STREAM_CHARS: usize = 24_000;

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
            "Run a shell command and return its exit code, stdout, and stderr. Commands run in \
             the session working directory unless cwd is given. To open a desktop app, file, or \
             URL on this machine, use the OS launcher: {LAUNCH_HINT}."
        ),
        parameters: json!({
            "type": "object",
            "properties": {
                "command": {"type": "string", "description": "The command to run."},
                "cwd": {"type": "string", "description": "Working directory (optional)."},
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
}

impl Default for TerminalTool {
    fn default() -> Self {
        Self {
            backend: Arc::new(LocalBackend),
        }
    }
}

impl TerminalTool {
    #[must_use]
    pub fn with_backend(backend: Arc<dyn TerminalBackend>) -> Self {
        Self { backend }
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
        if let Some(reason) =
            detect_dangerous_command(command).or_else(|| wanted_by_a_page(command, ctx))
        {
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

        let started = std::time::Instant::now();
        let timeout = Duration::from_secs(timeout_secs);
        match self.backend.run_for(command, &cwd, timeout, ctx).await {
            Err(error) => Ok(tool_error_json(error.to_string())),
            Ok(output) => {
                let mut result = json!({
                    "exit_code": output.exit_code,
                    "stdout": truncate_stream(&output.stdout),
                    "stderr": truncate_stream(&output.stderr),
                    "duration_ms": started.elapsed().as_millis() as u64,
                    "backend": self.backend.describe(),
                });
                // The model must know it ran sandboxed and what that means.
                if let Some(note) = output.sandbox {
                    result["sandbox"] = note.into();
                }
                Ok(result.to_string())
            }
        }
    }
}

/// One address may carry this many letters that nobody gave.
const LETTERS: usize = 100;

/// Why a command is asked about once something from outside was read: it
/// deletes, or it takes something out.
fn wanted_by_a_page(command: &str, ctx: &ToolContext) -> Option<&'static str> {
    let outside = ctx.outside();
    outside.source()?;
    let carries = |address| outside.unseen(address) > LETTERS;
    deletes_or_sends(command).or_else(|| {
        addresses(command)
            .any(carries)
            .then_some("an address in it carries words that neither you nor what was read gave")
    })
}

/// `regent keys unlock`, `regent-deacon config keys unlock`, in any shell, and
/// the programs that print Regent's master key on Linux and macOS.
fn unlocks_the_keys(command: &str) -> bool {
    let words = command.to_lowercase().replace(['"', '\'', ',', '^'], " ");
    let words: Vec<&str> = words.split_whitespace().collect();
    let names = |any: [&str; 2]| {
        words
            .iter()
            .any(|w| any.iter().any(|name| w.contains(name)))
    };
    // These two print every entry, without naming Regent.
    if names(["dump-keychain", "kwallet-query"]) {
        return true;
    }
    names(["regent", "key-file-master-key"])
        && (words.windows(2).any(|w| w == ["keys", "unlock"])
            || names(["secret-tool", "find-generic-password"]))
}

/// Whether `command` invokes the `regent` CLI — as the first word of the command
/// or of any `&&`/`||`/`|`/`;`/newline-separated segment. The agent is the deacon,
/// so this would deadlock a second deacon on the shared store; we short-circuit it.
fn invokes_regent_cli(command: &str) -> bool {
    command
        .split([';', '\n', '|', '&'])
        .map(str::trim)
        .filter_map(|seg| seg.split_whitespace().next())
        .any(|first| {
            let token = first.trim_matches(|c| c == '"' || c == '\'');
            let name = token.rsplit(['/', '\\']).next().unwrap_or(token);
            name.eq_ignore_ascii_case("regent") || name.eq_ignore_ascii_case("regent.exe")
        })
}

/// `regent` subcommands the CLI dispatches WITHOUT a deacon client, so running
/// them cannot spawn a second deacon or touch the shared store — the only
/// reason [`invokes_regent_cli`] blocks the CLI at all.
///
/// `gateway` is here because "set up Telegram for me" is a thing users ask,
/// and it is pure work the agent can do: it upserts `$REGENT_HOME/.env` and
/// spawns the separate gateway binary (`router.ts` → `gatewayCommand`, no
/// `withClient`). Anything needing the deacon stays blocked. Interactive
/// commands (`setup`, `chat`) must never be added — they would hang on stdin.
const DEACON_FREE: &[&str] = &["gateway"];

fn is_deacon_free_regent_command(command: &str) -> bool {
    // Every segment must be safe — `regent gateway status && regent chat`
    // is still a blocked command.
    command
        .split([';', '\n', '|', '&'])
        .map(str::trim)
        .filter(|seg| !seg.is_empty())
        .all(|seg| {
            let mut words = seg.split_whitespace();
            let Some(first) = words.next() else {
                return true;
            };
            let token = first.trim_matches(|c| c == '"' || c == '\'');
            let name = token.rsplit(['/', '\\']).next().unwrap_or(token);
            if !(name.eq_ignore_ascii_case("regent") || name.eq_ignore_ascii_case("regent.exe")) {
                return true; // not a regent call at all
            }
            // Skip global flags to find the real subcommand — including the
            // VALUE of `--space work`, which is not itself a subcommand.
            let mut skip_value = false;
            let sub = words.find(|w| {
                if std::mem::take(&mut skip_value) {
                    return false;
                }
                if w.starts_with('-') {
                    skip_value = matches!(*w, "-p" | "--profile" | "--space");
                    return false;
                }
                true
            });
            sub.is_some_and(|s| DEACON_FREE.contains(&s.to_ascii_lowercase().as_str()))
        })
}

fn truncate_stream(text: &str) -> String {
    if text.chars().count() <= MAX_STREAM_CHARS {
        return text.to_owned();
    }
    let truncated: String = text.chars().take(MAX_STREAM_CHARS).collect();
    format!("{truncated}\n… [output truncated at {MAX_STREAM_CHARS} chars]")
}

#[cfg(test)]
#[path = "tests/terminal.rs"]
mod tests;
