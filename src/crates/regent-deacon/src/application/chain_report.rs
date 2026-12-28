//! What `model.get` tells a surface about the model chain: each link with the
//! host that answers and, when one cannot run, why, plus a one-sentence
//! summary in plain words. A silent one-link chain is how "fallback doesn't
//! work" looks from the outside, so the skipped links are named here.

use crate::application::provider_registry::{ChainLink, ProviderRegistry};
use crate::domain::config::DeaconConfig;
use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
pub struct ChainReport {
    pub auto_fallback: bool,
    /// The model chat runs on first, then its fallbacks, in order.
    pub chain: Vec<ChainLink>,
    pub summary: String,
}

/// The chain `active` (the app's active model id) runs through under `cfg`,
/// exactly as routing builds it. `None` when there is no `agents_defaults`
/// primary or no configured provider: chat then uses the single legacy
/// provider, which has no chain to report.
#[must_use]
pub fn chain_report_for(cfg: &DeaconConfig, active: &str) -> Option<ChainReport> {
    let primary = cfg.agents_defaults.primary.as_ref()?;
    let registry = ProviderRegistry::from_config(&cfg.providers);
    if registry.is_empty() {
        return None;
    }
    let picked = registry.pick(active, primary);
    let explicit = &cfg.agents_defaults.fallbacks;
    let auto = cfg.agents_defaults.auto_fallback;
    let fallbacks = registry.fallback_list(&picked, primary, explicit, auto);
    let chain = registry.chain_report(&picked, &fallbacks);
    let summary = summary(&chain, auto, !explicit.is_empty());
    Some(ChainReport {
        auto_fallback: auto,
        chain,
        summary,
    })
}

fn summary(chain: &[ChainLink], auto: bool, has_explicit: bool) -> String {
    let Some((head, rest)) = chain.split_first() else {
        return "Fallbacks: none".to_owned();
    };
    if let Some(why) = &head.skipped {
        return format!(
            "Main model {} can't run: {why}. Add its key or pick another model; \
             Regent will not switch to a different provider on its own.",
            head.label
        );
    }
    let ready: Vec<&str> = rest
        .iter()
        .filter(|l| l.skipped.is_none())
        .map(|l| l.label.as_str())
        .collect();
    let skipped: Vec<String> = rest
        .iter()
        .filter_map(|l| {
            l.skipped
                .as_ref()
                .map(|why| format!("{} skipped: {why}", l.label))
        })
        .collect();
    let mut text = if ready.is_empty() {
        "Fallbacks: none".to_owned()
    } else {
        format!("Fallbacks: {}", ready.join(" → "))
    };
    if !skipped.is_empty() {
        text.push_str(&format!(" ({})", skipped.join("; ")));
    } else if ready.is_empty() && !auto && !has_explicit {
        text.push_str(" (automatic fallback is off)");
    }
    text
}

#[cfg(test)]
#[path = "chain_report_tests.rs"]
mod tests;
