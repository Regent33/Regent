//! A command that asks a server on this computer, on macOS: a project's own, which
//! its tests have just started, or one of the owner's. The sandbox can't tell
//! them apart, so the owner is asked (ADR-066). Linux gives a sandbox a network of
//! its own, and Windows can't keep a program from them.

use super::{SandboxHost, SandboxedBackend, lock};
use crate::domain::contracts::CommandOutput;
use crate::domain::entities::ToolContext;
use std::sync::atomic::Ordering;

/// Whether a command was refused a server on this computer.
fn was_refused(out: &CommandOutput) -> bool {
    let no = ["Operation not permitted", "EPERM"];
    let here = ["connect", "127.0.0.1", "localhost", "::1"];
    let says = |line: &str, words: &[&str]| words.iter().any(|word| line.contains(word));
    let lines = || out.stdout.lines().chain(out.stderr.lines());
    out.exit_code != Some(0) && lines().any(|line| says(line, &no) && says(line, &here))
}

impl SandboxHost {
    /// Until Regent is closed or the settings are saved.
    fn let_ask_servers(&self) {
        let mut state = lock(&self.state);
        state.policy.local_servers = true;
        state.generation += 1;
    }
}

impl SandboxedBackend {
    /// Opens them, if that was the matter and the owner lets it: then the command
    /// is worth another try.
    pub(super) async fn may_ask_servers(
        &self,
        out: &CommandOutput,
        command: &str,
        ctx: &ToolContext,
    ) -> bool {
        let open = lock(&self.host.state).policy.local_servers;
        let said_no = || self.no_servers.load(Ordering::Acquire);
        if !cfg!(target_os = "macos") || open || !was_refused(out) || said_no() {
            return false;
        }
        if ctx.is_untrusted() {
            return false;
        }
        let why = "It asks a server on this computer, as a project's tests do with their own. \
                   Your yes lets commands in the sandbox reach every server here, also a database \
                   or a program of yours, until Regent is closed.";
        let answer = match ctx.outside().source() {
            Some(_) => ctx.ask_person("terminal", command, why).await,
            None => ctx.approval.request("terminal", command, why).await,
        };
        if answer.denied() {
            self.no_servers.store(true, Ordering::Release);
            return false;
        }
        self.host.let_ask_servers();
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_refused_server_is_asked_about() {
        let out = |exit_code, stderr: &str| CommandOutput {
            exit_code: Some(exit_code),
            stdout: String::new(),
            stderr: stderr.to_owned(),
            sandbox: None,
        };
        for refused in [
            "Error: connect EPERM 127.0.0.1:3000 - Local (0.0.0.0:0)",
            "curl: (7) Failed to connect to localhost port 80: Operation not permitted",
        ] {
            assert!(was_refused(&out(1, refused)), "{refused}");
            assert!(!was_refused(&out(0, refused)));
        }
        for other in [
            "Error: connect ECONNREFUSED 127.0.0.1:3000",
            "touch: /etc/x: Operation not permitted",
        ] {
            assert!(!was_refused(&out(1, other)), "{other}");
        }
    }
}
