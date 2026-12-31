//! Dispatcher wiring: config snapshot/apply and the `with_*` builders.
//! Split from `dispatcher/mod.rs` (file-size rule).

use crate::application::session_manager::SessionManager;
use crate::domain::admin_policy::{Caller, refusal};
use crate::domain::config::DeaconConfig;
use crate::domain::contracts::OutboundTx;
use crate::domain::entities::{RpcNotification, RpcRequest, RpcResponse, err_response};
use regent_cron::JobRepository;
use regent_speech::HttpExecutor;
use serde_json::Value;
use std::sync::{Arc, RwLock};

#[path = "gateway_ops.rs"]
mod gateway_ops;

/// Called with the freshly-validated config after every successful
/// `config.set` / `env.set` so runtime routing (provider registry, chain,
/// keys) applies changes to the NEXT session without a restart.
pub type ConfigReload = Arc<dyn Fn(&DeaconConfig) + Send + Sync>;

pub struct Dispatcher {
    pub(super) sessions: Arc<SessionManager>,
    pub(super) out_tx: OutboundTx,
    /// Cron job store (None until the composition root wires it).
    pub(super) cron_repo: Option<Arc<dyn JobRepository>>,
    /// The config snapshot: refreshed by `config.set` and `config_follow`.
    pub(super) config: RwLock<Option<DeaconConfig>>,
    /// HTTP executor for the speech backends (None until wired); enables
    /// `voice.test` and the live transcribe/synthesize path.
    pub(super) speech_exec: Option<Arc<dyn HttpExecutor>>,
    /// Live-reload hook (None until the composition root wires it).
    pub(super) reload: Option<ConfigReload>,
    /// config.yaml followed for saves by another process (`config_follow`).
    pub(super) follow: Option<super::config_follow::ConfigFile>,
    /// Every open terminal (ADR-044); owned here, so closing a chat keeps it.
    pub(super) ptys: Arc<crate::application::pty::PtyRegistry>,
    /// Background update checker (None until wired). Only ever read here — the
    /// checker fetches on its own detached loop; the RPC surface reads its
    /// cached verdict (ADR-041, Phase 0).
    pub(super) update: Option<Arc<crate::infra::update_check::UpdateChecker>>,
    /// The Gatekeeper layer (None until the composition root wires it).
    pub(super) gatekeeper: Option<Arc<crate::application::gatekeeper_runtime::GatekeeperRuntime>>,
    /// The owner's chats in Claude Code and Codex. `None` until the
    /// composition root says where they are, so no test can reach real ones.
    pub(super) chats: Option<regent_import::Importer>,
    /// The owner (a client) unless built by the agent's `regent` tool — then
    /// `handle` refuses what `admin_policy` says the agent may not run.
    pub(super) caller: Caller,
}

impl Dispatcher {
    #[must_use]
    pub fn new(sessions: Arc<SessionManager>, out_tx: OutboundTx) -> Self {
        Self {
            sessions,
            out_tx,
            cron_repo: None,
            config: RwLock::new(None),
            speech_exec: None,
            reload: None,
            follow: None,
            ptys: Arc::default(),
            update: None,
            gatekeeper: None,
            chats: None,
            caller: Caller::Owner,
        }
    }

    /// Config snapshot for read handlers (clone-out keeps handler code simple).
    pub(super) fn config_snapshot(&self) -> Option<DeaconConfig> {
        self.config.read().unwrap().clone()
    }

    /// Refresh the snapshot + fire the live-reload hook (config.set/env.set).
    /// Bumping the routing epoch marks every OPEN session's provider stale, so
    /// the change reaches their next turn — not just new sessions.
    pub(super) fn apply_config(&self, config: DeaconConfig) {
        self.apply_config_and_model(config, None);
    }

    /// [`Self::apply_config`], re-pointing the active model to `model` too.
    /// It holds the followed file's lock throughout, so following another
    /// process's save never interleaves with it (critic M2).
    pub(super) fn apply_config_and_model(&self, config: DeaconConfig, model: Option<String>) {
        let seen = self.follow.as_ref().map(|follow| (follow, follow.lock()));
        self.apply_held(config, model);
        if let Some((follow, mut seen)) = seen {
            *seen = follow.mtime();
        }
    }

    /// The apply itself, the file's lock already held. The routing reloads
    /// before the model moves, and the epoch is bumped once after both, so a
    /// running job never builds the new model on the old routing (critic M1).
    pub(super) fn apply_held(&self, config: DeaconConfig, model: Option<String>) {
        if let Some(reload) = &self.reload {
            reload(&config);
        }
        // Auto mode is a live flag shared by every session's approval handler
        // — store it here so `config.set tools.auto_approve` applies to open
        // sessions immediately, no restart or new session needed.
        self.sessions.set_asking(&config.tools);
        // A tool that is switched off is off in open chats too.
        self.sessions.switch_off(config.tools.disabled.clone());
        // Live too. The learning loop's reaches chats that start from now on.
        self.sessions.set_side_models(&config.model);
        self.sessions.set_gateway_model(config.gateway.own_model());
        self.sessions.set_thinking(&config);
        self.sessions.set_limits(&config);
        // The Gatekeeper layer re-points live too: mode, consent, routes, cap.
        if let Some(gatekeeper) = &self.gatekeeper {
            gatekeeper.apply(&config.gatekeeper);
        }
        // Where commands run: each session rebuilds before its next command.
        if let Some(sandbox) = self.sessions.sandbox_host() {
            sandbox.apply(&config.sandbox);
        }
        *self.config.write().unwrap() = Some(config);
        match model {
            Some(model) if !self.sessions.keeps_model() => self.sessions.set_model(model),
            _ => self.sessions.bump_routing(),
        }
    }

    /// Re-fires the reload hook with the CURRENT config — used by `env.set`,
    /// where the config file didn't change but key resolution must re-run.
    pub(super) fn reapply_config(&self) {
        if let (Some(reload), Some(cfg)) = (&self.reload, self.config.read().unwrap().as_ref()) {
            reload(cfg);
        }
        self.sessions.bump_routing();
    }

    #[must_use]
    pub fn with_reload(mut self, reload: ConfigReload) -> Self {
        self.reload = Some(reload);
        self
    }

    #[must_use]
    pub fn with_cron(mut self, repo: Arc<dyn JobRepository>) -> Self {
        self.cron_repo = Some(repo);
        self
    }

    #[must_use]
    pub fn with_config(mut self, config: DeaconConfig) -> Self {
        self.config = RwLock::new(Some(config));
        self
    }

    #[must_use]
    pub fn with_speech_executor(mut self, exec: Arc<dyn HttpExecutor>) -> Self {
        self.speech_exec = Some(exec);
        self
    }

    #[must_use]
    pub fn with_gatekeeper(
        mut self,
        runtime: Arc<crate::application::gatekeeper_runtime::GatekeeperRuntime>,
    ) -> Self {
        self.gatekeeper = Some(runtime);
        self
    }

    #[must_use]
    pub fn with_chats(mut self, chats: regent_import::Importer) -> Self {
        self.chats = Some(chats);
        self
    }

    /// Marks this dispatcher as driven by the agent's `regent` tool, so
    /// `admin_policy` decides what it may run. `untrusted` = the calling
    /// session's messages come from outside users.
    #[must_use]
    pub fn as_agent(self, untrusted: bool) -> Self {
        self.called_by(crate::domain::admin_policy::Caller::Agent { untrusted })
    }

    #[must_use]
    pub(crate) fn called_by(mut self, caller: crate::domain::admin_policy::Caller) -> Self {
        self.caller = caller;
        self
    }

    #[must_use]
    pub fn with_update_checker(
        mut self,
        checker: Arc<crate::infra::update_check::UpdateChecker>,
    ) -> Self {
        self.update = Some(checker);
        self
    }

    /// Whether this caller may not use the method; it has been told why.
    pub(super) fn refused(&self, req: &RpcRequest) -> bool {
        let Some(reason) = refusal(self.caller, &req.method) else {
            return false;
        };
        tracing::warn!(method = %req.method, "agent admin command refused");
        self.send(err_response(req.id.clone(), -32001, reason));
        true
    }

    pub(super) fn unknown_method(&self, req: RpcRequest) {
        let why = format!("method not found: {}", req.method);
        self.send(err_response(req.id, -32601, why));
    }

    pub(super) fn send(&self, resp: RpcResponse) {
        if let Ok(line) = serde_json::to_string(&resp) {
            self.out_tx.send(line).ok();
        }
    }

    pub(super) fn notify(&self, method: &str, params: Value) {
        if let Ok(line) = serde_json::to_string(&RpcNotification::new(method, params)) {
            self.out_tx.send(line).ok();
        }
    }
}
