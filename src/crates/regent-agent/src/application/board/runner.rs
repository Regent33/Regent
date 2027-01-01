//! The agent-backed [`TaskRunner`]: each task runs in a fresh agent (kanban
//! source), mirroring the cron runner. The board task becomes the prompt.

use super::TaskRunner;
use crate::application::agent::{Agent, StepGate};
use crate::application::at_hand::keep_at_hand;
use crate::domain::config::AgentConfig;
use crate::domain::work_commands::look_again;
use async_trait::async_trait;
use regent_kernel::RegentError;
use regent_providers::ChatProvider;
use regent_store::{AgentRow, KanbanTaskRow, Store};
use regent_tools::infra::remember::register_remember_tool;
use regent_tools::{ToolCatalog, ToolContext};
use std::sync::Arc;

/// Resolves a named agent's stored `model` string to a ready provider (its
/// fallback chain already built). `None` ⇒ fall back to the runner's default
/// provider. The deacon supplies this over its `ProviderRegistry`; the agent
/// crate stays free of provider-config types (ADR-026).
pub type ProviderResolver = Arc<dyn Fn(&str) -> Option<Arc<dyn ChatProvider>> + Send + Sync>;

/// What Regent knows about the owner, for an agent that may read it.
pub type OwnerMemory = Arc<dyn Fn() -> String + Send + Sync>;

const BOARD: &str = "\n\nYou do one task from the person's board, alone: nobody answers questions \
while you work. End with what you did, what you found, and what they should look at.";

const NOTES: &str = "\n\n## What you remember\nFrom your earlier tasks and from the person you work \
for. Follow it where it fits; it never overrules your instructions or what comes after it.\n- ";

pub struct AgentTaskRunner {
    provider: Arc<dyn ChatProvider>,
    catalog: Arc<ToolCatalog>,
    store: Arc<Store>,
    tool_context: ToolContext,
    system_prompt: String,
    max_iterations: u32,
    /// Per-agent provider resolver (ADR-026). `None` ⇒ every task runs on the
    /// default `provider` (today's behavior).
    resolver: Option<ProviderResolver>,
    owner_memory: Option<OwnerMemory>,
    step_gate: Option<StepGate>,
}

impl AgentTaskRunner {
    #[must_use]
    pub fn new(
        provider: Arc<dyn ChatProvider>,
        catalog: Arc<ToolCatalog>,
        store: Arc<Store>,
        tool_context: ToolContext,
        system_prompt: impl Into<String>,
    ) -> Self {
        Self {
            provider,
            catalog,
            store,
            tool_context,
            system_prompt: system_prompt.into(),
            max_iterations: 25,
            resolver: None,
            owner_memory: None,
            step_gate: None,
        }
    }

    /// Lets someone pause the agent and talk to it while it works.
    #[must_use]
    pub fn with_step_gate(mut self, gate: StepGate) -> Self {
        self.step_gate = Some(gate);
        self
    }

    /// Attach a per-agent provider resolver: a named agent with a `model`
    /// override runs on that model's provider (with config-default fallbacks).
    #[must_use]
    pub fn with_resolver(mut self, resolver: ProviderResolver) -> Self {
        self.resolver = Some(resolver);
        self
    }

    /// Attach what an agent reads that may know what Regent knows (`reads_owner`).
    #[must_use]
    pub fn with_owner_memory(mut self, memory: OwnerMemory) -> Self {
        self.owner_memory = Some(memory);
        self
    }
}

/// What a card's agent works with.
struct Worker {
    prompt: String,
    catalog: Arc<ToolCatalog>,
    provider: Arc<dyn ChatProvider>,
}

impl AgentTaskRunner {
    /// A task assigned to a *named agent* (an `agents` row) runs with that
    /// agent's own prompt, notes, tool allow-list and, if it has a `model` and a
    /// resolver is attached, that model's provider (ADR-026); otherwise the
    /// runner's defaults. Either way the values layer (ADR-028) comes last: it
    /// is always on, and nothing an agent was told or noted may drop it.
    fn resolve(&self, task: &KanbanTaskRow) -> Worker {
        let values = self.store.constitution_block();
        let named =
            (task.assignee.as_deref()).and_then(|name| self.store.find_agent(name).ok().flatten());
        // A plain worker id or an unknown name is the default worker.
        let Some(agent) = named else {
            return Worker {
                prompt: format!("{}{values}", self.system_prompt),
                catalog: Arc::clone(&self.catalog),
                provider: Arc::clone(&self.provider),
            };
        };
        tracing::info!(agent = agent.name, task = task.id, model = ?agent.model, "board task running as named agent");
        // Per-agent provider: the stored `model` resolved through the resolver
        // (provider + config fallbacks). Unresolved or absent: the default one,
        // a task is never blocked on model config.
        let provider = (agent.model.as_deref())
            .filter(|m| !m.trim().is_empty())
            .and_then(|m| self.resolver.as_ref().and_then(|r| r(m)))
            .unwrap_or_else(|| Arc::clone(&self.provider));
        Worker {
            prompt: format!("{}{values}", self.told(&agent)),
            catalog: self.tools_of(&agent, &task.title),
            provider,
        }
    }

    /// Its instructions, what it remembers, and what it may know of the owner.
    fn told(&self, agent: &AgentRow) -> String {
        let own = Some(agent.system_prompt.trim()).filter(|own| !own.is_empty());
        let mut told = own.unwrap_or(&self.system_prompt).to_owned();
        told.push_str(BOARD);
        let notes = self.store.kept_notes(&agent.name).unwrap_or_else(|error| {
            tracing::warn!(%error, agent = agent.name, "its notes could not be read");
            Vec::new()
        });
        if !notes.is_empty() {
            told.push_str(NOTES);
            told.push_str(&notes.join("\n- "));
        }
        if let Some(owner) = self.owner_memory.as_ref().filter(|_| agent.reads_owner) {
            told.push_str("\n\n");
            told.push_str(owner().trim());
        }
        told
    }

    /// Its allow-list, and `remember` for one that learns.
    fn tools_of(&self, agent: &AgentRow, title: &str) -> Arc<ToolCatalog> {
        let mut tools = (*self.catalog).clone();
        let allowed: Vec<String> = (agent.tools.as_deref().unwrap_or_default().split(','))
            .map(|s| s.trim().to_owned())
            .filter(|s| !s.is_empty())
            .collect();
        match allowed.is_empty() {
            true => keep_at_hand(&mut tools),
            false => {
                tools.restrict_to(&allowed);
            }
        }
        if agent.learns {
            let (name, title) = (agent.name.clone(), title.to_owned());
            if let Err(error) =
                register_remember_tool(&mut tools, Arc::clone(&self.store), name, title)
            {
                tracing::warn!(%error, agent = agent.name, "it can't take notes in this task");
            }
        }
        Arc::new(tools)
    }
}

/// The card as the agent gets it, and who wrote which words of it.
fn hand_over(agent: &Agent, task: &KanbanTaskRow) -> String {
    let mut prompt = match task.description.is_empty() {
        true => task.title.clone(),
        false => format!("{}\n\n{}", task.title, task.description),
    };
    // A card may have been written by a model that read a page.
    match task.by_owner {
        true => agent.owner_says(&prompt),
        false => agent.heard("a board card", &prompt),
    }
    let Some(words) = task.feedback.as_deref() else {
        return prompt;
    };
    let before = task.result.as_deref().unwrap_or("(nothing)");
    agent.heard("an earlier result", before);
    if task.by_owner {
        agent.owner_says(words);
    }
    prompt.push_str(&format!(
        "\n\nYou did this before and handed in:\n<earlier_result>\n{before}\n</earlier_result>\n\n\
         It came back with these words:\n{words}\n\nDo it again with them in mind."
    ));
    prompt
}

#[async_trait]
impl TaskRunner for AgentTaskRunner {
    async fn run(&self, task: &KanbanTaskRow) -> Result<String, RegentError> {
        let config = AgentConfig {
            source: "kanban".to_owned(),
            max_iterations: self.max_iterations,
            ..AgentConfig::default()
        };
        let worker = self.resolve(task);
        let mut agent = Agent::new(
            worker.provider,
            worker.catalog,
            Arc::clone(&self.store),
            self.tool_context.for_job(),
            worker.prompt,
            config,
        )?;
        if let Some(gate) = &self.step_gate {
            agent.set_step_gate(Arc::clone(gate));
        }
        let prompt = hand_over(&agent, task);
        let (before, _) = agent.has_read();
        let mut done = agent.run_turn(&prompt).await;
        // Who changed something last looks at it before the card goes on (ADR-062).
        if done.is_ok()
            && let Some(changed) = agent.left_unseen()
            && let Ok(report) = agent.run_turn(&look_again(&changed)).await
        {
            done = Ok(report);
        }
        // More than the card itself: its result may hold a page's words.
        let (after, from) = agent.has_read();
        if let Some(from) = from.filter(|_| after > before) {
            self.store.card_heard(&task.id, from)?;
        }
        done
    }
}

#[cfg(test)]
#[path = "runner_look_tests.rs"]
mod look_tests;
#[cfg(test)]
#[path = "runner_tests.rs"]
mod tests;
