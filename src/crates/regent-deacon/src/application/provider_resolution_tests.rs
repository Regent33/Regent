//! Registry resolution for vendor-prefixed and listed model ids.
use super::*;

#[test]
fn resolve_model_str_prefers_a_configured_provider_prefix() {
    let reg = registry("REGENT_TEST_KEY_PARSE");
    // "groq/" prefix is a configured provider → split.
    let m = reg.resolve_model_str("groq/llama-3.3-70b", None).unwrap();
    assert_eq!(m, ModelRef::new("groq", "llama-3.3-70b"));
    // No configured prefix, no default → None.
    assert!(
        reg.resolve_model_str("anthropic/claude-opus-4-8", None)
            .is_none()
    );
    // Bare/slashed id with a default → whole spec is the model id under the default provider.
    let dflt = ModelRef::new("openrouter", "x");
    let m = reg
        .resolve_model_str("anthropic/claude-opus-4-8", Some(&dflt))
        .unwrap();
    assert_eq!(m, ModelRef::new("openrouter", "anthropic/claude-opus-4-8"));
}

// The live 2026-08-06 repro. On NVIDIA NIM the vendor prefix IS part of the
// model id ("nvidia/nemotron-3-ultra-550b-a55b"), and the owner's config also
// names its provider `nvidia`. The prefix split then ate the half of the id
// that identifies the model: every `model.review` turn resolved to the bare
// tail and came back `404 page not found`, api_calls=0 — the learning loop was
// dead for as long as that config had been in place, silently, because reviews
// run in the background.
#[test]
fn a_model_id_that_carries_its_own_vendor_prefix_is_not_split_apart() {
    let mut specs = HashMap::new();
    specs.insert(
        "nvidia".to_owned(),
        spec(ProviderKind::Nvidia, "K", &["minimaxai/minimax-m3"]),
    );
    let reg = ProviderRegistry::from_config(&specs);
    // The default IS this exact id already resolved — that resolution is
    // authoritative and must not be re-derived by string surgery.
    let primary = ModelRef::new("nvidia", "nvidia/nemotron-3-ultra-550b-a55b");
    let m = reg
        .resolve_model_str("nvidia/nemotron-3-ultra-550b-a55b", Some(&primary))
        .unwrap();
    assert_eq!(m, primary, "the prefix is part of the id, not a provider");
    // The ordinary split still works when the tail is a real model id there.
    let m = reg
        .resolve_model_str("nvidia/minimaxai/minimax-m3", Some(&primary))
        .unwrap();
    assert_eq!(m, ModelRef::new("nvidia", "minimaxai/minimax-m3"));
}

#[test]
fn resolve_model_str_prefers_the_provider_that_lists_the_model() {
    // "or" LISTS the org-prefixed id; "local" is the primary. The spec must
    // resolve to "or", not get pinned onto the primary (which would 404).
    let mut specs = HashMap::new();
    specs.insert(
        "or".to_owned(),
        spec(ProviderKind::OpenRouter, "K", &["minimax/minimax-m3"]),
    );
    specs.insert(
        "local".to_owned(),
        spec(ProviderKind::Ollama, "K", &["minimax-m3"]),
    );
    let reg = ProviderRegistry::from_config(&specs);
    let primary = ModelRef::new("local", "minimax-m3");
    let m = reg
        .resolve_model_str("minimax/minimax-m3", Some(&primary))
        .unwrap();
    assert_eq!(m, ModelRef::new("or", "minimax/minimax-m3"));
    // A bare id listed by a provider resolves there too.
    let m = reg.resolve_model_str("minimax-m3", Some(&primary)).unwrap();
    assert_eq!(m, ModelRef::new("local", "minimax-m3"));
}

/// The same 404, reached by the OTHER route — the live 2026-08-11 titling repro.
///
/// The guard added for `model.review` only covers the case where the DEFAULT is
/// already this exact id. Titling resolves through `SessionManager::provider()`,
/// which passes the app's `current_model` STRING, and the owner's default was a
/// different provider's model entirely (`claude-sonnet-4-6` on anthropic). So
/// the guard did not fire, the prefix split did, and the host was asked for a
/// bare `nemotron-3-ultra-550b-a55b`: three `title generation call failed …
/// HTTP 404` lines in one session while chat turns on the same model succeeded.
///
/// The operator writing an id into `models:` is the same kind of authority as a
/// resolved default, so it now outranks the split.
#[test]
fn an_explicitly_listed_model_id_outranks_the_provider_prefix_split() {
    let mut specs = HashMap::new();
    specs.insert(
        "nvidia".to_owned(),
        spec(
            ProviderKind::Nvidia,
            "K",
            &["nvidia/nemotron-3-ultra-550b-a55b"],
        ),
    );
    let reg = ProviderRegistry::from_config(&specs);
    // A default pointing somewhere else entirely — exactly the shape that let
    // this through, since the exact-id guard cannot fire.
    let unrelated = ModelRef::new("anthropic", "claude-sonnet-4-6");
    for default in [None, Some(&unrelated)] {
        let m = reg
            .resolve_model_str("nvidia/nemotron-3-ultra-550b-a55b", default)
            .unwrap();
        assert_eq!(
            m,
            ModelRef::new("nvidia", "nvidia/nemotron-3-ultra-550b-a55b"),
            "a listed id must survive whole; splitting it asks the host for a \
             model it has never heard of (default: {default:?})"
        );
    }
}

/// The collision the first version of the listing rung got wrong (round 7, M-5).
///
/// Curated model lists routinely carry full `vendor/model` ids, so an
/// `openrouter` provider listing `anthropic/claude-opus-4-8` alongside a direct
/// `anthropic` provider is an ordinary config, not a contrived one. Letting ANY
/// listing beat the prefix split silently moved that spec from Anthropic to
/// OpenRouter — a different vendor, key and bill, with nothing failing to say
/// so. Only the NIM shape needs the listing to win, and there the listing
/// provider IS the prefix provider.
#[test]
fn a_listing_on_another_provider_does_not_steal_a_prefixed_id() {
    let mut specs = HashMap::new();
    specs.insert(
        "anthropic".to_owned(),
        spec(ProviderKind::Anthropic, "KA", &[]),
    );
    specs.insert(
        "openrouter".to_owned(),
        spec(
            ProviderKind::OpenRouter,
            "KO",
            &["anthropic/claude-opus-4-8"],
        ),
    );
    let reg = ProviderRegistry::from_config(&specs);
    assert_eq!(
        reg.resolve_model_str("anthropic/claude-opus-4-8", None)
            .unwrap(),
        ModelRef::new("anthropic", "claude-opus-4-8"),
        "the prefix names a real provider — another provider listing the string \
         must not re-route it there"
    );
    // With no such provider, the listing is the only claim and does apply.
    let mut only_or = HashMap::new();
    only_or.insert(
        "openrouter".to_owned(),
        spec(
            ProviderKind::OpenRouter,
            "KO",
            &["anthropic/claude-opus-4-8"],
        ),
    );
    let reg = ProviderRegistry::from_config(&only_or);
    assert_eq!(
        reg.resolve_model_str("anthropic/claude-opus-4-8", None)
            .unwrap(),
        ModelRef::new("openrouter", "anthropic/claude-opus-4-8"),
    );
}
