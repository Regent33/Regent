//! `manage_keys` set / list / delete against a real `.env` (moved from an
//! inline module to the repo's tests/ folder convention).

use super::*;

#[test]
fn set_list_delete_roundtrip_masks_and_protects() {
    let dir = tempfile::tempdir().unwrap();
    // SAFETY: single-threaded test; we set REGENT_HOME for env_path().
    unsafe { std::env::set_var("REGENT_HOME", dir.path()) };

    let set =
        run_key_action(&json!({"action":"set","name":"tavily_api_key","value":"tvly-secret-1234"}));
    assert!(set.contains("\"success\":true"));
    assert!(set.contains("****1234"));
    assert!(
        !set.contains("tvly-secret-1234"),
        "full key must never be echoed"
    );

    let listed = run_key_action(&json!({"action":"list"}));
    assert!(listed.contains("TAVILY_API_KEY"));
    assert!(listed.contains("****1234"));

    // Masked from the moment it is saved, not from the next start.
    run_key_action(&json!({"action":"set","name":"TAVILY_API_KEY","value":"opaque-made-up-77"}));
    assert!(regent_kernel::holds_own_key("it said opaque-made-up-77"));

    // Protected keys are refused.
    let prot = run_key_action(&json!({"action":"set","name":"REGENT_API_KEY","value":"x"}));
    assert!(prot.contains("protected"));

    // A name with '=' must be REFUSED, never reach set_var (which panics on
    // a key containing '='). Returns a tool error instead of crashing.
    let bad = run_key_action(&json!({"action":"set","name":"A=B","value":"x"}));
    assert!(
        bad.contains("identifier"),
        "malformed key name rejected: {bad}"
    );

    // A value with a newline must be refused — else it injects a second
    // `.env` line (here a fake protected key) that would load next start.
    let inj = run_key_action(
        &json!({"action":"set","name":"TAVILY_API_KEY","value":"ok\nREGENT_API_KEY=evil"}),
    );
    assert!(
        inj.contains("newlines"),
        "value newline injection rejected: {inj}"
    );

    for action in ["set", "delete"] {
        let runtime =
            run_key_action(&json!({"action":action,"name":"REGENT_AUTO_APPROVE","value":"1"}));
        assert!(
            runtime.contains("managed credential catalog"),
            "runtime flag reached key storage through {action}: {runtime}"
        );
    }

    let numbered =
        run_key_action(&json!({"action":"set","name":"TAVILY_API_KEY_2","value":"backup"}));
    assert!(
        numbered.contains("\"success\":true"),
        "canonical numbered slot rejected: {numbered}"
    );
    let numbered_list = run_key_action(&json!({"action":"list"}));
    assert!(
        numbered_list.contains("TAVILY_API_KEY_2"),
        "configured numbered slot hidden from list: {numbered_list}"
    );
    let bad_slot = run_key_action(&json!({"action":"set","name":"TAVILY_API_KEY_9","value":"bad"}));
    assert!(bad_slot.contains("managed credential catalog"));

    let nul = run_key_action(&json!({"action":"set","name":"TAVILY_API_KEY","value":"bad\0value"}));
    assert!(nul.contains("null bytes"), "NUL rejected: {nul}");

    let del = run_key_action(&json!({"action":"delete","name":"TAVILY_API_KEY"}));
    assert!(del.contains("removed"));
}
