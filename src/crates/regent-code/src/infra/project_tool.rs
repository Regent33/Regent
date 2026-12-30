//! A project's own tools (its test runner, its checker), run where the
//! session's commands run. They execute the project's code, some of it written
//! by the agent a moment ago, so they get what the session's terminal gets:
//! its sandbox, and none of Regent's keys.

use regent_kernel::RegentError;
use regent_tools::infra::terminal::may_start;
use regent_tools::{CommandOutput, TerminalBackend, ToolContext};
use std::path::Path;
use std::time::Duration;

fn couldnt(program: &str, message: String) -> RegentError {
    RegentError::Tool {
        tool: program.to_owned(),
        message,
    }
}

/// The sandbox limits known to fail a healthy project.
/// ponytail: a list of two. Add to it, or drop one once it works in there.
fn stopped(out: &CommandOutput) -> Option<&'static str> {
    // `Error: spawn EPERM`, `Error: spawnSync C:\...\node.exe EPERM`.
    let refused = |text: &String| {
        (text.lines()).any(|line| line.contains("spawn") && line.contains(" EPERM"))
    };
    if out.stderr.contains("jobserver") {
        Some("Cargo can't start inside the sandbox on this computer")
    } else if refused(&out.stdout) || refused(&out.stderr) {
        Some("one program can't start another and read it inside the sandbox on this computer")
    } else {
        None
    }
}

/// Runs `program args` in `cwd`, one shell line, so `npm.cmd` starts on
/// Windows too. `Err` means it could not be run here, which says nothing about
/// the project: the program is missing, the sandbox stopped it, or the owner
/// didn't want programs after what was read.
///
/// `args` goes to a shell as it is: a caller with a file name quotes it.
pub(super) async fn run(
    terminal: &dyn TerminalBackend,
    ctx: &ToolContext,
    (program, args): (&str, &str),
    cwd: &Path,
    limit: Duration,
) -> Result<CommandOutput, RegentError> {
    let shell = |line: String| async move { terminal.run_for(&line, cwd, limit, ctx).await };
    let line = format!("{program} {args}");
    (may_start(terminal, &line, ctx).await).map_err(|why| couldnt(program, why))?;
    let out = shell(line).await?;
    if out.exit_code == Some(0) {
        return Ok(out);
    }
    if let Some(why) = out.sandbox.is_some().then(|| stopped(&out)).flatten() {
        return Err(couldnt(program, why.to_owned()));
    }
    // A shell's own "not found" is an exit code like any other.
    let there = shell(format!("{program} --version")).await?;
    if there.exit_code == Some(0) {
        return Ok(out);
    }
    let name = program.rsplit(' ').next().unwrap_or(program);
    let why = format!("{name} isn't available where this session's commands run");
    Err(couldnt(name, why))
}
