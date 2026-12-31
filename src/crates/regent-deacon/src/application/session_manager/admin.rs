//! The in-process `regent` admin tool's dispatch path: `install_admin` wires the
//! self-handle + deps, and `run_admin_command` runs one deacon RPC through a
//! throwaway dispatcher over a local channel — no second deacon, no store
//! deadlock. What the agent may run there is `domain::admin_policy`'s call.

use super::SessionManager;
use crate::application::dispatcher::Dispatcher;
use crate::domain::admin_policy::Caller;
use crate::domain::entities::RpcRequest;
use regent_cron::JobRepository;
use regent_speech::HttpExecutor;
use serde_json::{Value, json};
use std::sync::{Arc, Weak};
use std::time::Duration;

/// Extra dependencies the in-process `regent` admin tool needs to build a
/// dispatcher (cron jobs, the config snapshot, the speech executor). Installed
/// once at the composition root via [`SessionManager::install_admin`].
#[derive(Default)]
pub struct AdminDeps {
    pub cron: Option<Arc<dyn JobRepository>>,
    pub config: Option<crate::domain::config::DeaconConfig>,
    pub speech: Option<Arc<dyn HttpExecutor>>,
    /// For the agent's read-only `gatekeeper.status`.
    pub gatekeeper: Option<Arc<crate::application::gatekeeper_runtime::GatekeeperRuntime>>,
}

impl SessionManager {
    /// Installs the self-handle + admin deps so the in-process `regent` tool can
    /// route commands through this manager's dispatcher. Composition root only;
    /// idempotent (a second call is ignored).
    pub fn install_admin(self: &Arc<Self>, deps: AdminDeps) {
        let _ = self.self_ref.set(Arc::downgrade(self));
        let _ = self.admin.set(deps);
    }

    /// Runs one admin command (a deacon RPC `method` + `params`) in-process by
    /// dispatching it through a throwaway [`Dispatcher`] over a local channel —
    /// no second deacon, no store deadlock. The dispatcher is built as the
    /// agent's, so `admin_policy` refuses what the agent may not run: the live
    /// turn, the approval channel, owner-only config, and — when `untrusted`
    /// (the session's messages come from outside users) — anything but reads.
    /// Returns the RPC `result` value, or the dispatcher's error message.
    pub async fn run_admin_command(
        &self,
        method: &str,
        params: Value,
        untrusted: bool,
    ) -> Result<Value, String> {
        self.run_as(Caller::Agent { untrusted }, method, params)
            .await
    }

    /// A step the owner said yes to on a card. Never for a method or a target
    /// that a model chose.
    pub(crate) async fn run_as_owner(&self, method: &str, params: Value) -> Result<Value, String> {
        self.run_as(Caller::Owner, method, params).await
    }

    async fn run_as(&self, caller: Caller, method: &str, params: Value) -> Result<Value, String> {
        let Some(this) = self.self_ref.get().and_then(Weak::upgrade) else {
            return Err("admin dispatcher is not installed".to_owned());
        };
        let deps = self.admin.get();
        let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel::<String>();
        let mut dispatcher = Dispatcher::new(this, tx).called_by(caller);
        if let Some(cron) = deps.and_then(|d| d.cron.clone()) {
            dispatcher = dispatcher.with_cron(cron);
        }
        if let Some(config) = deps.and_then(|d| d.config.clone()) {
            dispatcher = dispatcher.with_config(config);
        }
        if let Some(speech) = deps.and_then(|d| d.speech.clone()) {
            dispatcher = dispatcher.with_speech_executor(speech);
        }
        if let Some(gatekeeper) = deps.and_then(|d| d.gatekeeper.clone()) {
            dispatcher = dispatcher.with_gatekeeper(gatekeeper);
        }
        let request = RpcRequest {
            jsonrpc: "2.0".to_owned(),
            method: method.to_owned(),
            params,
            id: Some(json!(1)),
        };
        // Some handlers stream progress notifications before the final response;
        // skip lines without an `id` (notifications) and take the response.
        let drive = async {
            dispatcher.handle(request).await;
            while let Some(line) = rx.recv().await {
                let value: Value = match serde_json::from_str(&line) {
                    Ok(v) => v,
                    Err(_) => continue,
                };
                if value.get("id").is_none() {
                    continue; // a notification — not our response
                }
                if let Some(result) = value.get("result") {
                    return Ok(result.clone());
                }
                let message = value
                    .get("error")
                    .and_then(|e| e.get("message"))
                    .and_then(Value::as_str)
                    .unwrap_or("admin command failed")
                    .to_owned();
                return Err(message);
            }
            Err("no response from dispatcher".to_owned())
        };
        match tokio::time::timeout(Duration::from_secs(120), drive).await {
            Ok(outcome) => outcome,
            Err(_) => Err(format!("'{method}' timed out")),
        }
    }
}
