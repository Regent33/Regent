//! Unit tests for the key migration list and the one-click move. Env is a map
//! and the writers are fakes, so nothing touches the process or a real home.

use super::{migrations, move_key};
use crate::domain::config::{DeaconConfig, ProviderKind, ProviderSpec};
use std::cell::RefCell;
use std::collections::HashMap;

const SENTINEL: &str = "sentinel-generic-value-not-a-real-key";

fn cfg(providers: &[(&str, ProviderKind, &str)]) -> DeaconConfig {
    let mut cfg = DeaconConfig::default();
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

/// Groq bound to its own var and chosen as the main provider.
fn groq_main() -> DeaconConfig {
    let mut cfg = cfg(&[("groq", ProviderKind::Groq, "GROQ_API_KEY")]);
    cfg.model.provider = ProviderKind::Groq;
    cfg
}

fn env(pairs: &[(&str, &str)]) -> RefCell<HashMap<String, String>> {
    RefCell::new(
        pairs
            .iter()
            .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
            .collect(),
    )
}

fn list(cfg: &DeaconConfig, vars: &RefCell<HashMap<String, String>>) -> Vec<(String, String)> {
    migrations(cfg, &|v| vars.borrow().get(v).cloned())
        .into_iter()
        .map(|m| (m.from, m.to))
        .collect()
}

/// Runs `move_key` against the map, writing and removing through it.
fn run(
    cfg: &DeaconConfig,
    vars: &RefCell<HashMap<String, String>>,
    pair: (&str, &str),
) -> Result<bool, (i32, String)> {
    move_key(
        cfg,
        pair,
        &|v| vars.borrow().get(v).cloned(),
        &mut |k, v| {
            vars.borrow_mut().insert(k.to_owned(), v.to_owned());
            Ok(())
        },
        &mut |k| Ok(vars.borrow_mut().remove(k).is_some()),
        &mut |_, _| Ok(()),
    )
}

#[test]
fn a_provider_that_used_the_generic_key_gets_one_entry() {
    let cfg = groq_main();
    let vars = env(&[("REGENT_API_KEY", SENTINEL)]);
    assert_eq!(
        list(&cfg, &vars),
        vec![("REGENT_API_KEY".to_owned(), "GROQ_API_KEY".to_owned())]
    );
    let entries = migrations(&cfg, &|v| vars.borrow().get(v).cloned());
    assert_eq!(entries[0].provider, "groq");
    assert!(entries[0].reason.contains("GROQ_API_KEY"));
    assert!(!format!("{entries:?}").contains(SENTINEL), "names only");
}

#[test]
fn nothing_is_listed_when_nothing_needs_moving() {
    // custom is a custom endpoint (a foreign host): the generic key is its own
    let mut bound = cfg(&[("custom", ProviderKind::Openai, "REGENT_API_KEY")]);
    bound.providers.get_mut("custom").unwrap().base_url = Some("https://llm.example/v1".into());
    let vars = env(&[("REGENT_API_KEY", SENTINEL)]);
    assert!(list(&bound, &vars).is_empty());
    // the provider's own slot already holds a key
    let groq = groq_main();
    let filled = env(&[("REGENT_API_KEY", SENTINEL), ("GROQ_API_KEY_2", "other")]);
    assert!(list(&groq, &filled).is_empty());
    // no generic key set
    assert!(list(&groq, &env(&[])).is_empty());
    // a server you run is keyless
    let local = cfg(&[("lmstudio", ProviderKind::LmStudio, "")]);
    assert!(list(&local, &vars).is_empty());
}

#[test]
fn a_named_search_and_speech_provider_are_listed_too() {
    let mut cfg = DeaconConfig::default();
    cfg.speech.asr.provider = "groq".into();
    let vars = env(&[
        ("REGENT_SEARCH_API_KEY", SENTINEL),
        ("REGENT_SEARCH_PROVIDER", "tavily"),
        ("REGENT_SPEECH_API_KEY", SENTINEL),
    ]);
    let found = list(&cfg, &vars);
    assert!(found.contains(&("REGENT_SEARCH_API_KEY".into(), "TAVILY_API_KEY".into())));
    assert!(found.contains(&("REGENT_SPEECH_API_KEY".into(), "GROQ_API_KEY".into())));
}

#[test]
fn moving_copies_the_value_and_removes_the_generic_key_when_nothing_needs_it() {
    let cfg = groq_main();
    let vars = env(&[("REGENT_API_KEY", SENTINEL)]);
    assert_eq!(
        run(&cfg, &vars, ("REGENT_API_KEY", "GROQ_API_KEY")),
        Ok(true)
    );
    let vars = vars.borrow();
    assert!(vars.get("GROQ_API_KEY").is_some_and(|v| v == SENTINEL));
    assert!(vars.get("REGENT_API_KEY").is_none());
}

#[test]
fn a_pair_that_is_not_listed_is_refused_and_nothing_is_written() {
    let cfg = groq_main();
    let vars = env(&[("REGENT_API_KEY", SENTINEL)]);
    for pair in [
        ("REGENT_API_KEY", "OPENROUTER_API_KEY"),
        ("GROQ_API_KEY", "REGENT_API_KEY"),
        ("PATH", "GROQ_API_KEY"),
    ] {
        let (code, message) = run(&cfg, &vars, pair).unwrap_err();
        assert_eq!(code, -32602, "{pair:?}");
        assert!(!message.contains(SENTINEL));
    }
    assert!(vars.borrow().get("GROQ_API_KEY").is_none());
}

#[test]
fn the_generic_key_stays_while_another_provider_or_binding_still_needs_it() {
    // A provider bound to the generic key keeps it.
    let mut bound = cfg(&[
        ("groq", ProviderKind::Groq, "GROQ_API_KEY"),
        ("custom", ProviderKind::Openai, "REGENT_API_KEY"),
    ]);
    bound.model.provider = ProviderKind::Groq;
    let vars = env(&[("REGENT_API_KEY", SENTINEL)]);
    assert_eq!(
        run(&bound, &vars, ("REGENT_API_KEY", "GROQ_API_KEY")),
        Ok(false)
    );
    assert!(vars.borrow().contains_key("REGENT_API_KEY"));
}

#[test]
fn a_failed_write_reports_names_only() {
    let cfg = groq_main();
    let vars = env(&[("REGENT_API_KEY", SENTINEL)]);
    let (code, message) = move_key(
        &cfg,
        ("REGENT_API_KEY", "GROQ_API_KEY"),
        &|v| vars.borrow().get(v).cloned(),
        &mut |_, value| Err(format!("disk said no about {value}")),
        &mut |_| Ok(true),
        &mut |_, _| Ok(()),
    )
    .unwrap_err();
    assert_eq!(code, -32000);
    assert!(message.contains("GROQ_API_KEY") && !message.contains(SENTINEL));
}
