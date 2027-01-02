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
use crate::domain::ledger::{Ledger, Segment};
#[cfg(test)]
use approval::{ConfigGatedApprover, env_auto_approver};
pub(super) use asking::Asking;
use regent_agent::Agent;
use regent_kernel::SessionId;
use regent_tools::ToolCatalog;
use std::path::{Path, PathBuf};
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
/// One rule for the two paths that build a session's catalog: a new chat and
/// one that is opened again. The second had no `ask_user` until 2026-12-28.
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
        SessionKind::CodePlan
            | SessionKind::CodeExecute
            | SessionKind::CodeTask
            | SessionKind::Chat
    ) && !super::guest::guest(key)
        && !answers_itself
    {
        regent_tools::register_ask_user_tool(catalog).map_err(DeaconError::Core)?;
    }
    Ok(())
}

impl SessionManager {
    /// Which folder the session works in, as the last words of its instructions.
    /// Whose computer it is not has no business knowing its folders.
    pub(super) fn tell_the_folder(
        &self,
        ledger: &mut Ledger,
        key: Option<&str>,
        workspace: Option<&Path>,
    ) {
        if key.is_none() {
            let folder = tool_ctx::resolve_cwd(&self.cwd, workspace);
            let line = super::prompt_lines::folder_line(&folder);
            ledger.push(Segment::tier0("folder_line", line));
        }
    }

    /// A background worker's tool calls are its job's progress (T1).
    pub(super) fn report_steps(
        &self,
        catalog: &mut ToolCatalog,
        sid: &Arc<OnceLock<String>>,
        workspace: Option<&Path>,
    ) {
        let root = tool_ctx::resolve_cwd(&self.cwd, workspace);
        let (sid, jobs, out) = (Arc::clone(sid), self.jobs(), self.out_tx.clone());
        let hook = super::job_hook::JobHook::new(sid, jobs, root, self.jobs_dir(), out);
        catalog.add_hook(Arc::new(hook));
    }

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
            let job = kind == SessionKind::Background;
            self.approval_handler(&sid_cell, &approval_pending, key, job)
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
        let overlay = skill_overlay.as_deref();
        let (mut catalog, review_catalog, mut ledger) = self
            .make_catalogs_and_prompt(&provider, &sid_cell, key, overlay, light, kind)
            .await?;
        // A plan only reads and a check edits nothing: the other tools are
        // absent from the catalog, not merely discouraged by the prompt.
        let phase = match kind {
            SessionKind::CodePlan => regent_code::Phase::Plan,
            SessionKind::CodeCheck => regent_code::Phase::Check,
            _ => regent_code::Phase::Execute,
        };
        if phase != regent_code::Phase::Execute {
            // names() not definitions(): the allow-list must see deferred
            // tools too, or they'd be dropped instead of un-deferred.
            catalog.restrict_to(&regent_code::plan_toolset(phase, &catalog.names()));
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
        if matches!(kind, SessionKind::CodeExecute | SessionKind::CodeTask) {
            // It is the coding task already, and asked for another one.
            catalog.disable(&["code_task".to_owned()]);
            regent_tools::register_todo_tool(&mut catalog).map_err(DeaconError::Core)?;
            regent_code::wrap_diagnostics(
                &mut catalog,
                &tool_ctx::resolve_cwd(&self.cwd, workspace.as_deref()),
                self.terminal_backend(&sid_cell)
                    .map_err(DeaconError::Core)?,
            );
        }
        if kind == SessionKind::Background {
            self.report_steps(&mut catalog, &sid_cell, workspace.as_deref());
        }
        self.tell_the_folder(&mut ledger, key, workspace.as_deref());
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
        let agent = self.with_learning(agent, kind, key, review_catalog);

        let id = agent.session_id().clone();
        let _ = sid_cell.set(id.to_string());
        // Which profile it is resumed on (ADR-038): stamp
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
            self.make_entry(agent, approval_pending, ledger, light, key, workspace),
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
