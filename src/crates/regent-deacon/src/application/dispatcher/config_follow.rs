//! Follows config.yaml saved by ANOTHER process (T4 step 5). The App, the CLI
//! and the voice server each run their own deacon, and a reload used to stay
//! inside the one that took the `config.set`: switch the model in the TUI and
//! the App kept the old one until it restarted. Each request, turn start and
//! model call now costs one stat; when the mtime moved the file is loaded the
//! way boot loads it and applied the way a `config.set` here is. The same
//! pattern the Gatekeeper layer uses (`gatekeeper_runtime.rs`).

use super::Dispatcher;
use crate::domain::config::DeaconConfig;
use crate::infra::config_loader::load_config;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::SystemTime;

pub(super) struct ConfigFile {
    home: PathBuf,
    /// The mtime last applied, by this process or followed from another. Held
    /// across a whole follow (stat, load, apply) and a whole apply here, so
    /// the two never interleave (critic M2).
    seen: Mutex<Option<SystemTime>>,
}

impl ConfigFile {
    pub(super) fn lock(&self) -> MutexGuard<'_, Option<SystemTime>> {
        self.seen.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// config.yaml's mtime now: what an apply here just wrote.
    // ponytail: a foreign save landing between our write and this stat is
    // missed until the file moves again; a content hash would close it.
    pub(super) fn mtime(&self) -> Option<SystemTime> {
        modified(&self.home)
    }

    /// The Regent home whose config.yaml this follows.
    pub(super) fn home(&self) -> &Path {
        &self.home
    }

    /// The config.yaml at `home` changed since `seen`: loaded and checked
    /// like a write, else `None`. A file that does not load keeps the running
    /// config (logged): a half-saved hand edit must not drop routing.
    fn changed(&self, seen: &mut Option<SystemTime>) -> Option<DeaconConfig> {
        let now = modified(&self.home)?;
        if seen.replace(now) == Some(now) {
            return None;
        }
        let loaded = load_config(&self.home).map_err(|e| e.to_string());
        match loaded.and_then(|cfg| cfg.agents_defaults.validate().map(|()| cfg)) {
            Ok(cfg) => Some(cfg),
            Err(error) => {
                tracing::warn!(%error, "config.yaml changed but does not load; keeping the running config");
                None
            }
        }
    }
}

fn modified(home: &Path) -> Option<SystemTime> {
    std::fs::metadata(home.join("config.yaml"))
        .and_then(|m| m.modified())
        .ok()
}

impl Dispatcher {
    /// Follows `home`'s config.yaml from now on; the version on disk now is
    /// the one this process booted from.
    #[must_use]
    pub fn with_config_file(mut self, home: PathBuf) -> Self {
        let _ = self.sessions.connector_home.set(home.clone());
        let seen = Mutex::new(modified(&home));
        self.follow = Some(ConfigFile { home, seen });
        self
    }

    /// Lets every turn (and every model call inside one) follow the file too,
    /// not only requests to this dispatcher: HTTP and background turns never
    /// pass through `handle`.
    pub fn follow_on_turns(self: &Arc<Self>) {
        let this = Arc::downgrade(self);
        self.sessions
            .install_config_follow(Arc::new(move |keys_changed| {
                if let Some(this) = this.upgrade() {
                    this.follow_config_file();
                    if keys_changed {
                        this.reapply_config();
                    }
                }
            }));
    }

    /// Applies config.yaml when another process changed it. A new main model
    /// re-points the active one too, as `config.set agents_defaults.primary`
    /// does: chat resolves through the active model, which would otherwise
    /// keep naming the old one.
    pub fn follow_config_file(&self) {
        let Some(follow) = &self.follow else {
            return;
        };
        let mut seen = follow.lock();
        let Some(cfg) = follow.changed(&mut seen) else {
            return;
        };
        let before = self
            .config_snapshot()
            .and_then(|c| c.agents_defaults.primary);
        let model = cfg
            .agents_defaults
            .primary
            .as_ref()
            .filter(|p| before.as_ref() != Some(*p))
            .map(|p| format!("{}/{}", p.provider, p.model));
        tracing::info!("config.yaml changed in another process; applied");
        self.apply_held(cfg, model);
    }
}

#[cfg(test)]
#[path = "config_follow_tests.rs"]
mod tests;
