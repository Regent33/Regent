//! What Effort and Thinking do to one request.

use crate::application::agent::Agent;
use regent_kernel::{ChatMessage, Role};
use regent_providers::{ChatRequest, Effort, ThinkingSink};
use std::sync::atomic::Ordering;

/// What makes Ultra more than the model's highest level. Request-local, and
/// only in an Ultra turn: every other request is what it was without it.
fn ultra_note(agents: usize) -> String {
    format!(
        "[Regent context: Ultra is on for this request]\n\n\
    The person chose Ultra: getting this right matters more than time or cost.\n\
    If the request is simple (small talk, a fact, one small change), just answer it. Start no \
    agents and skip the steps below.\n\
    Otherwise:\n\
    1. Plan first: what a finished result is, and its parts.\n\
    2. Give parts that don't depend on each other to agents, in one delegate_task call with \
    `tasks` (if it isn't in your list, get it with load_tools; without it, do the parts \
    yourself). {agents} work at the same time, so aim for that many parts. Do the rest \
    yourself.\n\
    3. Put the result together, then have it checked with fresh eyes: one more agent that gets \
    only the request and the result and looks for what is wrong or missing. Fix what it finds.\n\
    4. Only then reply, with the result and not the steps.\n\
    Approvals and spending limits are the same as always."
    )
}

/// The swarm switch, at any other effort: shared out where it helps, without
/// Ultra's plan and check.
fn swarm_note(agents: usize) -> String {
    format!(
        "[Regent context: the person has a swarm of {agents} agents on]\n\n\
    If the request has parts that don't depend on each other, give them to agents in one \
    delegate_task call with `tasks` (if it isn't in your list, get it with load_tools), each \
    part with all it needs to know. {agents} work at the same time, so aim for that many parts. \
    Then put what they bring together, say where they disagree, and reply with the result.\n\
    Simple things, one small change, or steps that build on each other: do them yourself and \
    start no agents.\n\
    Approvals and spending limits are the same as always."
    )
}

/// Whether a tool of this turn failed or couldn't finish: time to think.
fn stumbled(messages: &[ChatMessage]) -> bool {
    let turn = messages.iter().rev().take_while(|m| m.role != Role::User);
    turn.filter(|m| m.role == Role::Tool).any(|m| {
        let said = m.content.as_deref().unwrap_or_default().trim_start();
        said.starts_with(r#"{"error""#) || said.contains(r#""not_done""#)
    })
}

impl Agent {
    /// Puts the owner's effort and thinking settings on `request`.
    pub(super) fn think_as_set(&self, request: &mut ChatRequest) {
        request.effort = *self.config.effort.read().unwrap_or_else(|e| e.into_inner());
        if self.config.quick && request.effort == Effort::Default && !stumbled(&request.messages) {
            request.effort = Effort::Low;
        }
        request.fast = self.config.fast.load(Ordering::Relaxed);
        if self.config.show_thinking.load(Ordering::Relaxed) {
            let sink = self.config.thinking_sink.as_ref();
            request.on_thinking = sink.map(ThinkingSink::from_now);
        }
        let swarm = *self.config.swarm.read().unwrap_or_else(|e| e.into_inner());
        let note = match request.effort {
            _ if !self.config.ultra => return,
            Effort::Ultra => ultra_note(swarm.agents),
            _ if swarm.on => swarm_note(swarm.agents),
            _ => return,
        };
        // Before what the person said, where it stays for the whole turn.
        let said = request.messages.iter().rposition(|m| m.role == Role::User);
        let at = said.unwrap_or_default();
        request.messages.insert(at, ChatMessage::user(note));
    }
}
