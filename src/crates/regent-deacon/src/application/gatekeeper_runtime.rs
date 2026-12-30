//! The deacon's Gatekeeper layer: one instance per deacon, built from
//! `gatekeeper:` at boot and re-pointed on every config change. Within a
//! process every decision shares one breaker and rate limit. Across processes
//! (the App's deacon and the CLI's are separate) the daily budget is shared
//! through the ledger in `state.db`, which the budget reads before each call,
//! and mode, consent and routes through `config.yaml`, re-read when it changes.

use crate::domain::config::{DeaconConfig, GatekeeperConfig};
use crate::infra::gatekeeper_ledger::{LocalClock, StoreLedger, local_midnight_epoch};
use regent_gatekeeper::{
    BackendId, DecisionBackend, Gatekeeper, JsonHttp, LocalBackend, Settings, SystemOneBackend,
};
use regent_store::Store;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, RwLock};
use std::time::SystemTime;

pub struct GatekeeperRuntime {
    gatekeeper: Gatekeeper,
    ledger: Arc<StoreLedger>,
    http: Arc<dyn JsonHttp>,
    /// The section as last applied — what status reports, never a boot-time
    /// snapshot that goes stale.
    config: RwLock<GatekeeperConfig>,
    /// The config.yaml this process boots from, and the mtime last applied.
    file: Option<PathBuf>,
    seen: Mutex<Option<SystemTime>>,
}

impl GatekeeperRuntime {
    /// Builds the layer from config. Today's spend is read back from the
    /// ledger so a restart can't reset the daily cap, and rows past
    /// `retention_days` are purged.
    #[must_use]
    pub fn new(cfg: &GatekeeperConfig, store: Arc<Store>, http: Arc<dyn JsonHttp>) -> Self {
        let spent_today = store
            .gatekeeper_stats_since(local_midnight_epoch())
            .map(|s| s.spent_usd)
            .unwrap_or(0.0);
        let ledger = Arc::new(StoreLedger::new(store, cfg.retention_days));
        ledger.purge_if_due();
        let gatekeeper = Gatekeeper::new(
            settings_from(cfg),
            backends_from(cfg, &http),
            Arc::clone(&ledger) as _,
            Arc::new(LocalClock),
            spent_today,
        );
        Self {
            gatekeeper,
            ledger,
            http,
            config: RwLock::new(cfg.clone()),
            file: None,
            seen: Mutex::new(None),
        }
    }

    /// Live apply after a validated config write. Routes (and their
    /// breakers) are rebuilt only when the routes changed: every config.set
    /// lands here, and an unrelated one must not re-arm a paused dead route.
    pub fn apply(&self, cfg: &GatekeeperConfig) {
        // An invalid section built no routes, so fixing it rebuilds them even
        // when the routes themselves did not change.
        let routes_changed = {
            let old = self.config.read().unwrap();
            old.backends != cfg.backends || old.validate().is_err()
        };
        if routes_changed {
            self.gatekeeper
                .reconfigure(settings_from(cfg), backends_from(cfg, &self.http));
        } else {
            self.gatekeeper.update_settings(settings_from(cfg));
        }
        if self.config.read().unwrap().retention_days != cfg.retention_days {
            self.ledger.set_retention(cfg.retention_days);
        }
        *self.config.write().unwrap() = cfg.clone();
    }

    /// Follows `file`: the App's deacon and the CLI's are separate processes,
    /// and `regent gatekeeper off` in one must reach the other while it runs
    /// (critic round 2 #7). The version on disk now is the one booted from.
    #[must_use]
    pub fn with_config_file(mut self, file: PathBuf) -> Self {
        *self.seen.get_mut().unwrap() = modified(&file);
        self.file = Some(file);
        self
    }

    /// Where decisions are logged: for the ledger, `why` and the report.
    #[must_use]
    pub fn store(&self) -> Arc<Store> {
        self.ledger.store()
    }

    /// The section as last applied, after following any change on disk.
    #[must_use]
    pub fn config(&self) -> GatekeeperConfig {
        self.refresh();
        self.config.read().unwrap().clone()
    }

    /// The layer, after following any change on disk. Every status, test and
    /// decision goes through here, so none of them acts on a stale mode.
    #[must_use]
    pub fn gatekeeper(&self) -> &Gatekeeper {
        self.refresh();
        &self.gatekeeper
    }

    /// One stat per call; the file is read only when its mtime moved. A file
    /// that no longer parses turns the layer off: nothing leaves the machine
    /// while the owner's intent is unclear.
    fn refresh(&self) {
        let Some(file) = &self.file else { return };
        let Some(now) = modified(file) else { return };
        if self.seen.lock().unwrap().replace(now) == Some(now) {
            return;
        }
        let parsed = std::fs::read_to_string(file)
            .ok()
            .and_then(|raw| serde_yaml::from_str::<DeaconConfig>(&raw).ok());
        match parsed {
            Some(cfg) => self.apply(&cfg.gatekeeper),
            None => {
                tracing::warn!("config.yaml no longer parses; the Gatekeeper layer is off");
                let mut off = self.config.read().unwrap().clone();
                off.mode = regent_gatekeeper::Mode::Off;
                self.apply(&off);
            }
        }
    }
}

fn modified(file: &std::path::Path) -> Option<SystemTime> {
    std::fs::metadata(file).and_then(|m| m.modified()).ok()
}

/// A section that fails validation (a hand edit) runs the layer OFF rather
/// than trusting it: config writes can't produce one, and off is today.
fn settings_from(cfg: &GatekeeperConfig) -> Settings {
    if let Err(error) = cfg.validate() {
        tracing::error!(%error, "gatekeeper config is invalid; the layer stays off");
        return Settings::default();
    }
    Settings {
        mode: cfg.mode,
        consent: cfg.may_ask(),
        daily_budget_usd: cfg.daily_budget_usd,
        rate_limit_per_min: cfg.rate_limit_per_min,
        keep_state_locally: cfg.keep_state_locally,
    }
}

fn backends_from(
    cfg: &GatekeeperConfig,
    http: &Arc<dyn JsonHttp>,
) -> Vec<Arc<dyn DecisionBackend>> {
    if cfg.validate().is_err() {
        return Vec::new();
    }
    cfg.backends
        .iter()
        .map(|b| {
            let mut keys = vec![b.api_key_env.clone()];
            // The dedicated OpenRouter key is optional; the chat key covers it.
            if b.kind == BackendId::OpenRouter && b.api_key_env != "OPENROUTER_API_KEY" {
                keys.push("OPENROUTER_API_KEY".to_owned());
            }
            let base = Some(b.base_url.as_str()).filter(|u| !u.trim().is_empty());
            if b.kind == BackendId::Local {
                let local = LocalBackend::new(base, &b.model, Arc::clone(http));
                return Arc::new(local) as Arc<dyn DecisionBackend>;
            }
            Arc::new(SystemOneBackend::new(
                b.kind,
                base,
                &b.model,
                keys,
                Arc::clone(http),
            )) as Arc<dyn DecisionBackend>
        })
        .collect()
}

#[cfg(test)]
#[path = "tests/gatekeeper_runtime.rs"]
mod tests;
