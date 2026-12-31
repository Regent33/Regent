//! Main-catalog assembly: every tool a session gets, and the `tools.list`
//! view of the same set. Split from `build.rs` (file-size rule) — same
//! `SessionManager`, extension `impl`.

use super::SessionManager;
use super::build::DEACON_BOARD;
use super::hooks::{NotificationDelivery, RpcToolHook};
use crate::domain::errors::DeaconError;
use regent_agent::{DelegateTool, DelegationConfig};
use regent_providers::ChatProvider;
use regent_tools::application::registry::core_catalog_with_terminal;
use regent_tools::{
    ToolCatalog, register_kanban_tool, register_key_tool, register_memory_tools,
    register_message_tool, register_persona_tool, register_skill_tools,
};
use std::sync::{Arc, OnceLock};

tokio::task_local! {
    /// The session a background job was started from, while it is built.
    pub(super) static STARTED_BY: Option<String>;
}

/// The call whose shared screen and camera a session may use: its own, or for
/// a background job the call it came from. A job had only its own name, under
/// which nothing is ever shared, so every look ended in "please turn on Share
/// screen", which the call then passed on, again and again (2026-12-26).
fn screen_of(own: &Arc<OnceLock<String>>) -> Arc<OnceLock<String>> {
    let parent = STARTED_BY.try_with(Clone::clone).ok().flatten();
    parent.map_or_else(|| Arc::clone(own), |call| Arc::new(OnceLock::from(call)))
}

impl SessionManager {
    /// The full main tool catalog a session gets — core + memory + skills +
    /// delegate + message/file + kanban + persona + keys + the in-process
    /// `regent` tool + (opt-in) browser. Shared by session build and the
    /// `tools.list` listing so both reflect the same set (no drift). The
    /// per-surface `disable` filter + the RPC hook are applied by the caller
    /// (session-only), not here.
    pub(super) async fn build_main_catalog(
        &self,
        provider: &Arc<dyn ChatProvider>,
        sid_cell: &Arc<OnceLock<String>>,
        conversation_key: Option<&str>,
    ) -> Result<ToolCatalog, DeaconError> {
        // One terminal for the session and its delegates: one sandbox.
        let terminal = self.terminal_backend(sid_cell).map_err(DeaconError::Core)?;
        let mut catalog = core_catalog_with_terminal(Arc::clone(&terminal));
        if super::prompt_lines::voice_session_active() {
            let call = screen_of(sid_cell);
            regent_tools::infra::camera::bind_call(&mut catalog, &call);
            regent_tools::infra::screen::bind_call(&mut catalog, &call);
        }
        register_memory_tools(
            &mut catalog,
            Arc::clone(&self.graph),
            Arc::clone(&self.store),
        )
        .map_err(DeaconError::Core)?;
        register_skill_tools(&mut catalog, Arc::clone(&self.skills)).map_err(DeaconError::Core)?;
        // The owner's kill switch (`tools.disabled`) holds for the agents too.
        let mut for_agents = core_catalog_with_terminal(terminal);
        for_agents.follow(&self.switches);
        let template = self.template();
        DelegateTool::new(
            Arc::clone(provider),
            Arc::clone(&self.store),
            Arc::new(for_agents),
            DelegationConfig {
                effort: template.effort,
                fast: template.fast,
                swarm: template.swarm,
                max_turn_tokens: template.max_turn_tokens,
                model: self.side_model(|models| &models.agents),
                // Another model may cost more: only the owner's own chats choose.
                named: (conversation_key.is_none()).then(|| Arc::clone(&self.provider_factory)),
                ..DelegationConfig::default()
            },
        )
        .register(&mut catalog)
        .map_err(DeaconError::Core)?;
        // Outbound delivery. A keyed platform session (Slack/WhatsApp/…) routes
        // send_message *and* send_file back to that platform's API; local/CLI
        // sessions notify the connected client (send_message → message.outbound,
        // no file upload path). An app that takes its one answer in the reply
        // itself (Teams, a phone call) gets neither.
        self.register_chats_own_tools(&mut catalog, conversation_key)?;
        if !self.register_platform_sinks(&mut catalog, conversation_key)?
            && conversation_key.is_none()
        {
            register_message_tool(
                &mut catalog,
                Arc::new(NotificationDelivery {
                    session_id: Arc::clone(sid_cell),
                    out_tx: self.out_tx.clone(),
                }),
            )
            .map_err(DeaconError::Core)?;
        }
        register_kanban_tool(
            &mut catalog,
            Arc::clone(&self.store),
            DEACON_BOARD.to_owned(),
            "regent".to_owned(),
            self.board_watch(),
            self.board_taken(sid_cell),
        )
        .map_err(DeaconError::Core)?;
        register_persona_tool(&mut catalog, Arc::clone(&self.store)).map_err(DeaconError::Core)?;
        register_key_tool(&mut catalog).map_err(DeaconError::Core)?;
        // The owner's Library, in the owner's own chats only.
        if conversation_key.is_none() {
            regent_tools::register_library_tool(&mut catalog, &self.home())
                .map_err(DeaconError::Core)?;
            // Every scheduled job of the App, the terminal and the calls is in
            // this one store; a chat platform's own come with `own_tools`.
            match regent_cron::FsJobRepository::new(self.home().join("cron")) {
                Ok(jobs) => {
                    regent_tools::register_schedule_tool(&mut catalog, Arc::new(jobs), None)
                        .map_err(DeaconError::Core)?
                }
                Err(error) => tracing::warn!(%error, "no schedule: its folder can't be used"),
            }
        }
        // The in-process `regent` admin tool: the agent runs its OWN commands
        // (model/status/cron/…) through this deacon's dispatcher, never the CLI.
        // Only present once the composition root has installed the self-handle.
        if let Some(weak) = self.self_ref.get().cloned() {
            catalog
                .register(
                    crate::application::regent_tool::definition(),
                    Arc::new(crate::application::regent_tool::RegentCommandTool::new(
                        weak.clone(),
                    )),
                )
                .map_err(DeaconError::Core)?;
            // Automatic coding-harness routing (ADR-027): the model sends
            // nontrivial code changes through plan→execute→verify→revert.
            catalog
                .register(
                    crate::application::code_task_tool::definition(),
                    Arc::new(crate::application::code_task_tool::CodeTaskTool::new(
                        weak.clone(),
                        Arc::clone(sid_cell),
                    )),
                )
                .map_err(DeaconError::Core)?;
            // Fire-and-acknowledge for long jobs (builds, research, documents):
            // a detached agent session does the work; results are injected into
            // the next real turn by the dispatcher (see background_task_tool).
            catalog
                .register(
                    crate::application::background_task_tool::definition(),
                    Arc::new(
                        crate::application::background_task_tool::BackgroundTaskTool::new(
                            weak.clone(),
                            self.jobs(),
                            self.job_slots(),
                            Arc::clone(sid_cell),
                        ),
                    ),
                )
                .map_err(DeaconError::Core)?;
            // Read-only reconnaissance scout (gap T3): answers "where/how"
            // questions in a child session so the parent context stays lean.
            catalog
                .register(
                    crate::application::explore_tool::definition(),
                    Arc::new(crate::application::explore_tool::ExploreTool::new(weak)),
                )
                .map_err(DeaconError::Core)?;
        }
        // Browser control via an external Playwright MCP server (opt-in via
        // REGENT_BROWSER_MCP_URL); best-effort, mutating actions approval-gated.
        regent_tools::attach_browser_if_configured(&mut catalog).await;
        if let Some(home) = self.connector_home.get() {
            let external = crate::application::mcp::external(conversation_key);
            crate::application::mcp::attach(&mut catalog, home, external);
        }
        Ok(catalog)
    }

    /// The hooks that watch a session's tool calls: the connected client, and
    /// the owner's lifecycle hooks (gap S7, fire-and-forget).
    pub(super) fn add_observers(
        &self,
        catalog: &mut ToolCatalog,
        sid_cell: &Arc<OnceLock<String>>,
    ) {
        catalog.add_hook(Arc::new(RpcToolHook {
            session_id: Arc::clone(sid_cell),
            out_tx: self.out_tx.clone(),
        }));
        catalog.add_hook(Arc::new(super::turn_files::TurnFilesHook {
            session: Arc::clone(sid_cell),
            files: Arc::clone(&self.live_turns.files),
        }));
        if let Some(hook) = &self.shell_hook {
            catalog.add_hook(Arc::clone(hook) as Arc<dyn regent_tools::DispatchHook>);
        }
    }

    /// Every tool the agent has in a session — for `tools.list` / the welcome
    /// panel. Builds the full catalog (fresh id cell, local sink) and returns
    /// its definitions; the caller applies the disabled filter.
    pub async fn list_tool_definitions(
        &self,
    ) -> Result<Vec<regent_kernel::ToolDefinition>, DeaconError> {
        let provider = self.provider();
        let sid_cell = Arc::new(OnceLock::new());
        let catalog = self.build_main_catalog(&provider, &sid_cell, None).await?;
        Ok(catalog.definitions())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn a_background_job_uses_the_screen_of_the_call_it_came_from() {
        let own = Arc::new(OnceLock::from("job".to_owned()));
        let seen = || screen_of(&own).get().cloned();
        assert_eq!(seen().as_deref(), Some("job"));
        let from =
            |parent: Option<&str>| STARTED_BY.scope(parent.map(str::to_owned), async { seen() });
        assert_eq!(from(Some("call")).await.as_deref(), Some("call"));
        assert_eq!(from(None).await.as_deref(), Some("job"));
    }
}
