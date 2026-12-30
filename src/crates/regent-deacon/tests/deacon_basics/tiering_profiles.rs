use super::*;

// ADR-038 P0(b): `fixed_prefix_for` renders the `light` candidate profile —
// everything outside its minimal pinned set defers, regardless of use
// history — without touching a real session's catalog. These use the same
// `make_session_manager`/`ScriptedProvider` fixture as the tiering tests
// above (the unit-test module in `session_manager/build_tests.rs` has no DB/
// skills/provider fixture of its own to build a real catalog from).
#[tokio::test]
async fn light_profile_defs_fit_their_limit() {
    let dir = TempDir::new().unwrap();
    let provider = ScriptedProvider::with(vec![]);
    let (sm, _rx) = make_session_manager(&dir, provider);
    sm.install_admin(regent_deacon::AdminDeps::default());

    let (_light_prompt, light_defs) = sm.fixed_prefix_for(true).await.unwrap();

    // It was compared with the full set of a new home, which nearly caught up
    // when files could be written without a step to fetch the tool. That one
    // grows with use; this one is what a chat sends with every request.
    assert!(
        light_defs.len() <= 16_000,
        "light defs are {} bytes: what pays for more?",
        light_defs.len()
    );
    let light_names = visible_names(&light_defs);
    for pinned in [
        "memory_search",
        "session_search",
        "current_time",
        "skill_view",
        "read_file",
        "write_file",
        "file_edit",
        "terminal",
    ] {
        assert!(
            light_names.contains(&pinned.to_owned()),
            "{pinned} stays resident in light: {light_names:?}"
        );
    }
    // The config-level safety valve (web_search/apply_patch/…) is NOT the light
    // profile's pinned set — those defer under light even though they never
    // defer under full. Reading, writing and running commands did too, until
    // every other benchmark run fetched them first (2026-12-28).
    for full_only_pinned in ["web_search", "apply_patch"] {
        assert!(
            !light_names.contains(&full_only_pinned.to_owned()),
            "{full_only_pinned} should defer under light: {light_names:?}"
        );
    }
}

// P0 is measurement-only: the light candidate's SYSTEM_PROMPT + ledger bytes
// must be byte-identical to full's — only the tool-definitions payload
// shrinks. A regression here means `light` silently started trimming a
// protected block, which ADR-038 explicitly forbids.
#[tokio::test]
async fn light_profile_prompt_is_the_header_plus_full_bytes() {
    let dir = TempDir::new().unwrap();
    let provider = ScriptedProvider::with(vec![]);
    let (sm, _rx) = make_session_manager(&dir, provider);
    sm.install_admin(regent_deacon::AdminDeps::default());

    let (full_prompt, _full_defs) = sm.fixed_prefix_for(false).await.unwrap();
    let (light_prompt, _light_defs) = sm.fixed_prefix_for(true).await.unwrap();

    // ADR-038 P1: the two profiles must diverge in the FIRST line (implicit-
    // cache providers route on a hash of ~the first 256 tokens) and nowhere
    // else in the prompt — light is exactly the one-line header + full's
    // bytes, so the protected blocks stay verbatim in both.
    assert_eq!(
        light_prompt,
        format!("profile: light\n\n{full_prompt}"),
        "light must be the Tier-0 profile header + full's exact bytes"
    );
}

// `REGENT_COMPUTER_USE` is process-global, while this integration binary runs
// tests concurrently. Exercise the REAL catalog in isolated child processes so
// enabling the tool cannot leak into another test's catalog or token ceiling.
#[tokio::test]
async fn computer_use_residency_matches_the_enabled_runtime_catalog() {
    const INNER: &str = "REGENT_TEST_COMPUTER_USE_PROFILE";
    if let Ok(mode) = std::env::var(INNER) {
        let dir = TempDir::new().unwrap();
        let provider = ScriptedProvider::with(vec![]);
        let mut tools = regent_deacon::ToolsConfig::default();
        // Simulate an old config that explicitly deferred computer_use. The
        // direct-automation rule must override it in BOTH prompt profiles.
        tools.deferred.push("computer_use".to_owned());
        let (sm, _rx) = make_session_manager_with_tools(&dir, provider, tools);
        sm.install_admin(regent_deacon::AdminDeps::default());

        let (_, full) = sm.fixed_prefix_for(false).await.unwrap();
        let (_, light) = sm.fixed_prefix_for(true).await.unwrap();
        let expected = mode == "enabled";
        for (profile, defs) in [("full", full), ("light", light)] {
            assert_eq!(
                visible_names(&defs)
                    .iter()
                    .any(|name| name == "computer_use"),
                expected,
                "computer_use presence in the built {profile} catalog must match the runtime flag"
            );
        }
        return;
    }

    let exe = std::env::current_exe().unwrap();
    for mode in ["disabled", "enabled"] {
        let mut command = std::process::Command::new(&exe);
        command
            .args([
                "--exact",
                "tiering::profiles::computer_use_residency_matches_the_enabled_runtime_catalog",
                "--nocapture",
            ])
            .env(INNER, mode);
        if mode == "enabled" {
            command.env("REGENT_COMPUTER_USE", "1");
        } else {
            command.env_remove("REGENT_COMPUTER_USE");
        }
        let output = command.output().unwrap();
        assert!(
            output.status.success(),
            "isolated {mode} catalog check failed:\nstdout:\n{}\nstderr:\n{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
    }
}
