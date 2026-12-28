//! Tests for the fallback plan: which models chat falls to, and what the user
//! is told about it. A child of `provider_registry_plan` (via #[path]).

use super::*;
use crate::domain::config::{ProviderKind, ProviderSpec};
use std::collections::HashMap;

fn spec(key_env: &str, models: &[&str]) -> ProviderSpec {
    ProviderSpec {
        kind: ProviderKind::Groq,
        base_url: None,
        api_key_env: key_env.to_owned(),
        models: models.iter().map(|s| (*s).to_owned()).collect(),
    }
}

/// `nvidia` (primary's provider, two models) and `groq` (one model).
fn registry() -> ProviderRegistry {
    let mut specs = HashMap::new();
    specs.insert("nvidia".to_owned(), spec("NVIDIA_API_KEY", &["a", "b"]));
    specs.insert("groq".to_owned(), spec("GROQ_API_KEY", &["g"]));
    ProviderRegistry::from_config(&specs)
}

fn r(provider: &str, model: &str) -> ModelRef {
    ModelRef::new(provider, model)
}

const NIM_ID: &str = "nvidia/nemotron-3-ultra-550b-a55b";

/// OpenRouter and NVIDIA NIM, each with its own key var. NIM serves the vendor
/// INSIDE the id (`nvidia/nemotron-…`), which is also a valid OpenRouter slug,
/// so a wrong guess here quietly lands on the wrong host.
fn nim_and_openrouter(nv_key: &str, or_key: &str) -> ProviderRegistry {
    let mut specs = HashMap::new();
    specs.insert(
        "nvidia".to_owned(),
        ProviderSpec {
            kind: ProviderKind::Nvidia,
            ..spec(nv_key, &[NIM_ID])
        },
    );
    specs.insert(
        "openrouter".to_owned(),
        ProviderSpec {
            kind: ProviderKind::OpenRouter,
            ..spec(or_key, &["z-ai/glm-5.3-flash"])
        },
    );
    ProviderRegistry::from_config(&specs)
}

/// The owner's report: "I switched to NVIDIA in Settings and it is still on
/// openrouter". Every shape the app sends for that model, under either main
/// model, must resolve to NVIDIA's own host, with NVIDIA's own key.
#[test]
fn a_slash_id_under_a_non_openrouter_provider_goes_to_that_providers_host() {
    let (nv, or) = ("REGENT_TEST_PLAN_HOST_NV", "REGENT_TEST_PLAN_HOST_OR");
    unsafe {
        std::env::set_var(nv, "nv-key");
        std::env::set_var(or, "or-key");
    }
    let reg = nim_and_openrouter(nv, or);
    let nvidia = r("nvidia", NIM_ID);
    let openrouter = r("openrouter", "z-ai/glm-5.3-flash");
    for primary in [&nvidia, &openrouter] {
        // The id the status bar showed, the compact one, and the bare picker id.
        for spec in [format!("nvidia/{NIM_ID}"), NIM_ID.to_owned()] {
            let picked = reg.pick(&spec, primary);
            assert_eq!(picked, nvidia, "{spec} under {primary}");
            let links = reg.chain_report(&picked, &[]);
            assert_eq!(links[0].host.as_deref(), Some("integrate.api.nvidia.com"));
            assert_eq!(links[0].skipped, None);
        }
    }
    unsafe {
        std::env::remove_var(nv);
        std::env::remove_var(or);
    }
}

/// The silent fall-through. NVIDIA is picked but its key is unset while
/// OpenRouter's is set and sits in the auto list: the old router dropped the
/// whole chain for the legacy single provider (OpenRouter again). Now the
/// link is reported as skipped, and the turn fails saying why. No call goes to
/// another host, even though a fallback with a key exists.
#[tokio::test]
async fn a_picked_provider_with_no_key_is_reported_and_never_replaced_by_openrouter() {
    let or = "REGENT_TEST_PLAN_NOKEY_OR";
    unsafe { std::env::set_var(or, "or-key") };
    let reg = nim_and_openrouter("REGENT_TEST_PLAN_NOKEY_NV_UNSET", or);
    let picked = r("nvidia", NIM_ID);
    let auto = reg.fallback_list(&picked, &picked, &[], true);
    assert_eq!(auto, vec![r("openrouter", "z-ai/glm-5.3-flash")]);

    let links = reg.chain_report(&picked, &auto);
    let why = links[0].skipped.as_deref().unwrap();
    assert!(why.contains("REGENT_TEST_PLAN_NOKEY_NV_UNSET"), "{why}");
    assert_eq!(links[1].skipped, None, "the fallback does have a key");

    let chain = reg.route(&picked, &auto, None);
    assert_eq!(chain.model(), NIM_ID, "still the model the user picked");
    let request = regent_providers::ChatRequest::new("s", vec![]);
    let error = chain.complete(&request).await.unwrap_err();
    assert!(
        matches!(&error, regent_providers::ProviderError::NotConfigured(m) if m.contains("REGENT_TEST_PLAN_NOKEY_NV_UNSET")),
        "{error}"
    );
    unsafe { std::env::remove_var(or) };
}

#[test]
fn auto_on_with_no_explicit_list_chains_the_other_models() {
    let primary = r("nvidia", "a");
    let list = registry().fallback_list(&primary, &primary, &[], true);
    assert_eq!(list, vec![r("groq", "g"), r("nvidia", "b")]);
}

#[test]
fn auto_off_skips_the_automatic_models_only() {
    let primary = r("nvidia", "a");
    assert!(
        registry()
            .fallback_list(&primary, &primary, &[], false)
            .is_empty(),
        "off with nothing written down is no fallbacks at all"
    );
    // Explicit fallbacks are the user's own words: they apply with it off.
    let explicit = [r("groq", "g")];
    assert_eq!(
        registry().fallback_list(&primary, &primary, &explicit, false),
        explicit
    );
}

#[test]
fn explicit_fallbacks_replace_the_automatic_list_when_it_is_on() {
    let primary = r("nvidia", "a");
    let explicit = [r("nvidia", "b")];
    assert_eq!(
        registry().fallback_list(&primary, &primary, &explicit, true),
        explicit,
        "auto only fills in when the user wrote nothing"
    );
}

#[test]
fn a_picked_model_keeps_the_main_model_behind_it_even_with_auto_off() {
    let (primary, picked) = (r("nvidia", "a"), r("groq", "g"));
    assert_eq!(
        registry().fallback_list(&picked, &primary, &[], false),
        vec![primary]
    );
}

/// Live, 2026-12-17: the owner pinned OpenRouter key 2 (the funded one), yet
/// every turn first tried key 1 (an empty balance, HTTP 402) and reached key 2
/// only as a fallback. The app holds the model as `provider/model`, and that
/// resolved to a ref with no key slot. The main model, spelled that way, is the
/// main model: its slot comes with it.
#[test]
fn the_main_model_spelled_provider_slash_model_keeps_its_key_slot() {
    let reg = nim_and_openrouter("NVIDIA_API_KEY", "OPENROUTER_API_KEY");
    let primary = r("openrouter", "z-ai/glm-5.3-flash").with_key_slot(2);
    for spec in ["openrouter/z-ai/glm-5.3-flash", "z-ai/glm-5.3-flash"] {
        let picked = reg.pick(spec, &primary);
        assert_eq!(picked, primary, "{spec}");
        assert!(reg.fallback_list(&picked, &primary, &[], false).is_empty());
    }
    // A pick names a model, not a key: another model on the same provider
    // uses the key chosen there too; another provider keeps its own.
    assert_eq!(reg.pick("openrouter/other/x", &primary).key_slot, Some(2));
    assert_eq!(
        reg.pick("nvidia/nvidia/nemotron-3-ultra-550b-a55b", &primary)
            .key_slot,
        None
    );
}

/// NVIDIA answered "not found for account" for a stand-in every time, and
/// Settings listed it like the rest (2026-12-26).
#[test]
fn a_stand_in_that_is_always_refused_is_named() {
    let (main, dead) = (r("local", "main"), r("local", "taken-away"));
    let spec = ProviderSpec {
        kind: ProviderKind::Ollama,
        ..ProviderSpec::default()
    };
    let reg = ProviderRegistry::from_config(&HashMap::from([("local".to_owned(), spec)]));
    let why = |list: &[ModelRef]| reg.chain_report(&main, list)[1].skipped.clone();
    assert_eq!(why(std::slice::from_ref(&dead)), None);
    regent_providers::gone::note("local", "taken-away", "not found");
    assert!(
        why(std::slice::from_ref(&dead))
            .unwrap()
            .contains("can't use")
    );
    regent_providers::gone::back("local", "taken-away");
    assert_eq!(why(&[dead]), None);
}
