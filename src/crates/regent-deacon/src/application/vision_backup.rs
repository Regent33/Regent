//! The second model a picture read may use when the chosen one is slow or down
//! (`regent-tools`' `vision_backup`): the one a call runs on, which the owner
//! already chose and which is answering anyway. Off with automatic fallback
//! (`agents_defaults.auto_fallback`), so a picture then only ever goes to the
//! model picked for it.

use super::{provider_route, remove};
use crate::application::provider_registry::ProviderRegistry;
use crate::domain::config::DeaconConfig;
use regent_kernel::ModelRef;

const VARS: [&str; 3] = [
    "REGENT_VISION_BACKUP_BASE_URL",
    "REGENT_VISION_BACKUP_MODEL",
    "REGENT_VISION_BACKUP_API_KEY",
];

/// Set or cleared on every export, like pointing's own route.
pub(super) fn export(primary: Option<&ModelRef>, cfg: &DeaconConfig) {
    remove(VARS);
    let Some((base, model, key)) = backup(primary, cfg) else {
        return;
    };
    for (var, value) in VARS.into_iter().zip([Some(base), Some(model), key]) {
        if let Some(value) = value {
            // SAFETY: the deacon owns these process-local routing variables.
            unsafe { std::env::set_var(var, value) };
        }
    }
}

/// The call's model on its own provider. `None` when fallback is off, or its
/// provider has no key or no OpenAI-style endpoint to send a picture to.
fn backup(
    primary: Option<&ModelRef>,
    cfg: &DeaconConfig,
) -> Option<(String, String, Option<String>)> {
    if !cfg.agents_defaults.auto_fallback {
        return None;
    }
    let fast = cfg.speech.call.fast_model.trim();
    let model = if fast.is_empty() {
        primary?.clone()
    } else {
        ProviderRegistry::from_config(&cfg.providers).resolve_model_str(fast, primary)?
    };
    let (base, key) = provider_route(cfg, &model.provider).ok()?;
    Some((base, model.model, key))
}

#[cfg(test)]
#[path = "tests/vision_backup.rs"]
mod tests;
