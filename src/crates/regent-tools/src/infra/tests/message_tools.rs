//! Unit tests for `message_tools` (extracted for the file-size rule; same
//! module tree via #[path] — `use super::*` still sees the parent).

use super::*;
use crate::domain::contracts::NoDelivery;
use std::sync::Mutex;

/// Records what it was asked to deliver.
#[derive(Default)]
struct StubSink {
    sent: Mutex<Vec<(String, String)>>,
}
#[async_trait]
impl DeliverySink for StubSink {
    async fn deliver(&self, target: &str, text: &str) -> Result<(), RegentError> {
        self.sent
            .lock()
            .unwrap()
            .push((target.to_owned(), text.to_owned()));
        Ok(())
    }
    fn targets(&self) -> Vec<String> {
        vec!["telegram:home".to_owned()]
    }
}

fn ctx() -> ToolContext {
    ToolContext::new(
        std::path::PathBuf::from("."),
        Arc::new(crate::domain::contracts::DenyAll),
    )
}

#[tokio::test]
async fn delivers_text_to_the_named_target() {
    let sink = Arc::new(StubSink::default());
    let tool = SendMessageTool {
        sink: Arc::clone(&sink) as Arc<dyn DeliverySink>,
    };
    let out = tool
        .execute(
            json!({"text": "build is green", "target": "telegram:home"}),
            &ctx(),
        )
        .await
        .unwrap();
    assert!(out.contains("\"success\":true"));
    assert!(out.contains("telegram:home"));
    let sent = sink.sent.lock().unwrap();
    assert_eq!(
        sent.as_slice(),
        &[("telegram:home".to_owned(), "build is green".to_owned())]
    );
}

#[tokio::test]
async fn missing_or_empty_text_is_a_tool_error_not_a_send() {
    let sink = Arc::new(StubSink::default());
    let tool = SendMessageTool {
        sink: Arc::clone(&sink) as Arc<dyn DeliverySink>,
    };
    let out = tool.execute(json!({"target": "x"}), &ctx()).await.unwrap();
    assert!(out.contains("error"));
    assert!(sink.sent.lock().unwrap().is_empty(), "nothing was sent");
}

#[tokio::test]
async fn no_delivery_sink_declines_cleanly() {
    let tool = SendMessageTool {
        sink: Arc::new(NoDelivery),
    };
    let out = tool.execute(json!({"text": "hi"}), &ctx()).await.unwrap();
    assert!(out.contains("error"));
    assert!(out.contains("no delivery channels"));
}

#[test]
fn definition_lists_targets_for_the_model() {
    let def = send_message_definition(&["telegram:home".to_owned(), "discord:ops".to_owned()]);
    assert!(def.description.contains("telegram:home"));
    assert!(def.description.contains("discord:ops"));
}

#[test]
fn send_file_guard_allows_cwd_files_and_blocks_escapes_and_secrets() {
    let dir = tempfile::tempdir().unwrap();
    let cwd = dir.path();
    std::fs::write(cwd.join("report.txt"), b"hi").unwrap();
    std::fs::write(cwd.join(".env"), b"SECRET=1").unwrap();

    // A normal file under cwd resolves.
    assert!(resolve_sendable("report.txt", cwd).is_ok());
    // A secret-named file inside cwd is blocked.
    assert!(
        resolve_sendable(".env", cwd)
            .unwrap_err()
            .contains("blocked")
    );
    // Traversal outside the allowed roots is refused (canonicalize + prefix).
    let outside = resolve_sendable("../../../../../../etc/passwd", cwd);
    assert!(outside.is_err());
    // One on another computer is refused before a look at it dials that one.
    for theirs in [
        r"\\regent-test.invalid\share\x.txt",
        "//regent-test.invalid/share/x.txt",
    ] {
        let refused = resolve_sendable(theirs, cwd).unwrap_err();
        // Elsewhere a backslash is part of a name in this folder.
        let a_name = cfg!(not(windows)) && theirs.starts_with('\\');
        assert!(a_name || refused.contains("another computer"), "{refused}");
    }
    // A missing file is a clean error, not a panic.
    assert!(resolve_sendable("nope.txt", cwd).is_err());
}

/// Lead, after critic I1: a chat-platform sender can send only what its own
/// session can reach. The owner's artifacts stay home even though they sit
/// under the working folder the gateway was started in.
#[tokio::test]
async fn a_chat_session_cannot_send_the_owners_files() {
    let home = tempfile::tempdir().unwrap();
    let artifacts = home.path().join("artifacts");
    let (owner, chat) = (
        artifacts.join("report"),
        artifacts.join("chat").join("pitch"),
    );
    std::fs::create_dir_all(&owner).unwrap();
    std::fs::create_dir_all(&chat).unwrap();
    std::fs::write(owner.join("plan.pdf"), b"%PDF owner").unwrap();
    std::fs::write(chat.join("deck.pdf"), b"%PDF chat").unwrap();
    let ctx = ToolContext::new(
        artifacts.clone(),
        Arc::new(crate::domain::contracts::DenyAll),
    )
    .untrusted()
    .with_artifacts_dir(artifacts.join("chat"))
    .with_regent_home(home.path().to_path_buf());
    let tool = SendFileTool {
        sink: Arc::new(NoDelivery),
    };
    let send = |p: std::path::PathBuf| {
        let tool = &tool;
        let ctx = &ctx;
        async move {
            let args = json!({"path": p.display().to_string()});
            tool.execute(args, ctx).await.unwrap()
        }
    };
    let refused = send(owner.join("plan.pdf")).await;
    assert!(refused.contains("the owner's own"), "{refused}");
    // Its own file passes the guard and reaches the sink (which has no
    // channel here, so it answers "not available").
    let own = send(chat.join("deck.pdf")).await;
    assert!(own.contains("not available"), "{own}");
}
