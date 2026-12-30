//! A background worker works where its parent works.
//!
//! The reported job (2026-11-19) was started from a chat whose workspace was
//! the user's project. The worker was born with NO workspace, so it ran in the
//! deacon's own cwd (`$REGENT_HOME/artifacts` in the App), jailed there: it
//! wrote 35 files into the wrong tree and reached the real one through the
//! shell. Proven here through a real parent turn, because the claim is about
//! what the worker the model starts can touch, not about a constructor.

use crate::helpers::{ScriptedProvider, make_session_manager_with_tools};
use async_trait::async_trait;
use or_core::TokenUsage;
use regent_kernel::{ChatMessage, ToolCall};
use regent_providers::{ChatProvider, ChatRequest, ChatResponse, ProviderError};
use serde_json::{Value, json};
use std::collections::VecDeque;
use std::sync::{Arc, Mutex};
use tempfile::TempDir;

/// Two scripts behind one provider: the worker's turn starts with the
/// background-job banner, everything else is the parent. A single FIFO would
/// race, since the worker runs concurrently with the parent's next call.
struct SplitProvider {
    parent: Mutex<VecDeque<ChatResponse>>,
    worker: Mutex<VecDeque<ChatResponse>>,
}

#[async_trait]
impl ChatProvider for SplitProvider {
    async fn complete(&self, req: &ChatRequest) -> Result<ChatResponse, ProviderError> {
        let is_worker = req.messages.iter().any(|m| {
            m.content
                .as_deref()
                .is_some_and(|c| c.starts_with("[Background job"))
        });
        let queue = if is_worker {
            &self.worker
        } else {
            &self.parent
        };
        queue
            .lock()
            .unwrap()
            .pop_front()
            .ok_or_else(|| ProviderError::Parse("script exhausted".into()))
    }

    fn model(&self) -> &str {
        "scripted"
    }
}

fn call(id: &str, name: &str, args: Value) -> ChatResponse {
    ChatResponse {
        message: ChatMessage::assistant(
            None,
            vec![ToolCall {
                id: id.into(),
                name: name.into(),
                arguments: args.to_string(),
            }],
        ),
        usage: TokenUsage::default(),
        finish_reason: Some("tool_calls".into()),
    }
}

fn spares(mut script: Vec<ChatResponse>) -> Mutex<VecDeque<ChatResponse>> {
    // A refused tool call earns one full-catalog retry, and the learning loop
    // may ask for a review: feed them rather than pretend turns cost exactly N.
    script.extend((0..4).map(|_| ScriptedProvider::text_reply("spare")));
    Mutex::new(script.into())
}

/// Bounded wait for a notification, so a missing one fails instead of hanging.
async fn wait_for(
    rx: &mut tokio::sync::mpsc::UnboundedReceiver<String>,
    method: &str,
) -> Option<Value> {
    tokio::time::timeout(tokio::time::Duration::from_secs(20), async {
        while let Some(line) = rx.recv().await {
            let Ok(value) = serde_json::from_str::<Value>(&line) else {
                continue;
            };
            if value.get("method").and_then(Value::as_str) == Some(method) {
                return Some(value);
            }
        }
        None
    })
    .await
    .ok()
    .flatten()
}

#[tokio::test]
async fn a_worker_writes_in_its_parents_workspace_and_nowhere_else() {
    let dir = TempDir::new().unwrap();
    let project = dir.path().join("project");
    std::fs::create_dir_all(&project).unwrap();
    let inside = project.join("made-by-worker.txt");
    // Outside the project: the temp root holds the project, so it is NOT in
    // the parent's jail.
    let outside = dir.path().join("escaped.txt");

    let provider = Arc::new(SplitProvider {
        parent: spares(vec![
            call(
                "p1",
                "background_task",
                json!({"task": "write the file", "label": "write"}),
            ),
            ScriptedProvider::text_reply("started"),
        ]),
        worker: spares(vec![
            call(
                "w1",
                "write_file",
                json!({"path": inside.display().to_string(), "content": "inside"}),
            ),
            call(
                "w2",
                "write_file",
                json!({"path": outside.display().to_string(), "content": "escaped"}),
            ),
            ScriptedProvider::text_reply("done"),
        ]),
    });
    // Full profile, so `background_task` is resident on the parent's first call.
    let tools = regent_deacon::ToolsConfig {
        light_profile: false,
        ..regent_deacon::ToolsConfig::default()
    };
    let (sm, mut rx) = make_session_manager_with_tools(&dir, provider, tools);
    sm.install_admin(regent_deacon::AdminDeps::default());
    sm.set_jobs_dir(dir.path().join("jobs")); // undo copies stay in the temp dir

    let parent = sm
        .create_session_with_workspace(Some(project.clone()))
        .await
        .unwrap();
    sm.run_turn(&parent, "build it in the background")
        .await
        .unwrap();
    let finished = wait_for(&mut rx, "job.finished")
        .await
        .expect("the worker must finish");
    assert_eq!(finished["params"]["state"], "finished", "{finished}");

    assert_eq!(
        std::fs::read_to_string(&inside).ok().as_deref(),
        Some("inside"),
        "the worker must write in the parent's project, not the deacon's cwd"
    );
    assert!(
        !outside.exists(),
        "the worker must stay jailed to that project: {} was written",
        outside.display()
    );

    // T1: the ledger row is the one source of truth about the job.
    let id = finished["params"]["job_id"].as_str().unwrap();
    // Progress is written at most every 2 s, so the last step can trail the
    // finish by that much. Bounded wait, not a sleep-and-hope.
    let mut job = sm.jobs().find(id).unwrap();
    for _ in 0..30 {
        if job.step == 2 {
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(100)).await;
        job = sm.jobs().find(id).unwrap();
    }
    assert_eq!(job.parent_session_id, Some(parent.to_string()));
    assert_eq!(job.workspace, Some(project.display().to_string()));
    assert_eq!(job.step, 2, "two tool calls");
    assert!(
        job.last_activity
            .is_some_and(|a| a.starts_with("write_file"))
    );
    assert_eq!(
        sm.jobs().artifacts(id),
        vec![inside.display().to_string()],
        "the write landed, the refused one did not"
    );
    assert_eq!(job.artifact_produced, "yes");
}
