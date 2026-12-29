//! Servers you run (local Ollama, LM Studio, llama.cpp, vLLM, LiteLLM) are
//! keyless: the "a picked model with no key fails loudly" rule never trips for
//! them, whether config names no key var or names one that is unset. Hosted
//! kinds still fail loudly. A child of `provider_registry_plan` (via #[path]).

use super::*;
use crate::domain::config::{ProviderKind, ProviderSpec};
use std::collections::HashMap;

/// Never set by anything: stands in for an unset `LMSTUDIO_API_KEY` & co.
const UNSET: &str = "REGENT_TEST_LOCAL_KEY_THAT_IS_NOT_SET";

fn one(kind: ProviderKind, key_env: &str) -> ProviderRegistry {
    let spec = ProviderSpec {
        kind,
        base_url: None,
        api_key_env: key_env.to_owned(),
        models: vec!["m".to_owned()],
    };
    ProviderRegistry::from_config(&HashMap::from([("local".to_owned(), spec)]))
}

#[test]
fn a_server_you_run_resolves_with_no_key_named_or_its_key_unset() {
    let local: Vec<_> = ProviderKind::ALL
        .into_iter()
        .filter(|k| k.is_local())
        .collect();
    assert_eq!(local.len(), 5);
    for kind in local {
        for key_env in ["", UNSET] {
            let registry = one(kind, key_env);
            let picked = ModelRef::new("local", "m");
            assert!(
                registry.provider_for(&picked).is_ok(),
                "{kind:?} {key_env:?}"
            );
            let report = registry.chain_report(&picked, &[]);
            assert_eq!(report[0].skipped, None, "{kind:?} {key_env:?}");
            // The routed provider is the real one, never the failing stand-in.
            let routed = registry.route(&picked, &[], None);
            assert_eq!(routed.model(), "m");
            assert!(registry.chain_for(&picked, &[], None).is_ok());
        }
    }
}

#[test]
fn a_hosted_kind_with_its_key_unset_still_fails_loudly() {
    let registry = one(ProviderKind::OllamaCloud, UNSET);
    let picked = ModelRef::new("local", "m");
    let report = registry.chain_report(&picked, &[]);
    assert_eq!(
        report[0].skipped.as_deref(),
        Some(&*format!("no key (set {UNSET})"))
    );
}

/// A key slot pinned on purpose still means THAT key, local or not.
#[test]
fn a_pinned_slot_on_a_server_you_run_still_needs_that_slot() {
    let registry = one(ProviderKind::LiteLlm, UNSET);
    let pinned = ModelRef {
        key_slot: Some(2),
        ..ModelRef::new("local", "m")
    };
    assert!(registry.provider_for(&pinned).is_err());
}
