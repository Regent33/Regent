//! Unit tests for `approval`.

use super::*;

/// Auto mode is read per request, not cached: switching it OFF in the app
/// has to reach a gateway that has been running for days. The env var is
/// process-global, so this test owns the config-file path only.
#[test]
fn auto_approve_follows_the_config_file_between_calls() {
    let dir = tempfile::tempdir().expect("tempdir");
    // SAFETY: single-threaded test; no other thread reads REGENT_HOME here.
    unsafe {
        std::env::set_var("REGENT_HOME", dir.path());
        std::env::remove_var("REGENT_AUTO_APPROVE");
    }

    // No config at all → never auto-approve.
    assert!(!auto_approve_enabled(), "must fail closed without config");

    let config = dir.path().join("config.yaml");
    std::fs::write(&config, "tools:\n  auto_approve: true\n").unwrap();
    assert!(auto_approve_enabled(), "on when the file says on");

    std::fs::write(&config, "tools:\n  auto_approve: false\n").unwrap();
    assert!(!auto_approve_enabled(), "OFF must apply without a restart");

    // The other switch in the same section is read on its own.
    assert!(!owner_wants("ask_before_final"));
    std::fs::write(&config, "tools:\n  ask_before_final: true\n").unwrap();
    assert!(owner_wants("ask_before_final") && !auto_approve_enabled());

    unsafe { std::env::remove_var("REGENT_HOME") };
}

#[test]
fn grace_coalesces_the_same_tool_only() {
    let mut recent = HashMap::new();
    recent.insert("computer_use".to_owned(), Instant::now());
    let grace = Duration::from_secs(120);

    // The just-approved tool is graced; a different tool still prompts.
    assert!(within_grace(&recent, "computer_use", grace));
    assert!(!within_grace(&recent, "terminal", grace));
    // Grace of 0 disables coalescing entirely (prompt every action).
    assert!(!within_grace(&recent, "computer_use", Duration::ZERO));

    // An approval older than the window re-prompts.
    let mut stale = HashMap::new();
    stale.insert(
        "computer_use".to_owned(),
        Instant::now() - Duration::from_secs(300),
    );
    assert!(!within_grace(&stale, "computer_use", grace));
}

/// Keeps every message it was asked to send.
#[derive(Default)]
struct Sent(Mutex<Vec<String>>);

#[async_trait]
impl PlatformAdapter for Sent {
    fn platform(&self) -> &str {
        "telegram"
    }
    async fn next_event(&self) -> Result<crate::MessageEvent, crate::domain::errors::GatewayError> {
        std::future::pending().await
    }
    async fn send(&self, m: OutboundMessage) -> Result<(), crate::domain::errors::GatewayError> {
        self.0.lock().unwrap().push(m.text);
        Ok(())
    }
}

/// Agents work side by side. Before, the second question took the first one's
/// place: the first was refused, and a yes meant for it answered the second.
#[tokio::test]
async fn two_agents_asking_at_once_each_get_their_own_answer() {
    let sent = Arc::new(Sent::default());
    let router = Arc::new(ApprovalRouter::new());
    let asks = ChatApprovalHandler::new(
        Arc::clone(&sent) as _,
        Arc::clone(&router),
        "telegram:1",
        "1",
        Duration::from_secs(5),
    );
    let person = async {
        for (n, yes) in [(1, true), (2, false)] {
            while sent.0.lock().unwrap().len() < n {
                tokio::task::yield_now().await;
            }
            for _ in 0..50 {
                tokio::task::yield_now().await;
            }
            assert_eq!(sent.0.lock().unwrap().len(), n, "one question at a time");
            assert!(router.resolve("telegram:1", yes));
        }
    };
    let (first, second, ()) = tokio::join!(
        asks.ask("terminal", "rm -r one", "deletes"),
        asks.ask("terminal", "rm -r two", "deletes"),
        person,
    );
    assert!(sent.0.lock().unwrap()[0].contains("one"));
    assert!(matches!(first, ApprovalDecision::Approve));
    assert!(matches!(second, ApprovalDecision::Deny));
}
