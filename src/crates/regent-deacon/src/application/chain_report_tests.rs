use super::*;

const NIM_ID: &str = "nvidia/nemotron-3-ultra-550b-a55b";

/// `nvidia` (primary, key var `nv`), `groq` (key var `gq`), `openrouter` (`or`).
fn config(nv: &str, gq: &str, or: &str, auto: bool) -> DeaconConfig {
    serde_yaml::from_str(&format!(
        "_config_version: 3
providers:
  nvidia: {{ kind: nvidia, api_key_env: {nv}, models: ['{NIM_ID}'] }}
  groq: {{ kind: groq, api_key_env: {gq}, models: [llama] }}
  openrouter: {{ kind: openrouter, api_key_env: {or}, models: [glm] }}
agents_defaults:
  primary: {{ provider: nvidia, model: '{NIM_ID}' }}
  auto_fallback: {auto}
"
    ))
    .unwrap()
}

fn set(var: &str) {
    unsafe { std::env::set_var(var, "k") };
}

#[test]
fn the_chain_is_shown_in_plain_words_and_names_what_was_skipped() {
    let (nv, or) = ("REGENT_TEST_CHAIN_A_NV", "REGENT_TEST_CHAIN_A_OR");
    set(nv);
    set(or);
    let cfg = config(nv, "REGENT_TEST_CHAIN_A_GQ_UNSET", or, true);
    let report = chain_report_for(&cfg, &format!("nvidia/{NIM_ID}")).unwrap();
    assert_eq!(report.chain.len(), 3, "main + groq + openrouter");
    assert_eq!(
        report.summary,
        "Fallbacks: openrouter/glm (groq/llama skipped: no key (set REGENT_TEST_CHAIN_A_GQ_UNSET))"
    );
    // The provider is named once: never `nvidia/nvidia/…`.
    assert_eq!(report.chain[0].label, NIM_ID);
    assert!(!report.summary.contains("nvidia/nvidia/"));
    assert_eq!(
        report.chain[0].host.as_deref(),
        Some("integrate.api.nvidia.com")
    );
}

#[test]
fn switching_the_toggle_off_says_there_are_no_automatic_fallbacks() {
    let (nv, or) = ("REGENT_TEST_CHAIN_B_NV", "REGENT_TEST_CHAIN_B_OR");
    set(nv);
    set(or);
    let cfg = config(nv, "REGENT_TEST_CHAIN_B_GQ_UNSET", or, false);
    let report = chain_report_for(&cfg, &format!("nvidia/{NIM_ID}")).unwrap();
    assert!(!report.auto_fallback);
    assert_eq!(report.chain.len(), 1);
    assert_eq!(
        report.summary,
        "Fallbacks: none (automatic fallback is off)"
    );
}

#[test]
fn a_main_model_with_no_key_is_said_plainly_and_does_not_offer_a_swap() {
    let or = "REGENT_TEST_CHAIN_C_OR";
    set(or);
    let cfg = config(
        "REGENT_TEST_CHAIN_C_NV_UNSET",
        "REGENT_TEST_CHAIN_C_GQ_UNSET",
        or,
        true,
    );
    let report = chain_report_for(&cfg, &format!("nvidia/{NIM_ID}")).unwrap();
    assert!(
        report.summary.starts_with(&format!(
            "Main model {NIM_ID} can't run: no key (set REGENT_TEST_CHAIN_C_NV_UNSET)"
        )),
        "{}",
        report.summary
    );
    assert!(
        report.summary.contains("will not switch"),
        "{}",
        report.summary
    );
}

#[test]
fn no_primary_means_the_single_legacy_provider_and_no_report() {
    let cfg: DeaconConfig = serde_yaml::from_str("_config_version: 3\n").unwrap();
    assert!(chain_report_for(&cfg, "claude-sonnet-4-6").is_none());
}
