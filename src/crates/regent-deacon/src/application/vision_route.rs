//! Vision/document env routing. Explicit `speech.vision` config wins; Auto
//! keeps user env overrides, else follows the chat. `tests/` use it too.

use crate::domain::config::{DeaconConfig, ProviderKind};
use regent_kernel::ModelRef;
use std::ffi::OsString;
use std::sync::Mutex;

#[path = "vision_backup.rs"]
mod backup;
#[path = "vision_provider.rs"]
mod provider;
use provider::{ask_on_plan, provider_route};

const MARKER: &str = "REGENT_VISION_AUTO";
/// `point_at`'s own route; config-owned, so set or cleared on every export.
const POINT_MODEL: &str = "REGENT_VISION_POINT_MODEL";
/// Fast mode for picture requests (`regent-tools`' `vision_call::FAST_ENV`).
const FAST_VAR: &str = "REGENT_VISION_FAST";

const POINT_VARS: [&str; 3] = [
    "REGENT_VISION_POINT_BASE_URL",
    "REGENT_VISION_POINT_API_KEY",
    POINT_MODEL,
];
const VARS: [&str; 3] = [
    "REGENT_VISION_BASE_URL",
    "REGENT_VISION_API_KEY",
    "REGENT_VISION_MODEL",
];
type Export = (&'static str, String);

#[derive(Default)]
struct ExplicitState {
    active: bool,
    previous: Vec<(&'static str, Option<OsString>)>,
}

static EXPLICIT_STATE: Mutex<ExplicitState> = Mutex::new(ExplicitState {
    active: false,
    previous: Vec::new(),
});

/// What routing last wrote. A var that no longer matches is the owner's now.
static WRITTEN: Mutex<Vec<(&'static str, String)>> = Mutex::new(Vec::new());

fn marker_owners() -> Vec<String> {
    let written = WRITTEN.lock().unwrap();
    std::env::var(MARKER)
        .unwrap_or_default()
        .split(',')
        .filter(|name| {
            written
                .iter()
                .any(|(var, value)| var == name && std::env::var(var).ok().as_ref() == Some(value))
        })
        .map(str::to_owned)
        .collect()
}

fn remove(vars: impl IntoIterator<Item = impl AsRef<str>>) {
    for var in vars {
        // SAFETY: the deacon owns these process-local routing variables.
        unsafe { std::env::remove_var(var.as_ref()) };
    }
}

fn set_marker(exports: &[Export]) {
    *WRITTEN.lock().unwrap() = exports.to_vec();
    if exports.is_empty() {
        unsafe { std::env::remove_var(MARKER) };
    } else {
        let names = exports
            .iter()
            .map(|(name, _)| *name)
            .collect::<Vec<_>>()
            .join(",");
        unsafe { std::env::set_var(MARKER, names) };
    }
}

fn apply_explicit(ours: &[String], exports: &[Export]) {
    let mut state = EXPLICIT_STATE.lock().unwrap();
    if !state.active {
        state.previous = VARS
            .into_iter()
            .map(|var| {
                let prior = (!ours.iter().any(|owned| owned == var))
                    .then(|| std::env::var_os(var))
                    .flatten();
                (var, prior)
            })
            .collect();
        state.active = true;
    }
    remove(VARS);
    for (var, value) in exports {
        unsafe { std::env::set_var(var, value) };
    }
    set_marker(exports);
}

fn restore_before_auto() -> bool {
    let mut state = EXPLICIT_STATE.lock().unwrap();
    if !state.active {
        return false;
    }
    remove(VARS);
    for (var, value) in &state.previous {
        if let Some(value) = value {
            unsafe { std::env::set_var(var, value) };
        }
    }
    unsafe { std::env::remove_var(MARKER) };
    *state = ExplicitState::default();
    true
}

fn explicit_exports(cfg: &DeaconConfig) -> Result<Option<Vec<Export>>, String> {
    let provider = cfg.speech.vision.provider.trim();
    if provider.is_empty() || provider.eq_ignore_ascii_case("auto") {
        return Ok(None);
    }
    let model = cfg.speech.vision.model.trim();
    if model.is_empty() {
        return Err(format!("vision provider '{provider}' has no model"));
    }
    let (base, key) = provider_route(cfg, provider)?;
    let mut exports = vec![
        ("REGENT_VISION_BASE_URL", base),
        ("REGENT_VISION_MODEL", model.to_owned()),
    ];
    if let Some(key) = key {
        exports.push(("REGENT_VISION_API_KEY", key));
    }
    Ok(Some(exports))
}

/// `point_at`'s route: its own provider (endpoint, key and model) when set,
/// else just a model on the vision route, else nothing (vision's as it is).
fn point_exports(cfg: &DeaconConfig) -> Result<Vec<Export>, String> {
    let vision = &cfg.speech.vision;
    let (provider, model) = (vision.point_provider.trim(), vision.point_model.trim());
    if provider.is_empty() {
        let only_model = (!model.is_empty()).then(|| (POINT_MODEL, model.to_owned()));
        return Ok(only_model.into_iter().collect());
    }
    if model.is_empty() {
        return Err(format!("pointing provider '{provider}' has no model"));
    }
    let (base, key) = provider_route(cfg, provider)?;
    let mut exports = vec![
        ("REGENT_VISION_POINT_BASE_URL", base),
        (POINT_MODEL, model.to_owned()),
    ];
    if let Some(key) = key {
        exports.push(("REGENT_VISION_POINT_API_KEY", key));
    }
    Ok(exports)
}

/// Export the route consumed by vision/video/document tools. Called at boot
/// and on every config/env reload, so the next tool call sees the new choice.
pub fn export_vision_route(
    kind: ProviderKind,
    base_url: Option<&str>,
    primary: Option<&ModelRef>,
    cfg: &DeaconConfig,
) {
    regent_tools::infra::vision_plan::on_plan(ask_on_plan);
    remove(POINT_VARS);
    remove([FAST_VAR]);
    if cfg.model.fast {
        // SAFETY: the deacon owns these process-local routing variables.
        unsafe { std::env::set_var(FAST_VAR, "1") };
    }
    backup::export(primary, cfg);
    match point_exports(cfg) {
        // SAFETY: the deacon owns these process-local routing variables.
        Ok(exports) => exports
            .iter()
            .for_each(|(var, value)| unsafe { std::env::set_var(var, value) }),
        Err(error) => tracing::warn!(%error, "pointing route unavailable; using vision's"),
    }
    let mut ours = marker_owners();
    match explicit_exports(cfg) {
        Ok(Some(exports)) => return apply_explicit(&ours, &exports),
        Ok(None) => {}
        Err(error) => tracing::warn!(%error, "explicit vision route unavailable; using Auto"),
    }

    if restore_before_auto() {
        ours.clear();
    }
    let base = crate::application::provider_factory::openai_style_base(kind, base_url);
    let key = Some(kind.resolve_key()).filter(|key| !key.is_empty());
    // A main model pinned to its provider's second key takes its pictures there.
    let pinned = primary
        .filter(|m| m.key_slot.is_some())
        .filter(|m| cfg.providers.get(&m.provider).map(|p| p.kind) == Some(kind))
        .and_then(|m| provider_route(cfg, &m.provider).ok())
        .and_then(|(base, key)| Some(base).zip(key));
    // Nor has a main model on a ChatGPT plan a key to give.
    let plain = (primary.is_none() && kind == ProviderKind::ChatGpt)
        .then(|| (regent_tools::infra::vision_plan::PLAN.to_owned(), None));
    let on_plan = primary
        .and_then(|m| provider_route(cfg, &m.provider).ok())
        .or(plain)
        .filter(|(base, _)| base == regent_tools::infra::vision_plan::PLAN)
        .map(|(base, _)| (base, String::new()));
    let Some((base, key)) = on_plan.or(pinned).or(base.zip(key)) else {
        remove(&ours);
        unsafe { std::env::remove_var(MARKER) };
        return;
    };
    let mut candidates = vec![
        ("REGENT_VISION_BASE_URL", base),
        ("REGENT_VISION_API_KEY", key),
    ];
    if let Some(primary) = primary {
        candidates.push(("REGENT_VISION_MODEL", primary.model.clone()));
    } else if kind == ProviderKind::ChatGpt {
        candidates.push(("REGENT_VISION_MODEL", cfg.model.default.clone()));
    }

    // Refresh only owned values; manual env keeps precedence in Auto. Base and
    // key are one unit, both ways: neither joins what the owner set for the other.
    remove(&ours);
    let owned = |var| std::env::var(var).is_ok_and(|v| !v.trim().is_empty());
    let (own_base, own_key) = (
        owned("REGENT_VISION_BASE_URL"),
        owned("REGENT_VISION_API_KEY"),
    );
    let exports: Vec<Export> = candidates
        .into_iter()
        .filter(|(var, _)| !(own_base && *var == "REGENT_VISION_API_KEY"))
        .filter(|(var, _)| !(own_key && *var == "REGENT_VISION_BASE_URL"))
        .filter(|(var, value)| !value.is_empty() && !owned(var))
        .collect();
    for (var, value) in &exports {
        unsafe { std::env::set_var(var, value) };
    }
    set_marker(&exports);
}

#[cfg(test)]
#[path = "tests/vision_route_base.rs"]
mod base_tests;
#[cfg(test)]
#[path = "tests/vision_route.rs"]
mod tests;
