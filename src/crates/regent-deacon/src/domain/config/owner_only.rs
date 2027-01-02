//! Config the agent may never change on its own (research finding 17).
//!
//! The agent's `regent` tool writes config through the same validated
//! `config.set` the owner uses, so a path check would miss every other shape of
//! the same write — `tools` as a whole section, a whole `providers.<name>`
//! object. This compares the parsed config BEFORE and AFTER instead: whatever
//! the edit looked like, what it changed is what gets judged.
//!
//! Owner-only = runs a command, picks where keys or conversations are sent, or
//! loosens a guard. Tightening one of these still goes through the owner; a
//! refusal names the command to run, so nothing is lost but a round trip.

use super::{DeaconConfig, MAX_KEY_SLOTS, ProviderSpec};
use serde::Serialize;

/// The owner-only fields `new` changes relative to `old`, as dotted paths.
/// Empty = the agent may make this change.
#[must_use]
pub fn owner_only_changes(old: &DeaconConfig, new: &DeaconConfig) -> Vec<String> {
    let mut changed = Vec::new();
    let mut flag = |path: &str, differs: bool| {
        if differs {
            changed.push(path.to_owned());
        }
    };
    // Guards and the two shell commands spawned on every tool dispatch.
    flag(
        "tools.auto_approve",
        old.tools.auto_approve != new.tools.auto_approve,
    );
    flag(
        "tools.ask_before_final",
        old.tools.ask_before_final != new.tools.ask_before_final,
    );
    flag("tools.disabled", old.tools.disabled != new.tools.disabled);
    flag("tools.practice", old.tools.practice != new.tools.practice);
    flag(
        "tools.jobs_run_programs",
        old.tools.jobs_run_programs != new.tools.jobs_run_programs,
    );
    flag(
        "tools.jobs_go_on",
        old.tools.jobs_go_on != new.tools.jobs_go_on,
    );
    flag(
        "tools.hidden_apps",
        old.tools.hidden_apps != new.tools.hidden_apps,
    );
    flag(
        "tools.hook_tool_start",
        old.tools.hook_tool_start != new.tools.hook_tool_start,
    );
    flag(
        "tools.hook_tool_complete",
        old.tools.hook_tool_complete != new.tools.hook_tool_complete,
    );
    // The HTTP ingress: bind address and bearer token decide who can reach it.
    flag("http", differs(&old.http, &new.http));
    // Endpoints: a custom host receives the key and every message sent to it.
    flag("model.base_url", old.model.base_url != new.model.base_url);
    // The new service's key would go to the host that is set, or every message
    // to whatever listens on this computer.
    let kind = new.model.provider;
    let has = |config: &DeaconConfig| config.providers.values().any(|p| p.kind == kind);
    flag(
        "model.provider",
        old.model.provider != kind
            && (new.model.base_url.is_some() || kind.is_local() && !has(old)),
    );
    flag(
        "speech.asr.base_url",
        old.speech.asr.base_url != new.speech.asr.base_url,
    );
    flag(
        "speech.tts.base_url",
        old.speech.tts.base_url != new.speech.tts.base_url,
    );
    flag(
        "generation.image.base_url",
        old.generation.image.base_url != new.generation.image.base_url,
    );
    flag(
        "generation.video.base_url",
        old.generation.video.base_url != new.generation.video.base_url,
    );
    flag(
        "generation.audio.base_url",
        old.generation.audio.base_url != new.generation.audio.base_url,
    );
    // Weight URLs are downloaded and loaded into a native runtime.
    flag(
        "speech.asr.weights",
        differs(&old.speech.asr.weights, &new.speech.asr.weights),
    );
    flag(
        "speech.tts.weights",
        differs(&old.speech.tts.weights, &new.speech.tts.weights),
    );
    flag("memory.home", old.memory.home != new.memory.home);
    flag(
        "speech.models_dir",
        old.speech.models_dir != new.speech.models_dir,
    );
    // Unattended work (board workers act with no one watching) and the
    // per-turn spend ceiling.
    flag("board.enabled", old.board.enabled != new.board.enabled);
    flag(
        "limits.max_turn_tokens",
        old.limits.max_turn_tokens != new.limits.max_turn_tokens,
    );
    flag(
        "limits.dollars_a_day",
        old.limits.dollars_a_day != new.limits.dollars_a_day,
    );
    // Where state is sent, on what key, and whether consent was given.
    flag("gatekeeper", old.gatekeeper != new.gatekeeper);
    // Where commands run: the agent may not unsandbox or widen itself.
    flag("sandbox", old.sandbox != new.sandbox);
    flag("mcp", old.mcp != new.mcp);
    for (name, spec) in &new.providers {
        let before = old.providers.get(name);
        // Clearing an override falls back to the kind's own host, which is safe.
        let base_before = before.and_then(|b| b.base_url.as_ref());
        if spec.base_url.is_some() && spec.base_url.as_ref() != base_before {
            flag(&format!("providers.{name}.base_url"), true);
        }
        // A new provider names its own service's key: that is the documented
        // add flow. Another's key would go to this one's host.
        if before.map_or(!names_own_key(spec), |b| b.api_key_env != spec.api_key_env) {
            flag(&format!("providers.{name}.api_key_env"), true);
        }
        // Same key, another vendor's host.
        if before.is_some_and(|b| b.kind != spec.kind) {
            flag(&format!("providers.{name}.kind"), true);
        }
        // A server on this computer: any command can be the one that listens.
        if before.is_none() && spec.kind.is_local() {
            flag(&format!("providers.{name}"), true);
        }
    }
    // Removing one is harmless alone, but it is the first half of
    // "re-add under the same name with another key var".
    for name in old.providers.keys() {
        flag(
            &format!("providers.{name}"),
            !new.providers.contains_key(name),
        );
    }
    changed
}

/// No key, or the kind's own: the first, or a numbered further one.
fn names_own_key(spec: &ProviderSpec) -> bool {
    let own = spec.kind.key_env_var();
    spec.api_key_env.is_empty()
        || spec.api_key_env == own
        || (2..=MAX_KEY_SLOTS).any(|n| spec.api_key_env == format!("{own}_{n}"))
}

fn differs<T: Serialize>(a: &T, b: &T) -> bool {
    serde_json::to_value(a).ok() != serde_json::to_value(b).ok()
}

#[cfg(test)]
#[path = "tests/owner_only.rs"]
mod tests;
