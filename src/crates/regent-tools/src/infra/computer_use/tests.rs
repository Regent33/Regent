use super::dispatch::{act_unless_human, is_blind_close_combo};
use super::fakes::FakeEyes;
use super::*;
use crate::domain::contracts::{ApprovalDecision, ApprovalHandler, DenyAll};
use serde_json::json;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};

struct MockBackend {
    last: Mutex<Option<Action>>,
}
#[async_trait]
impl ComputerBackend for MockBackend {
    async fn act(&self, action: &Action) -> Result<ActOutput, RegentError> {
        *self.last.lock().unwrap() = Some(action.clone());
        Ok(ActOutput {
            note: "mock".into(),
            image_path: None,
        })
    }
}

fn ctx(approval: Arc<dyn ApprovalHandler>) -> ToolContext {
    ToolContext::new(std::env::temp_dir(), approval)
}

#[test]
fn on_path_rejects_a_missing_binary_and_finds_a_real_one() {
    assert!(!on_path("definitely-not-a-real-binary-xyz"));
    // An explicit path is checked directly, not searched.
    assert!(!on_path("C:/definitely/not/here/cua-driver.exe"));
    assert!(on_path(if cfg!(windows) { "cmd" } else { "sh" }));
}

#[test]
fn screen_and_target_safety_are_explicit_in_the_schema() {
    let def = definition();
    assert!(def.description.contains("screen in ONE call"));
    assert!(def.description.contains("NEVER use blind alt+f4"));
    assert!(def.description.contains("NEVER ask permission"));
    assert!(def.description.contains("every step you can plan now"));
    assert!(def.description.contains("nothing for the window in front"));
    let says = def.parameters["properties"]["say"].to_string();
    assert!(says.contains("completes all they asked"), "{says}");
    let actions = def.parameters["properties"]["action"]["enum"]
        .as_array()
        .unwrap();
    for action in [
        "screenshot",
        "list_windows",
        "close_window",
        "list_tabs",
        "select_tab",
        "close_tab",
    ] {
        assert!(actions.iter().any(|value| value == action), "{action}");
    }
}

#[test]
fn observation_is_ungated_but_target_changes_are_mutating() {
    assert!(!Action::Screenshot.is_mutating());
    assert!(!Action::ListWindows.is_mutating());
    assert!(!Action::ListTabs { window_id: 42 }.is_mutating());
    assert!(Action::FocusWindow { window_id: 42 }.is_mutating());
    assert!(Action::CloseWindow { window_id: 42 }.is_mutating());
    assert!(
        Action::CloseTab {
            window_id: 42,
            target: "docs".into()
        }
        .is_mutating()
    );
}

#[test]
fn blind_close_shortcuts_are_blocked_before_the_focused_app_can_receive_them() {
    for combo in [
        "alt+f4",
        " ALT + F4 ",
        "ctrl+w",
        "control+w",
        "cmd+w",
        "cmd+q",
    ] {
        assert!(is_blind_close_combo(combo), "{combo}");
    }
    for combo in ["ctrl+s", "ctrl+t", "alt+tab", "enter"] {
        assert!(!is_blind_close_combo(combo), "{combo}");
    }
}

#[test]
fn nested_vision_errors_fail_the_combined_screen_action() {
    assert!(!vision_succeeded(
        &json!({"error": "vision route unavailable"})
    ));
    assert!(!vision_succeeded(&json!({"success": false})));
    assert!(vision_succeeded(
        &json!({"success": true, "analysis": "screen"})
    ));
    assert!(vision_succeeded(&Value::Null));
}

// One env-touching test (REGENT_COMPUTER_USE is process-global — keeping it in a
// single test avoids a parallel-test race on the variable).
fn catalog_has_computer_use() -> bool {
    crate::application::registry::core_catalog_from_env()
        .unwrap()
        .definitions()
        .iter()
        .any(|definition| definition.name == "computer_use")
}

#[tokio::test]
async fn feature_flag_then_approval_gating() {
    unsafe { std::env::remove_var("REGENT_COMPUTER_USE") };
    // Registration is gated on the same flag as execution: with the flag unset
    // the tool is not even in the catalog — this is exactly the gateway bug
    // (the flag never reached the process, so chat had no computer_use).
    assert!(
        !catalog_has_computer_use(),
        "computer_use must be absent when the flag is unset"
    );
    let tool = ComputerUseTool::new(
        Arc::new(MockBackend {
            last: Mutex::new(None),
        }),
        // No display: a screenshot is the backend's.
        Arc::new(FakeEyes {
            capture_works: false,
            ..FakeEyes::new()
        }),
    );
    let out = tool
        .execute(json!({"action": "screenshot"}), &ctx(Arc::new(DenyAll)))
        .await
        .unwrap();
    assert!(out.contains("REGENT_COMPUTER_USE"), "disabled: {out}");

    unsafe { std::env::set_var("REGENT_COMPUTER_USE", "1") };
    assert!(
        catalog_has_computer_use(),
        "computer_use must be registered once the flag is on"
    );
    let out = tool
        .execute(json!({"action": "screenshot"}), &ctx(Arc::new(DenyAll)))
        .await
        .unwrap();
    assert!(out.contains("\"ok\":true"), "screenshot ungated: {out}");

    struct Rec(AtomicBool);
    #[async_trait]
    impl ApprovalHandler for Rec {
        async fn request(&self, _: &str, _: &str, _: &str) -> ApprovalDecision {
            self.0.store(true, Ordering::SeqCst);
            ApprovalDecision::Deny
        }
    }
    let rec = Arc::new(Rec(AtomicBool::new(false)));
    let out = tool
        .execute(
            json!({"action": "click", "x": 1, "y": 2}),
            &ctx(rec.clone()),
        )
        .await
        .unwrap();
    assert!(out.contains("denied by approval"), "click gated: {out}");
    assert!(rec.0.load(Ordering::SeqCst), "approval gate consulted");
    unsafe { std::env::remove_var("REGENT_COMPUTER_USE") };
}

/// The runaway-typing bug: a stopped turn drops the tool future, and the
/// PowerShell child it spawned must die WITH it. It did not — SendKeys kept
/// typing a 3.6k-char document into every window the user switched to.
/// Modelled here as a script that sleeps, then writes a marker: drop the
/// future early and the marker must never appear.
#[cfg(windows)]
#[tokio::test]
async fn dropping_a_running_action_kills_its_powershell_child() {
    use std::time::Duration;
    let dir = tempfile::tempdir().unwrap();
    let marker = dir.path().join("alive.txt");
    let ready = dir.path().join("started.txt");
    let script = format!(
        "[IO.File]::WriteAllText({}, $PSCommandPath); Start-Sleep -Seconds 2; Set-Content -LiteralPath {} -Value 'still alive'",
        super::ps_quote(&ready.display().to_string()),
        super::ps_quote(&marker.display().to_string())
    );
    let running = tokio::spawn(async move { super::powershell::run_ps(&script).await });
    // Observe the actual child starting. A concurrent action may own other
    // regent-cu scripts in TEMP, so check only the path this child reports.
    let path = tokio::time::timeout(Duration::from_secs(15), async {
        loop {
            if let Ok(path) = std::fs::read_to_string(&ready)
                && std::path::Path::new(&path).is_file()
            {
                break std::path::PathBuf::from(path);
            }
            assert!(
                !running.is_finished(),
                "PowerShell exited before signalling"
            );
            tokio::time::sleep(Duration::from_millis(25)).await;
        }
    })
    .await
    .expect("child did not start");
    running.abort();
    assert!(running.await.unwrap_err().is_cancelled());
    tokio::time::sleep(Duration::from_secs(3)).await;
    assert!(
        !marker.exists(),
        "PowerShell outlived the dropped tool future"
    );
    assert!(!path.exists(), "leaked temp script: {path:?}");
}

/// Blind audit 2026-10-17: "the user outranks the agent" lived inside the
/// PowerShell backend, so the CUA backend (the default whenever `cua-driver`
/// is on PATH) typed and clicked straight through a person at the keyboard.
/// The race now sits in the dispatch every backend goes through.
#[tokio::test]
async fn a_person_at_the_keyboard_stops_any_backend_mid_action() {
    struct SlowBackend;
    #[async_trait]
    impl ComputerBackend for SlowBackend {
        async fn act(&self, _: &Action) -> Result<ActOutput, RegentError> {
            tokio::time::sleep(std::time::Duration::from_secs(10)).await;
            Ok(ActOutput {
                note: "finished".into(),
                image_path: None,
            })
        }
    }
    let _guard = human::TEST_INPUT.lock().await;
    let started = std::time::Instant::now();
    // An addressed action: the foreground guard never refuses it, so the
    // test does not depend on which window is in front of the desk.
    let click = Action::FocusWindow { window_id: 1 };
    let person = async {
        tokio::time::sleep(std::time::Duration::from_millis(200)).await;
        human::note_human_input();
    };
    let (out, ()) = tokio::join!(
        act_unless_human(&SlowBackend, &super::rig::CALM, &click),
        person
    );
    assert!(out.unwrap().is_none(), "the action must not finish");
    assert!(started.elapsed() < std::time::Duration::from_secs(2));
}
