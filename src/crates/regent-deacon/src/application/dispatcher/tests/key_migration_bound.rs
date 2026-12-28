//! Which providers the migration list names: only ones that really read the
//! generic key, matching what the registry does (empty `api_key_env` is
//! keyless). Env is a map; nothing touches the process (#[path] unit tests).

use super::{migrations, move_key};
use crate::domain::config::{DeaconConfig, ProviderKind, ProviderSpec};
use std::cell::RefCell;
use std::collections::HashMap;

const SENTINEL: &str = "sentinel-generic-value-not-a-real-key";

fn cfg(main: ProviderKind, providers: &[(&str, ProviderKind, &str)]) -> DeaconConfig {
    let mut cfg = DeaconConfig::default();
    cfg.model.provider = main;
    for (name, kind, bound) in providers {
        cfg.providers.insert(
            (*name).to_owned(),
            ProviderSpec {
                kind: *kind,
                api_key_env: (*bound).to_owned(),
                ..ProviderSpec::default()
            },
        );
    }
    cfg
}

fn list(cfg: &DeaconConfig, vars: &[(&str, &str)]) -> Vec<(String, String, String)> {
    let vars: HashMap<_, _> = vars.iter().copied().collect();
    migrations(cfg, &|v| vars.get(v).map(|s| (*s).to_owned()))
        .into_iter()
        .map(|m| (m.from, m.to, m.provider))
        .collect()
}

fn row(to: &str, provider: &str) -> (String, String, String) {
    ("REGENT_API_KEY".into(), to.into(), provider.into())
}

#[test]
fn a_keyless_provider_is_not_listed_as_a_generic_key_user() {
    // openrouter is bound to the generic key (a legacy binding, listed); groq
    // was hand-added with no binding, which the registry reads as keyless:
    // moving the OpenRouter key into GROQ_API_KEY would be the leak.
    let cfg = cfg(
        ProviderKind::OpenRouter,
        &[
            ("openrouter", ProviderKind::OpenRouter, "REGENT_API_KEY"),
            ("groq", ProviderKind::Groq, ""),
        ],
    );
    assert_eq!(
        list(&cfg, &[("REGENT_API_KEY", SENTINEL)]),
        [row("OPENROUTER_API_KEY", "openrouter")]
    );
}

#[test]
fn two_hosted_providers_on_one_generic_key_each_get_an_entry() {
    let cfg = cfg(
        ProviderKind::Groq,
        &[
            ("groq", ProviderKind::Groq, "REGENT_API_KEY"),
            ("mistral", ProviderKind::Mistral, "REGENT_API_KEY"),
            ("local", ProviderKind::LmStudio, "REGENT_API_KEY"),
        ],
    );
    let found = list(&cfg, &[("REGENT_API_KEY", SENTINEL)]);
    assert_eq!(
        found,
        [
            row("GROQ_API_KEY", "groq"),
            row("MISTRAL_API_KEY", "mistral")
        ]
    );
    let vars: HashMap<_, _> = HashMap::from([("REGENT_API_KEY", SENTINEL)]);
    let reasons = migrations(&cfg, &|v| vars.get(v).map(|s| (*s).to_owned()));
    assert!(reasons[0].reason.contains("bound to both groq and mistral"));
    assert!(reasons[0].reason.contains("only one"));
}

#[test]
fn a_config_with_no_providers_map_names_its_provider() {
    let cfg = cfg(ProviderKind::Groq, &[]);
    assert_eq!(
        list(&cfg, &[("REGENT_API_KEY", SENTINEL)]),
        [row("GROQ_API_KEY", "groq")]
    );
    // REGENT_PROVIDER wins over the config's provider, as it does at runtime.
    let found = list(
        &cfg,
        &[("REGENT_API_KEY", SENTINEL), ("REGENT_PROVIDER", "mistral")],
    );
    assert_eq!(found, [row("MISTRAL_API_KEY", "mistral")]);
    // Already has its own key, or nothing generic is set.
    assert!(
        list(
            &cfg,
            &[("REGENT_API_KEY", SENTINEL), ("GROQ_API_KEY", "own")]
        )
        .is_empty()
    );
    assert!(list(&cfg, &[]).is_empty());
}

/// What `move_key` answers: removed-the-source, or `(code, message)`.
type Moved = Result<bool, (i32, String)>;

/// `move_key` against a map env; returns the result and the rebinds made.
fn run(
    cfg: &DeaconConfig,
    vars: &RefCell<HashMap<String, String>>,
    to: &str,
) -> (Moved, Vec<(String, String)>) {
    let mut rebinds = Vec::new();
    let result = move_key(
        cfg,
        ("REGENT_API_KEY", to),
        &|v| vars.borrow().get(v).cloned(),
        &mut |k, v| {
            vars.borrow_mut().insert(k.to_owned(), v.to_owned());
            Ok(())
        },
        &mut |k| Ok(vars.borrow_mut().remove(k).is_some()),
        &mut |provider, var| {
            rebinds.push((provider.to_owned(), var.to_owned()));
            Ok(())
        },
    );
    (result, rebinds)
}

fn map(pairs: &[(&str, &str)]) -> RefCell<HashMap<String, String>> {
    RefCell::new(
        pairs
            .iter()
            .map(|(k, v)| ((*k).into(), (*v).into()))
            .collect(),
    )
}

fn shared_config() -> DeaconConfig {
    cfg(
        ProviderKind::Groq,
        &[
            ("groq", ProviderKind::Groq, "REGENT_API_KEY"),
            ("mistral", ProviderKind::Mistral, "REGENT_API_KEY"),
        ],
    )
}

#[test]
fn moving_a_shared_key_rebinds_that_provider_and_keeps_the_generic_var() {
    let vars = map(&[("REGENT_API_KEY", SENTINEL)]);
    let (result, rebinds) = run(&shared_config(), &vars, "GROQ_API_KEY");
    // Mistral is still bound to the generic var, so it stays.
    assert_eq!(result, Ok(false));
    assert_eq!(rebinds, [("groq".to_owned(), "GROQ_API_KEY".to_owned())]);
    let vars = vars.borrow();
    assert_eq!(vars.get("GROQ_API_KEY").map(String::as_str), Some(SENTINEL));
    assert!(vars.contains_key("REGENT_API_KEY"));
}

#[test]
fn a_rebind_never_overwrites_a_key_the_provider_already_has() {
    let vars = map(&[("REGENT_API_KEY", SENTINEL), ("GROQ_API_KEY", "its-own")]);
    let (result, rebinds) = run(&shared_config(), &vars, "GROQ_API_KEY");
    assert_eq!(result, Ok(false));
    assert_eq!(rebinds.len(), 1, "still pointed at its own var");
    assert_eq!(vars.borrow()["GROQ_API_KEY"], "its-own");
}

#[test]
fn a_legacy_move_removes_the_generic_var_once_nothing_is_bound_to_it() {
    let vars = map(&[("REGENT_API_KEY", SENTINEL)]);
    let (result, rebinds) = run(&cfg(ProviderKind::Groq, &[]), &vars, "GROQ_API_KEY");
    assert_eq!(result, Ok(true));
    assert!(rebinds.is_empty(), "no providers map to rewrite");
    assert!(!vars.borrow().contains_key("REGENT_API_KEY"));
    assert!(vars.borrow().contains_key("GROQ_API_KEY"));
}

#[test]
fn a_failed_rebind_reports_names_only() {
    let vars = map(&[("REGENT_API_KEY", SENTINEL)]);
    let (code, message) = move_key(
        &shared_config(),
        ("REGENT_API_KEY", "GROQ_API_KEY"),
        &|v| vars.borrow().get(v).cloned(),
        &mut |_, _| Ok(()),
        &mut |_| Ok(true),
        &mut |_, _| Err(format!("config said no near {SENTINEL}")),
    )
    .unwrap_err();
    assert_eq!(code, -32000);
    assert!(message.contains("groq") && !message.contains(SENTINEL));
}

#[test]
fn the_validated_config_write_repoints_one_providers_key_var() {
    let home = tempfile::tempdir().unwrap();
    let yaml = "providers:\n  groq: {kind: groq, api_key_env: REGENT_API_KEY}\n  \
                mistral: {kind: mistral, api_key_env: REGENT_API_KEY}\n";
    std::fs::write(home.path().join("config.yaml"), yaml).unwrap();
    let edit = [(
        "providers.groq.api_key_env".to_owned(),
        "GROQ_API_KEY".into(),
    )];

    let (_, cfg) = super::set_config_paths(home.path(), &edit).unwrap();

    assert_eq!(cfg.providers["groq"].api_key_env, "GROQ_API_KEY");
    assert_eq!(cfg.providers["mistral"].api_key_env, "REGENT_API_KEY");
}

/// Critic K1: groq is bound alone to the generic key, and its own var already
/// holds a different key set by hand. Move rebinds groq and never deletes the
/// only copy of the generic key's value; it goes once that value is in `to`.
#[test]
fn a_move_never_deletes_a_key_it_did_not_copy() {
    let alone = cfg(
        ProviderKind::Groq,
        &[("groq", ProviderKind::Groq, "REGENT_API_KEY")],
    );
    let vars = map(&[
        ("REGENT_API_KEY", SENTINEL),
        ("GROQ_API_KEY", "own-value-B"),
    ]);
    let (result, rebinds) = run(&alone, &vars, "GROQ_API_KEY");
    assert_eq!(result, Ok(false), "removed_from: false");
    assert_eq!(rebinds, [("groq".to_owned(), "GROQ_API_KEY".to_owned())]);
    let holds = |var: &str, want: &str| vars.borrow().get(var).is_some_and(|v| v == want);
    assert!(holds("REGENT_API_KEY", SENTINEL), "REGENT_API_KEY kept");
    assert!(
        holds("GROQ_API_KEY", "own-value-B"),
        "GROQ_API_KEY untouched"
    );

    // The same value already in `to` (trimmed): `from` is a duplicate, so it goes.
    let padded = format!(" {SENTINEL} ");
    let same = map(&[("REGENT_API_KEY", SENTINEL), ("GROQ_API_KEY", &padded)]);
    assert_eq!(run(&alone, &same, "GROQ_API_KEY").0, Ok(true));
    assert!(!same.borrow().contains_key("REGENT_API_KEY"));
}
