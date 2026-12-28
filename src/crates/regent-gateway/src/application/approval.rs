//! Approval-over-chat: a dangerous tool action sends a prompt to the chat
//! and blocks until `/approve` or `/deny` arrives (routed by the runner) —
//! or times out. Non-response is a **deny**, never proceed-by-default
//! (a core invariant).

use crate::domain::contracts::PlatformAdapter;
use crate::domain::entities::OutboundMessage;
use async_trait::async_trait;
use regent_tools::{ApprovalDecision, ApprovalHandler};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tokio::sync::oneshot;

mod owner;
use owner::{auto_approve_enabled, owner_wants};
pub use owner::{auto_command, gateway_auto_on, set_gateway_auto};

/// How long one approval of a tool covers further use of the SAME tool without
/// re-prompting — so "type X in the search bar" (focus field, then type: two
/// computer_use actions) is a SINGLE approval, not one per keystroke-step.
/// Sliding: each action within the window extends it. `REGENT_APPROVAL_GRACE_SECS=0`
/// disables coalescing (prompt on every action). Scoped per tool AND per chat.
const DEFAULT_GRACE_SECS: u64 = 120;

fn approval_grace() -> Duration {
    let secs = std::env::var("REGENT_APPROVAL_GRACE_SECS")
        .ok()
        .and_then(|v| v.trim().parse().ok())
        .unwrap_or(DEFAULT_GRACE_SECS);
    Duration::from_secs(secs)
}

/// Whether `tool` was approved recently enough (within `grace`) to skip
/// re-prompting. A different tool, an expired entry, or a zero grace all mean
/// "ask again".
fn within_grace(recent: &HashMap<String, Instant>, tool: &str, grace: Duration) -> bool {
    !grace.is_zero() && recent.get(tool).is_some_and(|at| at.elapsed() < grace)
}

/// Routes chat replies to whichever approval is pending in that chat.
#[derive(Default)]
pub struct ApprovalRouter {
    pending: Mutex<HashMap<String, oneshot::Sender<bool>>>,
}

impl ApprovalRouter {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Registers a pending approval for `chat_key`. A previous pending one
    /// in the same chat is dropped (its waiter resolves to deny).
    pub fn register(&self, chat_key: &str) -> oneshot::Receiver<bool> {
        let (sender, receiver) = oneshot::channel();
        self.pending
            .lock()
            .expect("approval mutex poisoned")
            .insert(chat_key.to_owned(), sender);
        receiver
    }

    /// `/approve` / `/deny` arrived. Returns false when nothing was pending.
    pub fn resolve(&self, chat_key: &str, approved: bool) -> bool {
        match self
            .pending
            .lock()
            .expect("approval mutex poisoned")
            .remove(chat_key)
        {
            Some(sender) => sender.send(approved).is_ok(),
            None => false,
        }
    }
}

/// `regent_tools::ApprovalHandler` bound to one chat: the gateway's answer
/// to the CLI's stdin y/N prompt.
pub struct ChatApprovalHandler {
    adapter: Arc<dyn PlatformAdapter>,
    router: Arc<ApprovalRouter>,
    chat_key: String,
    chat_id: String,
    timeout: Duration,
    /// What a person writes for yes and for no.
    words: &'static str,
    grace: Duration,
    /// Per-tool last-approval time (this chat only) for grace coalescing.
    recent: Mutex<HashMap<String, Instant>>,
    /// Held while a question waits. Agents work side by side: without it a
    /// second question took the first one's place, and its answer.
    asking: tokio::sync::Mutex<()>,
}

impl ChatApprovalHandler {
    #[must_use]
    pub fn new(
        adapter: Arc<dyn PlatformAdapter>,
        router: Arc<ApprovalRouter>,
        chat_key: impl Into<String>,
        chat_id: impl Into<String>,
        timeout: Duration,
    ) -> Self {
        Self {
            adapter,
            router,
            chat_key: chat_key.into(),
            chat_id: chat_id.into(),
            timeout,
            words: "/approve or /deny",
            grace: approval_grace(),
            recent: Mutex::new(HashMap::new()),
            asking: tokio::sync::Mutex::default(),
        }
    }

    /// For an app that keeps words with a slash for itself, as Slack does.
    #[must_use]
    pub fn answered_with(mut self, words: &'static str) -> Self {
        self.words = words;
        self
    }

    /// Record an approval so the next same-tool action within the grace window
    /// skips the prompt.
    fn remember(&self, tool: &str) {
        self.recent
            .lock()
            .expect("approval grace mutex poisoned")
            .insert(tool.to_owned(), Instant::now());
    }

    /// Clear the grace so the next dangerous action prompts again. Called at the
    /// start of every turn: coalescing is scoped to ONE user request (its
    /// multi-step sequence), never carried into the next message.
    pub fn reset_grace(&self) {
        self.recent
            .lock()
            .expect("approval grace mutex poisoned")
            .clear();
    }
}

#[async_trait]
impl ApprovalHandler for ChatApprovalHandler {
    async fn request(&self, tool: &str, action: &str, reason: &str) -> ApprovalDecision {
        if auto_approve_enabled() {
            tracing::info!(tool, reason, "auto-approved (tools.auto_approve)");
            return ApprovalDecision::Approve;
        }
        // Grace: a multi-step sequence of the same tool (focus a field, then
        // type into it) is one task → one approval, not one prompt per step.
        let recent = self
            .recent
            .lock()
            .map(|r| within_grace(&r, tool, self.grace));
        if recent.expect("approval grace mutex poisoned") {
            self.remember(tool); // sliding window
            tracing::info!(tool, "auto-approved within grace of a recent approval");
            return ApprovalDecision::Approve;
        }
        let answer = self.ask(tool, action, reason).await;
        if !answer.denied() {
            self.remember(tool); // start the grace window for follow-up steps
        }
        answer
    }

    /// No grace here: a yes to one step isn't a yes to sending or deleting,
    /// and a yes to this one is no yes to whatever follows.
    async fn request_final(&self, tool: &str, action: &str, reason: &str) -> ApprovalDecision {
        if !self.asks_only_before_final() && auto_approve_enabled() {
            return self.request(tool, action, reason).await;
        }
        self.ask(tool, action, reason).await
    }

    /// In a chat there is always somebody to ask, also in Auto mode. No grace:
    /// "water the plants" once said yes to a job nobody was shown (blind
    /// review, 2026-12-27).
    async fn request_person(&self, tool: &str, action: &str, reason: &str) -> ApprovalDecision {
        self.ask(tool, action, reason).await
    }

    fn approves_alone(&self) -> bool {
        auto_approve_enabled()
    }

    /// A chat's other screen actions keep asking all the same: its turns come
    /// from outside (`ToolContext::is_untrusted`).
    fn asks_only_before_final(&self) -> bool {
        owner_wants("ask_before_final")
    }
}

impl ChatApprovalHandler {
    async fn ask(&self, tool: &str, action: &str, reason: &str) -> ApprovalDecision {
        let _one_at_a_time = self.asking.lock().await;
        let receiver = self.router.register(&self.chat_key);
        let (action, reason) = (
            regent_kernel::spell_out(action),
            regent_kernel::spell_out(reason),
        );
        let prompt = OutboundMessage {
            chat_id: self.chat_id.clone(),
            text: format!(
                "⚠ {tool} wants to run a dangerous action ({reason}):\n{action}\n\nReply {} — denying in {}s otherwise.",
                self.words,
                self.timeout.as_secs()
            ),
        };
        if let Err(error) = self.adapter.ask(prompt).await {
            tracing::warn!(%error, "could not deliver approval prompt; denying");
            return ApprovalDecision::Deny;
        }
        match tokio::time::timeout(self.timeout, receiver).await {
            Ok(Ok(true)) => ApprovalDecision::Approve,
            // timeout, dropped sender, or explicit deny — all deny.
            _ => ApprovalDecision::Deny,
        }
    }
}

#[cfg(test)]
#[path = "tests/approval.rs"]
mod tests;
