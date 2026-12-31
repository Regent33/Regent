//! The `delegate_task` executor: builds each child's catalog (depth-bounded),
//! runs the bounded order-preserving fan-out, and isolates per-child failures.

use super::share::{Shared, Spent};
use super::{DelegationConfig, delegate_definition};
use crate::application::agent::Agent;
use crate::application::at_hand::keep_at_hand;
use crate::domain::config::AgentConfig;
use async_trait::async_trait;
use futures::StreamExt;
use regent_kernel::{RegentError, tool_error_json};
use regent_providers::ChatProvider;
use regent_store::Store;
use regent_tools::{ToolCatalog, ToolContext, ToolExecutor};
use serde_json::{Value, json};
use std::sync::Arc;

#[derive(Clone)]
pub struct DelegateTool {
    provider: Arc<dyn ChatProvider>,
    store: Arc<Store>,
    leaf_catalog: Arc<ToolCatalog>,
    config: DelegationConfig,
    /// This tool's nesting level (top-level = 1). Children spawned here run at
    /// the same level; the delegate tool *they* may receive is `depth + 1`.
    depth: usize,
    /// What the message has used, set for each call (`Shared`).
    spent: Spent,
}

impl DelegateTool {
    #[must_use]
    pub fn new(
        provider: Arc<dyn ChatProvider>,
        store: Arc<Store>,
        leaf_catalog: Arc<ToolCatalog>,
        config: DelegationConfig,
    ) -> Self {
        Self {
            provider,
            store,
            leaf_catalog,
            config,
            depth: 1,
            spent: Spent::default(),
        }
    }

    pub fn register(self, catalog: &mut ToolCatalog) -> Result<(), RegentError> {
        catalog.register(delegate_definition(), Arc::new(self))
    }

    /// The catalog a child spawned here receives. Below the depth cap it is the
    /// leaf catalog plus a `depth + 1` delegate tool (so the child can nest one
    /// more level); at the cap it is the leaf catalog only — no `delegate_task`.
    fn child_catalog(&self) -> Arc<ToolCatalog> {
        let mut catalog = (*self.leaf_catalog).clone();
        if self.depth < self.config.max_depth {
            let mut deeper = self.clone();
            deeper.depth += 1;
            // Leaf catalogs never carry `delegate_task`; ignore a (impossible)
            // duplicate rather than failing the whole delegation.
            let _ = catalog.register(delegate_definition(), Arc::new(deeper));
        }
        keep_at_hand(&mut catalog);
        Arc::new(catalog)
    }

    /// How many agents this call may have at work. An agent that starts agents
    /// waits for them, so they get its place, one after another: the owner's
    /// number holds for all of them together.
    fn at_once(&self) -> usize {
        match self.depth {
            1 => {
                let swarm = *(self.config.swarm.read()).unwrap_or_else(|e| e.into_inner());
                swarm.agents.max(1)
            }
            _ => 1,
        }
    }

    async fn run_child(
        &self,
        (task, model): (String, Option<String>),
        context_note: String,
        ctx: ToolContext,
    ) -> Value {
        let provider = match (&model, &self.config.named) {
            (None, _) => Arc::clone(&self.provider),
            (Some(model), Some(named)) => named(model),
            (Some(_), None) => {
                let why = "not started: another model can't be chosen in this chat";
                return json!({"task": task, "status": "failed", "summary": why});
            }
        };
        if self.spent.reaches(self.config.max_turn_tokens) {
            let why = "not started: the token limit for this message is used up";
            return json!({"task": task, "status": "failed", "summary": why});
        }
        let brief = if context_note.is_empty() {
            task.clone()
        } else {
            format!("Context: {context_note}\n\nTask: {task}")
        };
        let config = AgentConfig {
            source: "delegate".to_owned(),
            max_iterations: self.config.child_max_iterations,
            effort: Arc::clone(&self.config.effort),
            fast: Arc::clone(&self.config.fast),
            max_turn_tokens: self.config.max_turn_tokens,
            ..AgentConfig::default()
        };
        let child = Agent::new(
            provider,
            self.child_catalog(),
            Arc::clone(&self.store),
            ctx,
            self.config.child_system_prompt.clone(),
            config,
        );
        let failed = |error: RegentError| json!({"task": task, "status": "failed", "summary": error.to_string()});
        let mut agent = match child {
            Ok(agent) => agent,
            Err(error) => return failed(error),
        };
        let mut done = match agent.run_turn_within(&brief, self.spent.clone()).await {
            Ok(summary) => json!({
                "task": task, "status": "ok", "summary": summary,
                "session_id": agent.session_id().as_str(),
            }),
            Err(error) => failed(error),
        };
        if let Some(model) = model {
            // A stand-in may have answered, and then that has to be said.
            done["asked_for"] = model.into();
            done["answered_by"] = agent.provider.model().into();
        }
        done
    }
}

/// Each task, with the model it was asked for on. One model is for all of them,
/// and one task goes to each of several models.
fn work(args: &Value) -> Vec<(String, Option<String>)> {
    let texts = |key: &str| {
        let all = args[key].as_array().into_iter().flatten();
        all.map(|text| text.as_str().unwrap_or_default().trim().to_owned())
            .collect::<Vec<_>>()
    };
    let (mut tasks, models) = (texts("tasks"), texts("models"));
    if !args["tasks"].is_array() {
        tasks.extend(args["goal"].as_str().map(str::to_owned));
    }
    if let ([task], true) = (tasks.as_slice(), models.len() > 1) {
        tasks = vec![task.clone(); models.len()];
    }
    let model = |i: usize| match models.as_slice() {
        [one] => Some(one),
        all => all.get(i),
    };
    let named = |i: usize| model(i).filter(|model| !model.is_empty()).cloned();
    let tasks = tasks
        .into_iter()
        .enumerate()
        .map(|(i, task)| (task, named(i)));
    tasks.filter(|(task, _)| !task.is_empty()).collect()
}

#[async_trait]
impl ToolExecutor for DelegateTool {
    async fn execute(&self, args: Value, ctx: &ToolContext) -> Result<String, RegentError> {
        let tasks = work(&args);
        if tasks.is_empty() {
            return Ok(tool_error_json("provide 'goal' or non-empty 'tasks'"));
        }
        let context_note = args
            .get("context")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned();
        let at_once = self.at_once();
        tracing::info!(children = tasks.len(), at_once, "delegation fan-out");

        let mut one = self.clone();
        one.spent = Spent::default();
        if let Some(turn) = Shared::current() {
            (one.provider, one.spent) = (turn.provider, turn.spent);
        }
        if let Some(own) = self.config.model.get() {
            one.provider = own;
        }
        let one = &one;
        // buffered() bounds concurrency AND preserves input order.
        let results: Vec<Value> = futures::stream::iter(
            tasks
                .into_iter()
                .map(|task| one.run_child(task, context_note.clone(), ctx.clone())),
        )
        .buffered(at_once)
        .collect()
        .await;

        Ok(json!({"results": results}).to_string())
    }
}

#[cfg(test)]
#[path = "tool_tests.rs"]
mod tests;
