//! Session create/resume: build (or replay) an Agent, wire its approval handler,
//! delta sink, and review fork, then register it. `create_session_keyed`'s
//! `plan_mode` flag strips the catalog to the read-only subset for the
//! `code.plan` phase, so that turn physically cannot edit.

use super::SessionManager;
use super::compact::Opened;
use super::hooks::ApprovalTx;
use crate::domain::errors::DeaconError;
use regent_agent::Agent;
use regent_kernel::SessionId;
use std::sync::{Arc, OnceLock};
use tokio::sync::Mutex;

/// What a session is being born for. `CodePlan` restricts the catalog to the
/// read-only subset (the turn physically cannot edit); `CodeExecute` wraps the
/// editing tools with edit-time diagnostics; `CodeTask` is the same for a task
/// a chat handed over (ADR-057); `CodeCheck` looks at big work of another one
/// and can run it, not edit it (ADR-067); `Chat` is everything else.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum SessionKind {
    Chat,
    CodePlan,
    CodeExecute,
    CodeTask,
    CodeCheck,
    /// A detached autonomous job (`background_task`): chat-shaped catalog,
    /// but agentic by nature — never routed to the `light` profile (ADR-038
    /// P1), and no `ask_user` (nobody is present to answer).
    Background,
    /// A job from the schedule (`scheduled.rs`): like `Background`, but nobody
    /// can be asked for permission either.
    Scheduled,
}

impl SessionManager {
    pub async fn create_session(&self) -> Result<SessionId, DeaconError> {
        self.create_session_with_workspace(None).await
    }

    /// Desktop's per-session workspace entry point: the session's tools run in
    /// `workspace` (jailed to it) instead of the deacon's own cwd. `None` is
    /// the historical behavior every other caller keeps.
    pub async fn create_session_with_workspace(
        &self,
        workspace: Option<std::path::PathBuf>,
    ) -> Result<SessionId, DeaconError> {
        self.create_session_keyed(None, SessionKind::Chat, None, workspace)
            .await
    }

    /// One autonomous turn on a fresh full-toolset session — the
    /// `background_task` tool's detached job. The caller isn't waiting on it;
    /// clients ignore its streamed deltas via their session-id filters.
    /// `on_session` is called with the detached session's id as soon as it
    /// exists, before the turn runs. The job ledger uses it to record where the
    /// work is happening — that transcript is the evidence behind any later
    /// claim about the job, and without it a job row points at nothing.
    ///
    /// `workspace` is the folder the parent session opened. The worker is born
    /// in it (and jailed to it) exactly as a chat opened on that folder would
    /// be; `None` keeps the deacon's cwd. Born without it, a worker started
    /// from a project chat ran in `$REGENT_HOME/artifacts` and reached the
    /// real project only through the shell (2026-11-19).
    ///
    /// `parent` is the session that started it. From a call, the job sees what
    /// that call was shown and no more (`catalogs::screen_of`).
    pub async fn run_detached_task(
        &self,
        task: &str,
        workspace: Option<std::path::PathBuf>,
        parent: Option<String>,
        on_session: impl AsyncFnOnce(&SessionId),
    ) -> Result<String, DeaconError> {
        let born = self.create_session_keyed(None, SessionKind::Background, None, workspace);
        let session_id = super::catalogs::STARTED_BY.scope(parent, born).await?;
        on_session(&session_id).await;
        let asked = format!(
            "[Background job — no user is present to answer questions; work autonomously to completion. \
             After your last change look at the result as the user will see it, and compare it \
             with the task point by point. End with a concise report of what you produced, where \
             it lives, and what is still open.]\n\n{task}"
        );
        self.to_the_end(&session_id, self.go_on(&session_id, &asked, None))
            .await
    }

    pub async fn resume_session(&self, session_id: SessionId) -> Result<SessionId, DeaconError> {
        self.resume_session_keyed(session_id, None, SessionKind::Chat)
            .await
    }

    pub(super) async fn resume_session_keyed(
        &self,
        session_id: SessionId,
        key: Option<&str>,
        kind: SessionKind,
    ) -> Result<SessionId, DeaconError> {
        let job = kind == SessionKind::Background;
        // A live entry already owns the authoritative transcript and its
        // per-session turn mutex. Rebuilding here would replace that mutex and
        // let a resumed UI run a second turn concurrently against stale history.
        if self.entries.lock().await.contains_key(&session_id) {
            return Ok(session_id);
        }
        let session_id = match self.newest_of(session_id).await? {
            Opened::Live(id) => return Ok(id),
            Opened::Cold(id) => id,
        };

        let meta = self
            .store
            .session_meta(&session_id)
            .map_err(DeaconError::Store)?;
        let key = match key {
            Some(key) => Some(key.to_owned()),
            None => self.outside_key(&session_id, &meta.source)?,
        };
        let key = key.as_deref();

        let sid_cell: Arc<OnceLock<String>> = Arc::new(OnceLock::new());
        let _ = sid_cell.set(session_id.to_string());
        let approval_pending: Arc<Mutex<Option<ApprovalTx>>> = Arc::new(Mutex::new(None));
        let approval = self.approval_handler(&sid_cell, &approval_pending, key, job);
        let provider = self.provider_for(key);
        // Resume on the profile the session runs (ADR-038 P1): its stored
        // prompt owns a cache with these tools. Chats from before ADR-057 may
        // have been switched to the full one, and stay on it.
        let (profile, escalated) = self
            .store
            .session_profile(&session_id)
            .map_err(DeaconError::Store)?;
        let light = self.light_profile && !escalated && profile.as_deref() == Some("light");
        // Restore the folder this session opened, so a resumed coding session
        // keeps editing the same tree (and stays jailed to it) instead of
        // silently dropping back to the deacon's cwd.
        let workspace = self
            .store
            .session_workspace(&session_id)
            .map_err(DeaconError::Store)?
            .map(std::path::PathBuf::from);
        let (mut catalog, review_catalog, mut ledger) = self
            .make_catalogs_and_prompt(&provider, &sid_cell, key, None, light, kind)
            .await?;
        super::session_ctx::register_ask_user_if_askable(
            kind,
            key,
            self.chat_approver(key).is_some(),
            &mut catalog,
        )?;
        if job {
            self.report_steps(&mut catalog, &sid_cell, workspace.as_deref());
        }
        self.tell_the_folder(&mut ledger, key, workspace.as_deref());
        ledger.seal(&serde_json::to_string(&catalog.definitions()).unwrap_or_default());
        let system_prompt = ledger.render();
        let ctx = self.tool_context_for(&sid_cell, key, approval, workspace.as_deref());
        let agent = Agent::resume(
            Arc::clone(&provider),
            Arc::new(catalog),
            Arc::clone(&self.store),
            ctx,
            system_prompt,
            self.agent_config(kind, key, &sid_cell),
            session_id.clone(),
        )
        .map_err(DeaconError::Core)?
        .with_delta_sink(self.delta_sink(&sid_cell));
        let agent = self.with_learning(agent, kind, key, review_catalog);

        // Resume keeps the STORED prompt when it differs from a fresh render;
        // rebase the baseline onto the bytes the agent will actually send so a
        // legitimately different stored prompt never reads as a cache bust.
        ledger.rebase(agent.system_prompt());
        let entry = self.make_entry(agent, approval_pending, ledger, light, key, workspace);
        // Two callers can pass the fast-path check while the session is cold.
        // Whichever finishes first becomes authoritative; never replace it.
        self.entries
            .lock()
            .await
            .entry(session_id.clone())
            .or_insert(entry);
        Ok(session_id)
    }

    /// The conversation a session came from, when it came from outside. It
    /// keeps its limits wherever it is opened: resumed in the App without them,
    /// it stayed live with full trust, and the next message from the platform
    /// ran there. The chat gateway's own sessions aren't bound to a
    /// conversation, so its mark on them has to do.
    fn outside_key(&self, id: &SessionId, source: &str) -> Result<Option<String>, DeaconError> {
        let bound = self.store.conversation_of(id.as_str())?;
        Ok(bound.or_else(|| (source == "telegram").then(|| format!("telegram:{id}"))))
    }

    /// The session bound to `conversation_key`, creating + binding a fresh one
    /// when there's no binding (or the bound session is gone). Gives platform
    /// surfaces per-conversation continuity across messages.
    pub async fn ensure_keyed_session(
        &self,
        conversation_key: &str,
    ) -> Result<SessionId, DeaconError> {
        if let Some(stored) = self.store.conversation_session(conversation_key)? {
            let sid = SessionId::from_string(&stored);
            // Already live in memory → reuse it.
            if self.entries.lock().await.contains_key(&sid) {
                return Ok(sid);
            }
            // Bound but cold → resume it (also validates it still exists).
            let again = self.resume_session_keyed(sid, Some(conversation_key), SessionKind::Chat);
            if let Ok(resumed) = again.await {
                return Ok(resumed);
            }
            // Stale binding (session purged) → fall through and recreate.
        }
        self.fresh_keyed_session(conversation_key).await
    }

    /// Stops the turn running in `conversation_key`'s session; false when none is.
    pub async fn stop_keyed(&self, conversation_key: &str) -> bool {
        match self.store.conversation_session(conversation_key) {
            Ok(Some(id)) => self.interrupt(&SessionId::from_string(&id)).await,
            _ => false,
        }
    }

    /// A new session, and `conversation_key` goes on in it from here.
    pub async fn fresh_keyed_session(
        &self,
        conversation_key: &str,
    ) -> Result<SessionId, DeaconError> {
        let sid = self
            .create_session_keyed(Some(conversation_key), SessionKind::Chat, None, None)
            .await?;
        self.store
            .bind_conversation(conversation_key, &sid.to_string())?;
        Ok(sid)
    }
}
