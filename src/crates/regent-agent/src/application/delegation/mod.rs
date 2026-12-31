//! Delegation — `delegate_task` spawns isolated sub-agents: each child gets
//! ONLY its task brief (never the parent's history), its own session and
//! budget. Parallel fan-out is bounded (`Swarm::agents`) and
//! **order-preserving**: results re-attach in input order regardless of
//! completion order. Synchronous: the parent waits.
//!
//! Bounded nesting (`max_depth`, default 2): a child below the cap gets the
//! leaf catalog **plus** its own depth+1 `delegate_task`, so it can fan out one
//! more level; a child at the cap gets the leaf catalog only (no delegate) —
//! the hard recursion stop. The leaf catalog the composition root injects
//! still decides what real tools (memory, terminal, …) children may use.
//!
//! This module owns the config + tool schema; `tool` owns the executor.
//!
//! or-colony note (ADR-008): its parallel mode is fail-fast `try_join_all`
//! without a concurrency cap; once those land upstream this becomes a
//! ColonyOrchestrator adapter.

pub(crate) mod share;
mod tool;
pub use tool::DelegateTool;

use crate::domain::side_model::SideModel;
use crate::domain::swarm::Swarm;
use regent_kernel::ToolDefinition;
use regent_providers::{ChatProvider, Effort};
use serde_json::json;
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, RwLock};

pub type Named = Arc<dyn Fn(&str) -> Arc<dyn ChatProvider> + Send + Sync>;

#[derive(Clone)]
pub struct DelegationConfig {
    /// The owner's swarm setting, shared so a change reaches the next call:
    /// how many agents work at the same time.
    pub swarm: Arc<RwLock<Swarm>>,
    /// The `delegation.max_iterations` default for children.
    pub child_max_iterations: u32,
    /// How many levels of delegation are allowed below the top-level tool.
    /// 1 = leaf children only (the default behavior); 2 = a child may
    /// delegate once more. The hard recursion stop.
    pub max_depth: usize,
    pub child_system_prompt: String,
    /// What the children run on; unset, on the chat's model.
    pub model: SideModel,
    /// Turns the name of a model into the way to it, for a child that was asked
    /// for on another one. `None`: nobody may choose here.
    pub named: Option<Named>,
    /// The owner's effort setting, shared so a change reaches the next child.
    /// A child of an Ultra turn gets the model's highest level, and none of
    /// what else Ultra does: it can't set agents of its own to work that way.
    pub effort: Arc<RwLock<Effort>>,
    /// The owner's Fast mode, shared the same way.
    pub fast: Arc<AtomicBool>,
    /// The turn's token ceiling (`AgentConfig::max_turn_tokens`). One count
    /// covers the turn, its children and theirs (`share`).
    pub max_turn_tokens: Option<u32>,
}

impl Default for DelegationConfig {
    fn default() -> Self {
        Self {
            swarm: Arc::default(),
            child_max_iterations: 50,
            max_depth: 2,
            child_system_prompt: "You are a focused worker agent. Complete exactly the task \
                                  you are given using your tools, then reply with a concise \
                                  summary of what you did and found."
                .to_owned(),
            model: SideModel::default(),
            named: None,
            effort: Arc::default(),
            fast: Arc::default(),
            max_turn_tokens: None,
        }
    }
}

#[must_use]
pub fn delegate_definition() -> ToolDefinition {
    ToolDefinition {
        name: "delegate_task".into(),
        description: "Delegate work to isolated worker agents: a single goal, or tasks (array) \
                      for several workers in parallel. They see only their task and the context, \
                      never this conversation. Each returns a summary, in task order."
            .into(),
        parameters: json!({
            "type": "object",
            "properties": {
                "goal": {"type": "string", "description": "One task for one worker."},
                "tasks": {"type": "array", "items": {"type": "string"},
                          "description": "Several independent tasks run in parallel."},
                "context": {"type": "string", "description": "Shared brief prepended to every task."},
                "models": {"type": "array", "items": {"type": "string"},
                           "description": "Only if they ask for other models: 'provider/model' for each \
                                           task, from model.list. One goal goes to all of them."}
            }
        }),
        toolset: "delegation".into(),
    }
}
