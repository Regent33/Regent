//! A hosted provider on its own host that is bound to the generic key is a
//! legacy binding, whatever the count; a provider on a foreign host owns the
//! generic var as its custom endpoint's key (#[path] unit tests).

use super::{migrations, move_key};
use crate::domain::config::{DeaconConfig, ProviderKind, ProviderSpec};
use std::cell::RefCell;
use std::collections::HashMap;

const SENTINEL: &str = "sentinel-generic-value-not-a-real-key";

/// `(name, kind, bound var, base_url)`.
fn cfg(providers: &[(&str, ProviderKind, &str, Option<&str>)]) -> DeaconConfig {
    let mut cfg = DeaconConfig::default();
    for (name, kind, bound, base) in providers {
        cfg.providers.insert(
            (*name).to_owned(),
            ProviderSpec {
                kind: *kind,
                api_key_env: (*bound).to_owned(),
                base_url: base.map(str::to_owned),
                ..ProviderSpec::default()
            },
        );
    }
    cfg
}

fn entries(cfg: &DeaconConfig) -> Vec<super::super::key_migration_list::Migration> {
    migrations(cfg, &|v| {
        (v == "REGENT_API_KEY").then(|| SENTINEL.to_owned())
    })
}

fn listed(cfg: &DeaconConfig) -> Vec<(String, String)> {
    entries(cfg)
        .into_iter()
        .map(|m| (m.provider, m.to))
        .collect()
}

fn pair(provider: &str, to: &str) -> (String, String) {
    (provider.into(), to.into())
}

#[test]
fn the_provider_left_behind_after_a_shared_key_moves_is_still_listed() {
    // The key was moved for groq (it is rebound now); mistral still reads it.
    let after = cfg(&[
        ("groq", ProviderKind::Groq, "GROQ_API_KEY", None),
        ("mistral", ProviderKind::Mistral, "REGENT_API_KEY", None),
    ]);
    assert_eq!(listed(&after), [pair("mistral", "MISTRAL_API_KEY")]);
    let found = entries(&after);
    assert!(found[0].rebind, "moving it repoints mistral too");
    assert!(!found[0].reason.contains(" and "), "single wording");
}

#[test]
fn a_single_hosted_provider_bound_alone_is_listed_and_the_move_clears_the_var() {
    let one = cfg(&[("orouter", ProviderKind::OpenRouter, "REGENT_API_KEY", None)]);
    assert_eq!(listed(&one), [pair("orouter", "OPENROUTER_API_KEY")]);

    let vars = RefCell::new(HashMap::from([(
        "REGENT_API_KEY".to_owned(),
        SENTINEL.to_owned(),
    )]));
    let mut rebinds = Vec::new();
    let removed = move_key(
        &one,
        ("REGENT_API_KEY", "OPENROUTER_API_KEY"),
        &|v| vars.borrow().get(v).cloned(),
        &mut |k, v| {
            vars.borrow_mut().insert(k.to_owned(), v.to_owned());
            Ok(())
        },
        &mut |k| Ok(vars.borrow_mut().remove(k).is_some()),
        &mut |p, v| {
            rebinds.push((p.to_owned(), v.to_owned()));
            Ok(())
        },
    );
    assert_eq!(removed, Ok(true), "nothing else reads the generic var");
    assert_eq!(rebinds, [pair("orouter", "OPENROUTER_API_KEY")]);
    assert!(!vars.borrow().contains_key("REGENT_API_KEY"));
}

#[test]
fn a_base_url_on_the_providers_own_host_is_still_a_legacy_binding() {
    let own = cfg(&[(
        "groq",
        ProviderKind::Groq,
        "REGENT_API_KEY",
        Some("https://api.groq.com/openai/v1"),
    )]);
    assert_eq!(listed(&own), [pair("groq", "GROQ_API_KEY")]);
}

#[test]
fn a_custom_endpoint_on_the_generic_key_is_never_listed_or_counted() {
    let foreign = Some("https://llm.internal.example/v1");
    let alone = cfg(&[("custom", ProviderKind::Openai, "REGENT_API_KEY", foreign)]);
    assert!(listed(&alone).is_empty());

    // Beside one hosted provider it does not make that one "shared".
    let beside = cfg(&[
        ("custom", ProviderKind::Openai, "REGENT_API_KEY", foreign),
        ("groq", ProviderKind::Groq, "REGENT_API_KEY", None),
    ]);
    assert_eq!(listed(&beside), [pair("groq", "GROQ_API_KEY")]);
    assert!(!entries(&beside)[0].reason.contains("custom"));
}

#[test]
fn every_reason_asks_instead_of_claiming_the_generic_key_is_the_providers() {
    // An install that was `openai @ gw.example` re-run onto the default host:
    // REGENT_API_KEY may hold the gateway's key, not OpenAI's.
    let mut openai = cfg(&[("openai", ProviderKind::Openai, "OPENAI_API_KEY", None)]);
    openai.model.provider = ProviderKind::Openai;
    let mut speech = DeaconConfig::default();
    speech.speech.asr.provider = "groq".into();
    let shared = cfg(&[
        ("groq", ProviderKind::Groq, "REGENT_API_KEY", None),
        ("mistral", ProviderKind::Mistral, "REGENT_API_KEY", None),
    ]);
    let single = cfg(&[("orouter", ProviderKind::OpenRouter, "REGENT_API_KEY", None)]);
    let all = |c: &DeaconConfig| {
        let vars = HashMap::from([
            ("REGENT_API_KEY", SENTINEL),
            ("REGENT_SPEECH_API_KEY", SENTINEL),
            ("REGENT_SEARCH_API_KEY", SENTINEL),
            ("REGENT_SEARCH_PROVIDER", "tavily"),
        ]);
        migrations(c, &|v| vars.get(v).map(|s| (*s).to_owned()))
    };

    let mut seen = 0;
    for c in [&openai, &speech, &shared, &single] {
        for m in all(c) {
            seen += 1;
            let r = &m.reason;
            assert!(r.contains("If ") && r.contains(&m.to), "{r}");
            assert!(!r.contains("used the generic key"), "{r}");
            assert!(!r.contains(SENTINEL));
            // A shared key's provider still reads the generic var after `to` is
            // set, so its row must say to press Move as well (critic K2/W1).
            let press = format!(
                "set {}, then press Move to point {} at it",
                m.to, m.provider
            );
            assert_eq!(r.contains(&press), m.rebind, "{r}");
        }
    }
    assert!(
        seen >= 6,
        "model, legacy, search and speech entries all checked: {seen}"
    );
}

#[test]
fn the_rpc_answer_says_which_rows_also_repoint_the_provider() {
    let single = cfg(&[("orouter", ProviderKind::OpenRouter, "REGENT_API_KEY", None)]);
    let answer = serde_json::to_value(entries(&single)).unwrap();
    assert_eq!(answer[0]["rebind"], true);

    let mut openai = cfg(&[("openai", ProviderKind::Openai, "OPENAI_API_KEY", None)]);
    openai.model.provider = ProviderKind::Openai;
    let answer = serde_json::to_value(entries(&openai)).unwrap();
    assert_eq!(answer[0]["rebind"], false);
}
