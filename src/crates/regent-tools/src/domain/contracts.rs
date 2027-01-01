use crate::domain::entities::ToolContext;
use async_trait::async_trait;
use regent_kernel::RegentError;
use serde_json::Value;

/// The executor side of the two-file tool contract (the definition side is
/// `regent_kernel::ToolDefinition`). Executes with parsed arguments;
/// returns a JSON string on success. Errors are wrapped into
/// `{"error": ...}` by the catalog — they never reach the agent loop as
/// exceptions.
#[async_trait]
pub trait ToolExecutor: Send + Sync {
    async fn execute(&self, args: Value, ctx: &ToolContext) -> Result<String, RegentError>;

    /// What this call brings back is the owner's own work, as an app on this
    /// computer shows what is open in it. Else a connector's words are a
    /// stranger's (ADR-051).
    fn shows_own_work(&self, _args: &Value) -> bool {
        false
    }

    /// A connector's tool that changes nothing.
    fn only_looks(&self) -> bool {
        false
    }
}

pub(crate) use super::approval::NOBODY_TO_ASK;
pub use super::approval::{
    AllowAll, ApprovalDecision, ApprovalHandler, DenyAll, Unasked, VoiceScopedApprover,
    text_decision_to_answer,
};
pub use super::permissions::{
    PermissionAction, PermissionRule, evaluate_permissions, subject_of, wildcard_match,
};

/// Where the agent proactively delivers messages — a platform + channel (the
/// gateway's home channel, a Discord/Slack target, …). The surface implements
/// this; the `send_message` tool only names a target. Delivery is an
/// outward-facing action, so the tool layer gates it like any other.
#[async_trait]
pub trait DeliverySink: Send + Sync {
    /// Delivers `text` to `target` (empty → the default home channel).
    async fn deliver(&self, target: &str, text: &str) -> Result<(), RegentError>;

    /// Available delivery targets — surfaced to the model in the tool schema.
    fn targets(&self) -> Vec<String>;

    /// Uploads a local file to `target` with an optional caption. Defaults to
    /// declining, so only surfaces that wire an upload path expose `send_file`.
    async fn deliver_file(
        &self,
        _target: &str,
        _path: &std::path::Path,
        _caption: &str,
    ) -> Result<(), RegentError> {
        Err(RegentError::Tool {
            tool: "send_file".into(),
            message: "file delivery is not available here".into(),
        })
    }
}

/// Where the agent can put an emoji reaction on a chat message. Separate from
/// [`DeliverySink`] because the two are independently supported: Telegram and
/// Discord do both, email does neither, and a platform can gain one without the
/// other. The gateway implements this; surfaces with no such thing as a message
/// reaction simply never register the tool, so they carry no schema cost.
#[async_trait]
pub trait ReactionSink: Send + Sync {
    /// React to `message_id` — or, when it is `None`, to the message that
    /// started the current turn, which is what "react to that" means.
    async fn react(&self, message_id: Option<&str>, emoji: &str) -> Result<(), RegentError>;

    /// Where reactions land — surfaced to the model in the tool schema.
    fn targets(&self) -> Vec<String>;
}

/// Fail-safe default: no channels configured, so delivery always declines.
pub struct NoDelivery;

#[async_trait]
impl DeliverySink for NoDelivery {
    async fn deliver(&self, _target: &str, _text: &str) -> Result<(), RegentError> {
        Err(RegentError::Tool {
            tool: "send_message".into(),
            message: "no delivery channels are configured".into(),
        })
    }
    fn targets(&self) -> Vec<String> {
        Vec::new()
    }
}

#[derive(Debug, Clone)]
pub struct CommandOutput {
    pub exit_code: Option<i32>,
    pub stdout: String,
    pub stderr: String,
    /// How the command was sandboxed and what that means, for the model
    /// (Part H); `None` on the host or a docker/ssh backend.
    pub sandbox: Option<String>,
}

/// Where terminal commands execute (the environments contract):
/// local shell, a docker container, a remote host over ssh, … The terminal
/// tool owns guard/approval/truncation; backends only run commands.
#[async_trait]
pub trait TerminalBackend: Send + Sync {
    /// Human-readable target, for logs and the tool result.
    fn describe(&self) -> String;

    /// Whether a command here reaches only the addresses the owner allowed.
    /// Where it doesn't, any program can send away what it can read.
    fn holds_the_network(&self) -> bool {
        false
    }

    async fn run(
        &self,
        command: &str,
        cwd: &std::path::Path,
        timeout: std::time::Duration,
    ) -> Result<CommandOutput, RegentError>;

    /// [`TerminalBackend::run`] for one session's tool call. The sandbox
    /// backend overrides it: who is asking decides where a command may run.
    async fn run_for(
        &self,
        command: &str,
        cwd: &std::path::Path,
        timeout: std::time::Duration,
        _ctx: &crate::domain::entities::ToolContext,
    ) -> Result<CommandOutput, RegentError> {
        self.run(command, cwd, timeout).await
    }
}

/// Observer hooks around every tool dispatch (tracer / audit surface —
/// the in-process plugin seam). Hooks observe; they cannot mutate.
pub trait DispatchHook: Send + Sync {
    fn before_dispatch(&self, tool: &str, args: &Value);
    fn after_dispatch(&self, tool: &str, result: &str);
}

#[cfg(test)]
#[path = "contracts_tests.rs"]
mod tests;
