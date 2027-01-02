//! The terminal backend that runs each command in its session's sandbox.

use super::{SandboxHost, session_key};
use crate::domain::builds::stopped;
use crate::domain::contracts::{CommandOutput, TerminalBackend};
use crate::domain::entities::ToolContext;
use crate::infra::backends::LocalBackend;
use async_trait::async_trait;
use regent_kernel::RegentError;
use regent_kernel::helper::helper;
use regent_sandbox::{SandboxError, SessionTrust, Wrap};
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, OnceLock};
use std::time::{Duration, SystemTime};

/// Built per session (its catalog), told the session's id once it has one.
pub struct SandboxedBackend {
    pub(super) host: Arc<SandboxHost>,
    session: Arc<OnceLock<String>>,
    /// The key until the session has an id.
    own: String,
    /// Projects this session was told no for. Held while it is asked.
    pub(super) said_no: tokio::sync::Mutex<HashSet<PathBuf>>,
    /// And for package stores.
    pub(super) no_stores: AtomicBool,
    /// And for servers on this computer.
    pub(super) no_servers: AtomicBool,
}

impl SandboxedBackend {
    #[must_use]
    pub fn new(host: Arc<SandboxHost>, session: Arc<OnceLock<String>>) -> Self {
        let own = format!("backend-{}", uuid::Uuid::new_v4());
        Self {
            host,
            session,
            own,
            said_no: tokio::sync::Mutex::default(),
            no_stores: AtomicBool::new(false),
            no_servers: AtomicBool::new(false),
        }
    }
}

fn refused(message: impl Into<String>) -> RegentError {
    RegentError::Tool {
        tool: "terminal".into(),
        message: message.into(),
    }
}

#[async_trait]
impl TerminalBackend for SandboxedBackend {
    fn describe(&self) -> String {
        "sandbox".to_owned()
    }

    fn holds_the_network(&self) -> bool {
        self.host.holds_the_network()
    }

    /// Who is asking decides the tier: without a session, nothing runs.
    async fn run(&self, _: &str, _: &Path, _: Duration) -> Result<CommandOutput, RegentError> {
        Err(refused("the sandboxed terminal runs only for a session"))
    }

    async fn run_for(
        &self,
        command: &str,
        cwd: &Path,
        timeout: Duration,
        ctx: &ToolContext,
    ) -> Result<CommandOutput, RegentError> {
        let untrusted = ctx.is_untrusted();
        let (trust, workspace) = if untrusted {
            // Its own area (`artifacts/chat`), never the owner's work.
            let area = ctx.artifacts_dir.as_deref().ok_or_else(|| {
                refused("the VM sandbox requires a dedicated chat artifacts folder")
            })?;
            (SessionTrust::ChatPlatform, area)
        } else {
            (SessionTrust::Local, ctx.cwd.as_path())
        };
        let key = session_key(&self.session, &self.own);
        let sandbox = (self.host.sandbox(&key, trust, workspace).await)
            .map_err(|why| refused(format!("the command was not run: {why}")))?;
        let Some(sandbox) = sandbox else {
            return LocalBackend.run(command, cwd, timeout).await;
        };
        if self.builds_outside(command, cwd, ctx) {
            return LocalBackend.run(command, cwd, timeout).await;
        }
        let since = SystemTime::now();
        let out = match sandbox.run(command, cwd, timeout).await {
            Ok(out) => out,
            Err(error) => {
                if matches!(error, SandboxError::Channel(_)) {
                    // A VM that died: the next command picks a tier again.
                    self.host.forget(&key);
                }
                return Err(refused(error.to_string()));
            }
        };
        if out.timed_out {
            let secs = timeout.as_secs();
            return Err(refused(format!(
                "command timed out after {secs}s (its whole process tree was killed)"
            )));
        }
        let out = CommandOutput {
            exit_code: out.code,
            stdout: String::from_utf8_lossy(&out.stdout).into_owned(),
            stderr: String::from_utf8_lossy(&out.stderr).into_owned(),
            sandbox: Some(sandbox.note(since)),
        };
        if stopped(&out).is_some() && self.may_build_outside(command, cwd, ctx).await {
            return LocalBackend.run(command, cwd, timeout).await;
        }
        let refused = sandbox.refused(since);
        if self.may_ask_servers(&out, command, ctx).await
            || out.exit_code != Some(0) && self.may_fetch(&refused, command, ctx).await
        {
            // Each time at least one more of them is open, so this ends.
            return self.run_for(command, cwd, timeout, ctx).await;
        }
        Ok(out)
    }
}

/// A sandboxed command's home is its temp folder, so the owner's global git
/// config isn't seen there and a commit has no author. The owner's name and
/// email are read with git on the host (global scope under `home`, so a
/// repo's own config is never read) and written to the temp folder's
/// `.gitconfig`, quoted for git's parser: never on a command line.
pub(super) fn hand_over_identity(home: &Path, tmp: &Path) {
    // On a Mac without its tools `git` only asks to install them, in a window,
    // each time.
    if cfg!(target_os = "macos") {
        let tools = helper("xcode-select").arg("-p").output();
        if !tools.is_ok_and(|ran| ran.status.success()) {
            return;
        }
    }
    let mut git = helper("git");
    git.args(["config", "--global", "--includes", "-z", "--get-regexp"])
        .arg(r"^user\.(name|email)$")
        .env("HOME", home);
    let Ok(out) = git.output() else {
        return;
    };
    let mut file = String::from("[user]\n");
    for entry in String::from_utf8_lossy(&out.stdout).split('\0') {
        let Some((key, value)) = entry.split_once('\n') else {
            continue;
        };
        let key = match key {
            "user.name" => "name",
            "user.email" => "email",
            _ => continue,
        };
        if value.chars().any(char::is_control) {
            continue;
        }
        let value = value.replace('\\', "\\\\").replace('"', "\\\"");
        file += &format!("\t{key} = \"{value}\"\n");
    }
    let _ = std::fs::write(tmp.join(".gitconfig"), file);
}
