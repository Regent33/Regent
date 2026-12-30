//! Part H Task 6: where a session's commands run. The deacon installs one
//! [`SandboxHost`]; every session's terminal (its delegates' too) runs in the
//! session's own sandbox, unless the owner named another backend
//! (`REGENT_TERMINAL_BACKEND=docker:…` / `ssh:…`).

use super::SessionManager;
use regent_kernel::{RegentError, SessionId};
use regent_sandbox::{SessionTrust, Tier, Wrap};
use regent_tools::{SandboxHost, SandboxedBackend, TerminalBackend, terminal_backend_from_env};
use std::sync::{Arc, OnceLock};

impl SessionManager {
    /// The deacon's sandbox (composition root, before any session).
    /// Idempotent: a second call is ignored.
    pub fn install_sandbox(&self, host: Arc<SandboxHost>) {
        host.keep_builds_with(Arc::new(crate::application::dispatcher::keep_build_folder));
        let _ = self.sandbox.set(host);
    }

    #[must_use]
    pub fn sandbox_host(&self) -> Option<Arc<SandboxHost>> {
        self.sandbox.get().cloned()
    }

    /// The terminal backend for the session whose id lands in `sid_cell`.
    /// Without an installed sandbox (tests that don't ask for one) it is
    /// what the environment names, as before Part H.
    pub(super) fn terminal_backend(
        &self,
        sid_cell: &Arc<OnceLock<String>>,
    ) -> Result<Arc<dyn TerminalBackend>, RegentError> {
        let named = named_backend();
        match self.sandbox.get() {
            Some(host) if !named => Ok(Arc::new(SandboxedBackend::new(
                Arc::clone(host),
                Arc::clone(sid_cell),
            ))),
            _ => terminal_backend_from_env(),
        }
    }
}

impl SessionManager {
    /// The core tools for unattended work outside a session (the board): its
    /// terminal in a sandbox of its own, kept under `key`, and without what
    /// the owner turned off (`tools.disabled`).
    pub fn core_catalog_for(&self, key: &str) -> Result<regent_tools::ToolCatalog, RegentError> {
        let cell = Arc::new(OnceLock::from(key.to_owned()));
        let terminal = self.terminal_backend(&cell)?;
        let mut catalog = regent_tools::application::registry::core_catalog_with_terminal(terminal);
        catalog.follow(&self.switches);
        Ok(catalog)
    }

    /// The session's sandbox for Regent's own git (CR3's seam: the git panel,
    /// the coding harness's checkpoint, a job's git base), built if it isn't
    /// yet. `None` runs git on the host under CR3's guards: the sandbox is
    /// off, the session's tier refused (nothing ran sandboxed to plant
    /// anything), or it is the VM, whose Linux git takes no cmd.exe line.
    pub async fn session_sandbox(&self, sid: &SessionId) -> Option<Arc<dyn Wrap>> {
        let host = self.sandbox.get()?;
        let (workspace, external) = {
            let entries = self.entries.lock().await;
            let entry = entries.get(sid)?;
            let workspace = entry.workspace.clone().unwrap_or_else(|| self.cwd.clone());
            (workspace, entry.conversation_key.is_some())
        };
        // Git uses only the native wrapper. Never start a VM on the owner's
        // project for a chat session. Its terminal sees only its own artifacts.
        if external || regent_tools::sandbox_enabled() {
            return None;
        }
        let trust = SessionTrust::Local;
        match host.sandbox(&sid.to_string(), trust, &workspace).await {
            Ok(Some(sandbox)) if sandbox.tier() == Tier::Native => Some(sandbox),
            Ok(_) => None,
            Err(why) => {
                tracing::info!(session = %sid, %why, "git runs on the host: no sandbox here");
                None
            }
        }
    }

    /// Lets go of the sandboxes of sessions idle past
    /// [`regent_tools::infra::sandboxed::IDLE_RELEASE`] (the idle sweep).
    pub fn release_idle_sandboxes(&self) {
        if let Some(host) = self.sandbox.get() {
            host.release_idle(regent_tools::infra::sandboxed::IDLE_RELEASE);
        }
    }
}

fn named_backend() -> bool {
    std::env::var("REGENT_TERMINAL_BACKEND").is_ok_and(|b| !matches!(b.trim(), "" | "local"))
}

impl SessionManager {
    /// A session prompt is frozen. Name the initial shell and tell the model
    /// to follow later results when the owner switches tiers.
    pub(super) async fn vm_prompt(&self, external: bool) -> &'static str {
        let Some(host) = self.sandbox.get() else {
            return "";
        };
        if named_backend() {
            return "";
        }
        let trust = if external || regent_tools::sandbox_enabled() {
            SessionTrust::ChatPlatform
        } else {
            SessionTrust::Local
        };
        let status = host.vm_status_async().await;
        if regent_sandbox::pick(trust, &status, host.native(), host.policy().owner_setting())
            == Ok(Tier::Vm)
        {
            "\n\nThe terminal starts in a Linux VM. Use /bin/sh, read the project in /work, and write temporary files in /tmp. Use authorized file tools for persistent edits. Follow the sandbox details in later results if settings change."
        } else {
            ""
        }
    }
}
