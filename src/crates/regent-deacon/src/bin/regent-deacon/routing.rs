//! Live provider routing for the deacon binary: the snapshot type, its
//! construction from config, the per-session provider factory (with the
//! failover-notification chain), and the REGENT_VISION_* export that keeps
//! standalone vision/document calls on the active provider. Split from
//! main.rs (file-size rule).

use regent_deacon::{
    OutboundTx, ProviderFactory, ProviderKind, ProviderRegistry, make_provider_factory,
};
use std::sync::Arc;

/// Live provider-routing state — one snapshot per config/env change. The
/// factory reads it per session build; the reload hook replaces it whole
/// (also dropping the old registry's memoized providers, so rotated keys and
/// edited provider entries take effect).
pub(crate) struct Routing {
    pub(crate) registry: ProviderRegistry,
    pub(crate) primary: Option<regent_kernel::ModelRef>,
    pub(crate) fallbacks: Vec<regent_kernel::ModelRef>,
    /// `agents_defaults.auto_fallback`: derive fallbacks from other models.
    pub(crate) auto_fallback: bool,
    pub(crate) kind: ProviderKind,
    pub(crate) base_url: Option<String>,
}

pub(crate) fn routing_from(cfg: &regent_deacon::DeaconConfig) -> Routing {
    let routing = Routing {
        registry: ProviderRegistry::from_config(&cfg.providers),
        primary: cfg.agents_defaults.primary.clone(),
        fallbacks: cfg.agents_defaults.fallbacks.clone(),
        auto_fallback: cfg.agents_defaults.auto_fallback,
        // Env still wins at boot AND on reload (same precedence as before).
        kind: ProviderKind::from_env_or(cfg.model.provider),
        base_url: std::env::var("REGENT_BASE_URL")
            .ok()
            .or_else(|| cfg.model.base_url.clone()),
    };
    regent_deacon::export_vision_route(
        routing.kind,
        routing.base_url.as_deref(),
        routing.primary.as_ref(),
        cfg,
    );
    regent_tools::infra::screen::hide_apps(&cfg.tools.hidden_apps);
    regent_tools::infra::computer_use::behave(cfg.tools.practice, cfg.tools.pointer_speed);
    regent_tools::infra::terminal::let_jobs_run_programs(cfg.tools.jobs_run_programs);
    regent_tools::infra::generation::configure(&cfg.generation);
    routing
}

/// The live-reload hook: every applied config (a `config.set` here, or a
/// config.yaml saved by another deacon) rebuilds the routing snapshot whole.
pub(crate) fn reload_from(
    routing: &Arc<std::sync::RwLock<Routing>>,
    live: &Arc<crate::live::Live>,
) -> regent_deacon::ConfigReload {
    let (routing, live) = (Arc::clone(routing), Arc::clone(live));
    Arc::new(move |cfg: &regent_deacon::DeaconConfig| {
        *routing.write().unwrap() = routing_from(cfg);
        live.follow(cfg);
        tracing::info!("provider routing reloaded from config/env change");
    })
}

/// The per-session provider factory: resolves the active model through the
/// registry to a fallback chain (emitting `model.failover` pills), using the
/// single legacy provider only when no registry/primary is configured.
pub(crate) fn provider_factory_from(
    routing: &Arc<std::sync::RwLock<Routing>>,
    out_tx: &OutboundTx,
) -> ProviderFactory {
    let routing = Arc::clone(routing);
    let out = out_tx.clone();
    Arc::new(move |model: &str| {
        let r = routing.read().unwrap();
        let single =
            || make_provider_factory(r.kind, r.kind.resolve_key(), r.base_url.clone())(model);
        match &r.primary {
            Some(primary) if !r.registry.is_empty() => {
                let picked = r.registry.pick(model, primary);
                // Auto-fallback: with no explicit `agents_defaults.fallbacks`
                // configured (and `auto_fallback` on, the default), derive a
                // chain from the user's OTHER configured models, so a dead or
                // reasoning-only primary (the nemotron "empty response …
                // twice" error) self-heals onto a working model instead of
                // erroring. `chain_for` still skips any that can't resolve a
                // key. The same list backs the `model.get` chain report.
                let chain_fallbacks =
                    r.registry
                        .fallback_list(&picked, primary, &r.fallbacks, r.auto_fallback);
                // Emit `model.failover` so the composer pill / status bar can
                // show the model actually answering during a provider outage,
                // and clear it on recovery. Transient — never touches the
                // user's selected model (`model.changed`).
                let out = out.clone();
                let on_change: regent_providers::ActiveChangeFn =
                    std::sync::Arc::new(move |engaged: bool, active: &str| {
                        let note = regent_deacon::RpcNotification::new(
                            "model.failover",
                            serde_json::json!({ "engaged": engaged, "model": active }),
                        );
                        if let Ok(line) = serde_json::to_string(&note) {
                            out.send(line).ok();
                        }
                    });
                // A picked model that cannot run (no key) fails the turn with
                // that reason; it never falls through to the legacy provider.
                r.registry.route(&picked, &chain_fallbacks, Some(on_change))
            }
            _ => single(),
        }
    })
}

/// Boot-time active model: REGENT_MODEL override, else the applied
/// `agents_defaults.primary` ("provider/model"), else legacy `model.default` —
/// without the primary a restart re-pointed chat at the old default.
pub(crate) fn initial_model_from(cfg: &regent_deacon::DeaconConfig) -> String {
    std::env::var("REGENT_MODEL").unwrap_or_else(|_| {
        cfg.agents_defaults
            .primary
            .as_ref()
            .map(|p| format!("{}/{}", p.provider, p.model))
            .unwrap_or_else(|| cfg.model.default.clone())
    })
}

/// Logs the ACTUAL provider the active model resolves to through the registry
/// — not the legacy `kind` (a chain id routes to its own provider).
pub(crate) fn log_selected_provider(
    routing: &Arc<std::sync::RwLock<Routing>>,
    initial_model: &str,
) {
    let r = routing.read().unwrap();
    let selected_provider = r
        .registry
        .resolve_model_str(initial_model, r.primary.as_ref())
        .map_or_else(|| format!("{:?}", r.kind), |m| m.provider);
    tracing::info!(provider = %selected_provider, model = %initial_model, "model provider selected");
}

#[cfg(test)]
#[path = "tests/live_switch.rs"]
mod live_switch_tests;

#[cfg(test)]
#[path = "tests/local_switch.rs"]
mod local_switch_tests;
