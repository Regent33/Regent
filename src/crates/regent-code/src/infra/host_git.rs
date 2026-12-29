//! The one way Regent runs its own `git` in a workspace (sandbox critic C1,
//! r2 CR3). A sandboxed command can write the workspace, so it could plant
//! git config, hooks or a whole nested repo there, and Regent's own git
//! would then run them: `core.fsmonitor` on `status`, hooks on `commit`, a
//! smudge filter on the checkpoint's `checkout`, a nested repo's own filter
//! when `status`, `diff` or `add` ask it whether it is dirty, a local
//! remote's own hooks on `push`.
//!
//! Given the session's sandbox (a [`Wrap`]), each call runs inside it, so
//! whatever git starts runs sandboxed too; every call but `push` takes one.
//! There git runs from one cmd.exe line built by [`cmd_line`] from fixed
//! arguments; a commit's message and pathspecs go in files. Without one, git
//! runs on the host. Two guards hold either way, on every call:
//! - on the command line, which wins over every config file: hooks and
//!   fsmonitor are off (hooks need no config at all to run), submodules are
//!   never asked whether they are dirty, and git may not reach a remote as a
//!   folder (`file`) or through a command (`ext`);
//! - the repo's own config (local and worktree scope, includes followed) is
//!   read first, where the call will run, and a key that makes git start a
//!   program ([`keys`]), or a remote that is a folder or `ext::`, refuses the
//!   call with a plain reason. The owner can still run git themselves.
//!
//! The callers add the rest: `status` and `diff` ignore submodules and skip
//! external diff and textconv programs, `commit` leaves submodules out of
//! `add`, and `push` goes only over https or ssh ([`pushable`]), from a repo of
//! Regent's own ([`apart`]).
//!
//! System config stays on: only an admin can write it, and Git for Windows
//! keeps the credential helper, TLS backend and line endings there.

mod keys;

pub(crate) use keys::pushable;
use keys::{owners, planted};
use regent_kernel::helper::helper;
use regent_sandbox::{CommandOutput, Wrap};
use std::path::Path;
use std::time::Duration;
use tokio::process::Command;

/// Before every subcommand. Hooks are looked for in a device that is never
/// a folder, so none run.
const GUARDS: &[&str] = &[
    "-c",
    "core.fsmonitor=false",
    "-c",
    if cfg!(windows) {
        "core.hooksPath=NUL"
    } else {
        "core.hooksPath=/dev/null"
    },
    "-c",
    // `é.txt` by its name, not as `"\\303\\251.txt"`.
    "core.quotePath=false",
    "-c",
    "diff.ignoreSubmodules=all",
    "-c",
    "protocol.file.allow=never",
    "-c",
    "protocol.ext.allow=never",
];

/// `git diff HEAD` without a submodule, an external diff or a textconv
/// program in it (the harness fingerprint and the review diff).
pub(crate) const DIFF_HEAD: &[&str] = &[
    "diff",
    "--no-ext-diff",
    "--no-textconv",
    "--ignore-submodules=all",
    "HEAD",
];

/// What cmd.exe reads even inside double quotes, or that would end the line.
const SHELL: &[char] = &[
    '%', '^', '&', '|', '<', '>', '"', '!', '(', ')', '\n', '\r', '\0',
];

/// `git <guards> <args>` as one cmd.exe line for [`Wrap::run`], each argument
/// quoted. Arguments are Regent's own fixed text, a checked id or a temp
/// file's path, never a repo's or the model's text, and one holding anything
/// cmd.exe would read is refused rather than escaped. cmd.exe looks for a
/// program in the current folder before PATH unless told not to, and the
/// workspace is the sandbox's to write: a `git.bat` there must not be git.
pub(crate) fn cmd_line(args: &[&str]) -> Result<String, String> {
    let mut line = String::from("set NoDefaultCurrentDirectoryInExePath=1& git");
    for arg in GUARDS.iter().chain(args) {
        if arg.contains(SHELL) {
            return Err(format!(
                "Regent won't hand git {arg:?} in the sandbox: cmd.exe would read part of it."
            ));
        }
        // A backslash before the closing quote would escape it.
        let tail = arg.len() - arg.trim_end_matches('\\').len();
        line += &format!(" \"{arg}{}\"", "\\".repeat(tail));
    }
    Ok(line)
}

/// `git args` with the guards on, rooted at `cwd`, without Regent's keys. Only
/// a push keeps the two GitHub's own helper signs in with.
fn git(cwd: &Path, args: &[&str]) -> Command {
    let mut cmd = Command::from(helper("git"));
    cmd.args(GUARDS).args(args).current_dir(cwd);
    if args.first() == Some(&"push") {
        for name in ["GH_TOKEN", "GITHUB_TOKEN"] {
            if let Some(value) = std::env::var_os(name) {
                cmd.env(name, value);
            }
        }
    }
    cmd
}

/// How long a sandboxed git may run. ponytail: one cap for every call; a
/// per-call one if a huge repo's status ever needs longer.
const SANDBOXED: Duration = Duration::from_secs(300);

/// One git run, on the host or (with `sandbox`) inside it.
async fn call(
    cwd: &Path,
    args: &[&str],
    sandbox: Option<&dyn Wrap>,
) -> Result<CommandOutput, String> {
    let what = || format!("git {}", args.join(" "));
    let Some(sandbox) = sandbox else {
        return output(git(cwd, args), args).await;
    };
    let out = (sandbox.run(&cmd_line(args)?, cwd, SANDBOXED).await)
        .map_err(|e| format!("{}: {e}", what()))?;
    if out.timed_out {
        let minutes = SANDBOXED.as_secs() / 60;
        return Err(format!(
            "{} ran past {minutes} minutes in the sandbox and was stopped",
            what()
        ));
    }
    Ok(out)
}

/// Runs `git <args>` in `cwd` (inside `sandbox` when there is one) once its
/// config is checked there. `Err` holds a plain reason: the refusal, or why
/// git could not run.
pub(crate) async fn run(
    cwd: &Path,
    args: &[&str],
    sandbox: Option<&dyn Wrap>,
) -> Result<CommandOutput, String> {
    checked(cwd, sandbox).await?;
    call(cwd, args, sandbox).await
}

/// The settings git has in `cwd`, unless the repo's own would start a program.
async fn checked(cwd: &Path, sandbox: Option<&dyn Wrap>) -> Result<String, String> {
    let listing = call(cwd, &["config", "--list", "--show-scope", "-z"], sandbox).await?;
    let listing = String::from_utf8_lossy(&listing.stdout).into_owned();
    let keys = planted(&listing);
    if !keys.is_empty() {
        return Err(format!(
            "Regent won't run git here: this repo's own config sets {}, which makes git start \
             a program, and a sandboxed command could have written it. Check .git/config, then \
             run git yourself.",
            keys.join(", ")
        ));
    }
    Ok(listing)
}

/// The owner's and the system's settings as they are for `cwd`, without a word
/// of the repo's own.
pub(crate) async fn owners_settings(cwd: &Path) -> Result<Vec<(String, String)>, String> {
    Ok(owners(&checked(cwd, None).await?))
}

/// `git args` in the bare repo `home`, with the objects of another one and
/// `settings` alone: no config file but `home`'s is read.
pub(crate) async fn apart(
    home: &Path,
    objects: &Path,
    settings: &[(String, String)],
    args: &[&str],
) -> Result<CommandOutput, String> {
    let mut cmd = git(home, args);
    cmd.env("GIT_DIR", home)
        .env("GIT_OBJECT_DIRECTORY", objects)
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_CONFIG_GLOBAL", home.join("none"))
        .env("GIT_CONFIG_COUNT", settings.len().to_string());
    for (i, (key, value)) in settings.iter().enumerate() {
        cmd.env(format!("GIT_CONFIG_KEY_{i}"), key)
            .env(format!("GIT_CONFIG_VALUE_{i}"), value);
    }
    output(cmd, args).await
}

async fn output(mut cmd: Command, args: &[&str]) -> Result<CommandOutput, String> {
    let out = cmd.output().await;
    let out = out.map_err(|e| format!("git {}: {e}", args.join(" ")))?;
    Ok(CommandOutput {
        code: out.status.code(),
        stdout: out.stdout,
        stderr: out.stderr,
        timed_out: false,
    })
}

#[cfg(test)]
#[path = "host_git_r2_tests.rs"]
pub(crate) mod r2;
#[cfg(all(test, windows))]
#[path = "host_git_sandbox_tests.rs"]
mod sandboxed;
#[cfg(test)]
#[path = "host_git_tests.rs"]
pub(crate) mod tests;
