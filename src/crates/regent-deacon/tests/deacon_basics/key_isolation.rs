//! A5: a key is only ever sent to the host it was issued for.
//!
//! With ONLY a generic var set (`REGENT_API_KEY`, `REGENT_SEARCH_API_KEY`,
//! `REGENT_SPEECH_API_KEY`) to a sentinel, no resolver may hand the sentinel to
//! a provider that has its own var. The sentinel is never printed: every
//! assertion is on absence.

use regent_deacon::domain::config::{ProviderKind, ProviderSpec};
use regent_deacon::{ProviderRegistry, RegistryError};
use regent_kernel::{ModelRef, key_var_for_host};
use regent_tools::infra::search_providers::{provider_from_name, resolve_key as search_key};
use std::sync::Mutex;

static ENV: Mutex<()> = Mutex::new(());
const SENTINEL: &str = "sentinel-generic-key-not-a-real-secret";
const GENERIC: [&str; 3] = [
    "REGENT_API_KEY",
    "REGENT_SEARCH_API_KEY",
    "REGENT_SPEECH_API_KEY",
];

/// Sets the generic vars to the sentinel and clears `clear`; restores on drop.
struct EnvGuard {
    _lock: std::sync::MutexGuard<'static, ()>,
    saved: Vec<(String, Option<std::ffi::OsString>)>,
}

impl EnvGuard {
    fn generic_only(clear: &[&str]) -> Self {
        let lock = ENV.lock().unwrap_or_else(|e| e.into_inner());
        let mut guard = Self {
            _lock: lock,
            saved: Vec::new(),
        };
        for var in clear {
            guard.set(var, None);
        }
        for var in GENERIC {
            guard.set(var, Some(SENTINEL));
        }
        guard
    }

    fn set(&mut self, var: &str, value: Option<&str>) {
        self.saved.push((var.to_owned(), std::env::var_os(var)));
        // SAFETY: serialized on ENV; no other test in this binary touches these vars.
        unsafe {
            match value {
                Some(v) => std::env::set_var(var, v),
                None => std::env::remove_var(var),
            }
        }
    }
}

impl Drop for EnvGuard {
    fn drop(&mut self) {
        for (var, old) in self.saved.drain(..).rev() {
            // SAFETY: as in `set`.
            unsafe {
                match old {
                    Some(v) => std::env::set_var(&var, v),
                    None => std::env::remove_var(&var),
                }
            }
        }
    }
}

#[test]
fn no_model_provider_resolves_a_generic_key() {
    let _env = EnvGuard::generic_only(&[]);
    for kind in ProviderKind::ALL {
        assert!(
            kind.resolve_key() != SENTINEL,
            "{kind:?} resolved a generic key"
        );
    }
}

#[test]
fn no_search_provider_resolves_a_generic_key() {
    let _env = EnvGuard::generic_only(&[]);
    for name in [
        "brave",
        "tavily",
        "serpapi",
        "exa",
        "google_cse",
        "duckduckgo",
    ] {
        let provider = provider_from_name(name).expect(name);
        let key = search_key(provider.as_ref());
        assert!(
            key.as_deref() != Some(SENTINEL),
            "{name} resolved a generic key"
        );
    }
}

#[test]
fn only_a_custom_speech_endpoint_reads_the_speech_key() {
    use regent_deacon::application::speech_factory::resolve_key;
    let _env = EnvGuard::generic_only(&[]);
    for p in regent_speech::SPEECH_PROVIDERS {
        let key = resolve_key(p.id);
        if p.id == "custom" {
            assert!(key == SENTINEL, "custom reads REGENT_SPEECH_API_KEY");
        } else {
            assert!(key != SENTINEL, "{} resolved a generic key", p.id);
        }
    }
    // An unlisted provider is reached through base_url: a custom endpoint.
    assert!(resolve_key("my-own-server") == SENTINEL);
}

#[test]
fn the_host_table_agrees_with_every_hosted_provider_kind() {
    for kind in ProviderKind::ALL {
        let (base, _) = kind.openai_base_path();
        // No exemptions: a kind's own key never goes to another kind's host.
        match key_var_for_host(base) {
            Some(var) => assert_eq!(var, kind.key_env_var(), "{kind:?}"),
            None => assert!(
                kind.is_local(),
                "{kind:?}: {base} has no key var in key_hosts"
            ),
        }
    }
}

fn registry(var: &str) -> ProviderRegistry {
    let spec = ProviderSpec {
        kind: ProviderKind::Groq,
        api_key_env: var.to_owned(),
        models: vec!["llama-3.3-70b".to_owned()],
        ..ProviderSpec::default()
    };
    ProviderRegistry::from_config(&[("groq".to_owned(), spec)].into())
}

fn groq_model() -> ModelRef {
    ModelRef {
        provider: "groq".into(),
        model: "llama-3.3-70b".into(),
        key_slot: None,
    }
}

#[test]
fn a_config_binding_to_the_generic_var_still_resolves() {
    let _env = EnvGuard::generic_only(&["GROQ_API_KEY"]);
    assert!(
        registry("REGENT_API_KEY")
            .provider_for(&groq_model())
            .is_ok()
    );
}

#[test]
fn an_unbound_provider_is_missing_its_own_key_not_handed_the_generic_one() {
    let _env = EnvGuard::generic_only(&["GROQ_API_KEY"]);
    let error = registry("GROQ_API_KEY").provider_for(&groq_model()).err();
    assert!(
        matches!(error, Some(RegistryError::MissingKey { ref env, .. }) if env == "GROQ_API_KEY"),
        "expected MissingKey naming GROQ_API_KEY"
    );
}
