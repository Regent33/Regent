//! `gatekeeper:` — the Gatekeeper layer's settings (ADR-047). Off by default,
//! owner-only (ADR-048), written through `gatekeeper.set`.
//!
//! Holds only what the shipped decisions read. Per-decision switches arrive
//! with their decisions: a `decisions.caution.mode: on` that does nothing
//! would tell the owner a check is running when none is.

pub use super::gatekeeper_decisions::{
    GatekeeperDecisions, SuperpowersDecision, TurnSetupDecision,
};
use super::gatekeeper_hosts::{is_https_or_loopback, is_loopback};
use regent_gatekeeper::{BackendId, Mode};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct GatekeeperConfig {
    /// off | shadow | on — the ceiling for every decision.
    pub mode: Mode,
    /// Set only by the App/CLI notice flow; any mode but off requires it,
    /// unless every route is on this computer.
    pub consent: bool,
    /// Primary first; the standby is used while the primary's breaker is open.
    pub backends: Vec<GatekeeperBackend>,
    pub daily_budget_usd: f64,
    pub rate_limit_per_min: u32,
    /// Debug only: keep the (already redacted) state in the local ledger.
    pub keep_state_locally: bool,
    pub retention_days: u32,
    /// Each decision's own switch, under `mode`. Not written while default.
    #[serde(skip_serializing_if = "GatekeeperDecisions::is_default")]
    pub decisions: GatekeeperDecisions,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GatekeeperBackend {
    pub kind: BackendId,
    /// Pinned model id. Aliases are allowed but warned about.
    pub model: String,
    /// The env var holding the key (never the key). `openrouter` also falls
    /// back to `OPENROUTER_API_KEY` when this one is unset. `local` has none.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub api_key_env: String,
    /// API base (`/systemone` is appended, `/chat/completions` for `local`).
    /// Empty = the route's default.
    #[serde(default)]
    pub base_url: String,
}

impl Default for GatekeeperConfig {
    fn default() -> Self {
        Self {
            mode: Mode::Off,
            consent: false,
            backends: vec![
                default_backend(BackendId::OpenRouter),
                default_backend(BackendId::TypeSafe),
            ],
            daily_budget_usd: 0.50,
            rate_limit_per_min: 300,
            keep_state_locally: false,
            retention_days: 30,
            decisions: GatekeeperDecisions::default(),
        }
    }
}

/// Each route's pinned model and key var — the one table the defaults, the
/// App's picker and `regent gatekeeper backend` all derive from.
#[must_use]
pub fn default_backend(kind: BackendId) -> GatekeeperBackend {
    let (model, key) = match kind {
        BackendId::OpenRouter => ("typesafe/jev-1.13", "GATEKEEPER_OPENROUTER_API_KEY"),
        BackendId::TypeSafe => ("jev-1.13.0", "TYPESAFE_API_KEY"),
        // Which model is the owner's to pick: only they know what is installed.
        BackendId::Local => ("", ""),
    };
    GatekeeperBackend {
        kind,
        model: model.to_owned(),
        api_key_env: key.to_owned(),
        base_url: String::new(),
    }
}

/// The ids each route offers in pickers: the pinned default first, then the
/// aliases (allowed, warned about). Free text stays possible.
#[must_use]
pub fn model_options(kind: BackendId) -> &'static [&'static str] {
    match kind {
        BackendId::OpenRouter => &["typesafe/jev-1.13", "~typesafe/jev-latest"],
        BackendId::TypeSafe => &["jev-1.13.0", "jev-latest", "jev-preview"],
        // Read live from the server: see `gatekeeper.status`.
        BackendId::Local => &[],
    }
}

/// Model ids that move without notice. Thresholds are tuned per version.
const ALIASES: &[&str] = &["latest", "preview"];

impl GatekeeperConfig {
    /// Untouched defaults are not written to config.yaml, so an owner who never
    /// used the Gatekeeper layer can still downgrade to a build without it.
    #[must_use]
    pub fn is_default(&self) -> bool {
        *self == Self::default()
    }

    /// Every route is on this computer, so nothing leaves it.
    #[must_use]
    pub fn stays_here(&self) -> bool {
        !self.backends.is_empty() && self.backends.iter().all(|b| b.kind == BackendId::Local)
    }

    /// Whether questions may be asked at all: the owner agreed to the notice,
    /// or there is nothing to agree to.
    #[must_use]
    pub fn may_ask(&self) -> bool {
        self.consent || self.stays_here()
    }

    /// `primary` first, then `standby` (or none). A route already configured
    /// keeps its model, key var and base URL; a new one gets its defaults.
    pub fn with_route(
        &self,
        primary: BackendId,
        standby: Option<BackendId>,
    ) -> Result<Self, String> {
        if standby == Some(primary) {
            return Err("the standby must differ from the primary".to_owned());
        }
        let pick = |kind: BackendId| {
            self.backends
                .iter()
                .find(|b| b.kind == kind)
                .cloned()
                .unwrap_or_else(|| default_backend(kind))
        };
        let mut next = self.clone();
        next.backends = std::iter::once(primary).chain(standby).map(pick).collect();
        Ok(next)
    }

    /// Rejects what must never be saved. Runs on every config write.
    pub fn validate(&self) -> Result<(), String> {
        if self.mode != Mode::Off && !self.may_ask() {
            return Err(
                "gatekeeper.mode other than off needs consent (shadow sends data too) — \
                 turn it on from the App or `regent gatekeeper shadow`"
                    .to_owned(),
            );
        }
        if self.backends.len() > 2 {
            return Err("gatekeeper.backends: a primary and at most one standby".to_owned());
        }
        if self.backends.len() == 2 && self.backends[0].kind == self.backends[1].kind {
            return Err("gatekeeper.backends: primary and standby must differ".to_owned());
        }
        for b in &self.backends {
            let name = b.kind.as_str();
            if b.kind == BackendId::Local {
                // No key and maybe no model yet; but never another computer,
                // or "stays here" would not be true.
                let base = b.base_url.trim();
                if !base.is_empty() && !is_loopback(base) {
                    return Err("gatekeeper backend local: base_url must be this computer \
                                (http://localhost:<port>/v1)"
                        .to_owned());
                }
                continue;
            }
            if b.model.trim().is_empty() {
                return Err(format!("gatekeeper backend {name}: model is empty"));
            }
            if !is_env_name(&b.api_key_env) {
                return Err(format!(
                    "gatekeeper backend {name}: api_key_env must name an env var"
                ));
            }
            if !b.base_url.trim().is_empty() && !is_https_or_loopback(b.base_url.trim()) {
                return Err(format!(
                    "gatekeeper backend {name}: base_url must be https, or http to localhost"
                ));
            }
        }
        if !(self.daily_budget_usd.is_finite() && (0.0..=100.0).contains(&self.daily_budget_usd)) {
            return Err("gatekeeper.daily_budget_usd: 0 to 100".to_owned());
        }
        if !(1..=1200).contains(&self.rate_limit_per_min) {
            return Err("gatekeeper.rate_limit_per_min: 1 to 1200".to_owned());
        }
        if !(1..=3650).contains(&self.retention_days) {
            return Err("gatekeeper.retention_days: 1 to 3650".to_owned());
        }
        self.decisions.validate()
    }

    /// Worth saying, not worth refusing: alias model ids.
    #[must_use]
    pub fn warnings(&self) -> Vec<String> {
        self.backends
            .iter()
            .filter(|b| ALIASES.iter().any(|a| b.model.to_ascii_lowercase().contains(a)))
            .map(|b| {
                format!(
                    "{}: '{}' is an alias — it moves without notice, and thresholds are tuned per version",
                    b.kind.as_str(),
                    b.model
                )
            })
            .collect()
    }
}

fn is_env_name(name: &str) -> bool {
    !name.is_empty()
        && name
            .chars()
            .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_')
        && !name.starts_with(|c: char| c.is_ascii_digit())
}

#[cfg(test)]
#[path = "tests/gatekeeper.rs"]
mod tests;

#[cfg(test)]
#[path = "tests/gatekeeper_local.rs"]
mod local_tests;
