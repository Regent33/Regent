//! Per-session approval handler + tool context construction. Split from
//! `lifecycle.rs` (file-size rule).

mod approval;
mod asking;
mod tool_ctx;
mod unattended;

use super::SessionManager;
use super::hooks::ApprovalTx;
use super::lifecycle::SessionKind;
use crate::domain::errors::DeaconError;
#[cfg(test)]
use approval::{ConfigGatedApprover, env_auto_approver};
pub(super) use asking::Asking;
use regent_agent::Agent;
use regent_kernel::SessionId;
use regent_tools::ToolCatalog;
use std::path::PathBuf;
use std::sync::{Arc, OnceLock};
use tokio::sync::Mutex;
#[cfg(test)]
use tool_ctx::{is_untrusted_input, resolve_cwd, should_sandbox};

/// Truthy env flag ("1"/"true"/"TRUE"/"yes"), the ONE parser for every env
/// gate in this file — two hand-rolled copies drifting apart would let a
/// spelling count as "voice" for approvals but not for profile routing.
pub(super) fn env_flag(name: &str) -> bool {
    std::env::var(name)
        .map(|v| matches!(v.trim(), "1" | "true" | "TRUE" | "yes"))
        .unwrap_or(false)
}

/// Registers `ask_user` when someone is there to answer.
///
/// A free function with the rule in ONE place because two paths build a
/// session's catalog: `create_session_keyed` and `escalate_to_full`. The
/// second rebuilds from `make_catalogs_and_prompt` and used to stop there, so
/// a light chat session that escalated silently lost `ask_user` for the rest
/// of its life — it could ask on turn one and not on turn three.
///
/// Call it AFTER any `restrict_to`: `ask_user` belongs in the plan phase too
/// (clarify before planning beats guessing), so it must not be filtered out
/// by the read-only allow-list.
pub(super) fn register_ask_user_if_askable(
    kind: SessionKind,
    key: Option<&str>,
    answers_itself: bool,
    catalog: &mut ToolCatalog,
) -> Result<(), DeaconError> {
    // Background jobs are unattended by definition — a question would block
    // until it timed out, so they are the one kind left without it. A guest's
    // question would reach the owner's screen, not the guest. A chat that
    // approves its own actions has no card either: there it asks in words.
    if matches!(
        kind,
        SessionKind::CodePlan | SessionKind::CodeExecute | SessionKind::Chat
    ) && !super::guest::guest(key)
        && !answers_itself
    {
        regent_tools::register_ask_user_tool(catalog).map_err(DeaconError::Core)?;
    }
    Ok(())
}

impl SessionManager {
    pub(super) async fn create_session_keyed(
        &self,
        key: Option<&str>,
        kind: SessionKind,
        code_skill: Option<&str>,
        workspace: Option<PathBuf>,
    ) -> Result<SessionId, DeaconError> {
        let sid_cell: Arc<OnceLock<String>> = Arc::new(OnceLock::new());
        let approval_pending: Arc<Mutex<Option<ApprovalTx>>> = Arc::new(Mutex::new(None));
        let scheduled = kind == SessionKind::Scheduled;
        let approval = if scheduled {
            Arc::new(unattended::Unattended(Arc::clone(&self.asking))) as _
        } else {
            self.approval_handler(&sid_cell, &approval_pending, key)
        };
        let provider = self.provider_for(key);
        // ADR-038 P1: plain chat routes to the `light` profile. Everything
        // agentic — code phases, detached background jobs, a voice deacon
        // (spoken turns lean on the full tool loop) — stays full, as does
        // everything when the `tools.light_profile` kill-switch is off.
        let light = self.light_profile && kind == SessionKind::Chat && !env_flag("REGENT_VOICE");
        // Harness-skill seam (Wave 1c): resolve the named skill via the library
        // (disk overrides bundled) BEFORE building the prompt; an unknown name
        // is a hard error, never a silently skill-less run.
        let skill_overlay = match code_skill {
            Some(name) => {
                let record = self
                    .skills
                    .view(name)
                    .map_err(regent_kernel::RegentError::from)
                    .map_err(DeaconError::Core)?;
                Some(format!(
                    "\n\n## Active skill: {}\n\n{}",
                    record.meta.name, record.body
                ))
            }
            None => None,
        };
        let worker = kind == SessionKind::Background || scheduled;
        let overlay = skill_overlay.as_deref();
        let (mut catalog, review_catalog, mut ledger) = self
            .make_catalogs_and_prompt(&provider, &sid_cell, key, overlay, light, worker)
            .await?;
        // ADR-038 P2: a light session escalates (one-way) when the model
        // reaches for an agentic tool — the hook flips the flag, `run_turn`
        // rebuilds the prompt as full on the NEXT turn (never mid-turn; the
        // prompt is frozen per request). Full sessions carry no hook.
        let escalate_pending = Arc::new(std::sync::atomic::AtomicBool::new(false));
        if light {
            catalog.add_hook(Arc::new(super::hooks::EscalationHook {
                pending: Arc::clone(&escalate_pending),
            }));
        }
        // Plan-mode (the `code.plan` read-only phase): restrict to the read-only
        // subset so the plan turn physically cannot edit — write/terminal tools
        // are absent from its catalog, not merely discouraged by the prompt.
        if kind == SessionKind::CodePlan {
            // names() not definitions(): the allow-list must see deferred
            // tools too, or they'd be dropped instead of un-deferred.
            catalog.restrict_to(&regent_code::plan_toolset(
                regent_code::Phase::Plan,
                &catalog.names(),
            ));
        }
        // Gap T4: a question needs a tool. Registered AFTER the plan
        // restriction: `ask_user` belongs in the plan phase too. A chat has it
        // as well: prose cannot offer options to click, several answers or a
        // ranking, and gives back a sentence the model has to read again.
        // Background and scheduled jobs don't: a question would block forever.
        let answers_itself = self.chat_approver(key).is_some();
        register_ask_user_if_askable(kind, key, answers_itself, &mut catalog)?;
        // Code-execute sessions get edit-time diagnostics (gap H5) — the cheap
        // per-language check rides each edit's own result — plus the
        // `todo_write` working-plan tool (gap T2; code sessions only so the
        // chat catalog stays under its SPL token gate — chat has kanban).
        // Chat sessions are untouched.
        if kind == SessionKind::CodeExecute {
            regent_tools::register_todo_tool(&mut catalog).map_err(DeaconError::Core)?;
            regent_code::wrap_diagnostics(
                &mut catalog,
                &tool_ctx::resolve_cwd(&self.cwd, workspace.as_deref()),
                self.terminal_backend(&sid_cell)
                    .map_err(DeaconError::Core)?,
            );
        }
        // A background worker's tool calls are its job's progress (T1).
        if kind == SessionKind::Background {
            let root = tool_ctx::resolve_cwd(&self.cwd, workspace.as_deref());
            let hook = super::job_hook::JobHook::new(
                Arc::clone(&sid_cell),
                self.jobs(),
                root,
                self.jobs_dir(),
                self.out_tx.clone(),
            );
            catalog.add_hook(Arc::new(hook));
        }
        // Seal AFTER disable/defer/restrict: the baseline must hash the
        // definitions exactly as this session sends them to the provider.
        ledger.seal(&serde_json::to_string(&catalog.definitions()).unwrap_or_default());
        let system_prompt = ledger.render();
        let mut ctx = self.tool_context_for(&sid_cell, key, approval, workspace.as_deref());
        if scheduled {
            ctx = ctx.for_job();
        }
        let agent = Agent::new(
            Arc::clone(&provider),
            Arc::new(catalog),
            Arc::clone(&self.store),
            ctx,
            system_prompt,
            self.agent_config(kind, key, &sid_cell),
        )
        .map_err(DeaconError::Core)?
        .with_delta_sink(self.delta_sink(&sid_cell));
        // A scheduled job works with what is known of the owner; it does not
        // add to it by itself (ADR-008).
        let agent = if scheduled {
            agent
        } else {
            self.with_learning(agent, key, review_catalog)
        };

        let id = agent.session_id().clone();
        let _ = sid_cell.set(id.to_string());
        // Escalation-rate telemetry (ADR-038 P2 ships WITH the feature): stamp
        // the birth profile; best-effort — a store miss must not kill creation.
        if let Err(e) = self
            .store
            .set_session_profile(&id, if light { "light" } else { "full" })
        {
            tracing::warn!(session = %id, error = %e, "profile stamp failed");
        }
        // Persist the opened folder so resuming after a restart re-opens the
        // same tree; best-effort for the same reason as the profile stamp.
        if let Some(root) = workspace.as_deref()
            && let Err(e) = self
                .store
                .set_session_workspace(&id, &root.display().to_string())
        {
            tracing::warn!(session = %id, error = %e, "workspace stamp failed");
        }
        self.entries.lock().await.insert(
            id.clone(),
            self.make_entry(
                agent,
                approval_pending,
                ledger,
                light,
                escalate_pending,
                key,
                workspace,
            ),
        );
        // Announce EVERY birth from the one place sessions are born, so the
        // session rail learns about code-plan/background/http sessions live —
        // `turn.started` only covers the prompt.submit path.
        //
        // Every birth, deliberately: `regent code --yes` builds its auto-approve
        // allow-list from these, so withholding the plan/execute births would
        // strand an unattended run on the deacon's 120s approval timeout. What
        // clients need is the ABILITY to tell a user's chat from the agent's own
        // child — hence `source`, which a display surface filters on (the
        // desktop rail does) while the CLI keeps seeing all of them.
        let notification = crate::domain::entities::RpcNotification::new(
            "session.created",
            serde_json::json!({
                "session_id": id.to_string(),
                "source": super::build::source_of(kind, key),
            }),
        );
        if let Ok(line) = serde_json::to_string(&notification) {
            self.out_tx.send(line).ok();
        }
        Ok(id)
    }
}

#[cfg(test)]
#[path = "tests/session_ctx.rs"]
mod tests;

#[cfg(test)]
#[path = "tests/session_sandbox.rs"]
mod sandbox_tests;
