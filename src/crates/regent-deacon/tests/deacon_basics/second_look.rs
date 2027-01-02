//! Big coding work is tried by a session that didn't write it before it is
//! handed over (ADR-067). Regent's own run of the coding test was called done
//! with its page never looked at, and a blind judge found eight faults in it
//! (2027-01-01).

use crate::helpers::{ScriptedProvider, make_session_manager_with_tools};
use async_trait::async_trait;
use or_core::TokenUsage;
use regent_deacon::application::session_manager::{CodeRun, CodeStartResult};
use regent_kernel::{ChatMessage, Role, ToolCall};
use regent_providers::{ChatProvider, ChatRequest, ChatResponse, ProviderError};
use serde_json::json;
use std::collections::VecDeque;
use std::path::Path;
use std::sync::{Arc, Mutex};
use tempfile::TempDir;

/// Answers in this order, and keeps what it was asked.
struct Script(Mutex<VecDeque<ChatResponse>>, Mutex<Vec<ChatRequest>>);

#[async_trait]
impl ChatProvider for Script {
    async fn complete(&self, asked: &ChatRequest) -> Result<ChatResponse, ProviderError> {
        self.1.lock().unwrap().push(asked.clone());
        let next = self.0.lock().unwrap().pop_front();
        Ok(next.unwrap_or_else(|| ScriptedProvider::text_reply("one more than expected")))
    }

    fn model(&self) -> &str {
        "script"
    }
}

fn writes(files: usize, text: &str) -> ChatResponse {
    let call = |n| ToolCall {
        id: format!("call_{n}"),
        name: "write_file".into(),
        arguments: json!({ "path": format!("note{n}.md"), "content": text }).to_string(),
    };
    ChatResponse {
        message: ChatMessage::assistant(None, (0..files).map(call).collect()),
        usage: TokenUsage::default(),
        finish_reason: Some("tool_calls".into()),
    }
}

fn git(folder: &Path, args: &[&str]) {
    let who = ["-c", "user.name=t", "-c", "user.email=t@t.t"];
    let mut git = std::process::Command::new("git");
    let done = git.args(who).args(args).current_dir(folder).output();
    assert!(done.unwrap().status.success(), "{args:?}");
}

async fn run(folder: &Path, script: Vec<ChatResponse>) -> (CodeStartResult, Vec<ChatRequest>) {
    let home = TempDir::new().unwrap();
    let model = Arc::new(Script(Mutex::new(script.into()), Mutex::default()));
    let auto = regent_deacon::ToolsConfig {
        auto_approve: true,
        ..Default::default()
    };
    let (sm, _rx) = make_session_manager_with_tools(&home, Arc::clone(&model) as _, auto);
    let task = CodeRun::Task {
        chat: None,
        after: None,
    };
    let here = Some(folder.to_path_buf());
    let done = sm.code_start("Build a spreadsheet", task, None, &[], here, None);
    let done = done.await.unwrap();
    let asked = model.1.lock().unwrap().clone();
    (done, asked)
}

fn from_the_user(request: &ChatRequest) -> String {
    let mut said = request.messages.iter().rev();
    let said = said.find(|message| message.role == Role::User);
    said.and_then(|message| message.content.clone()).unwrap()
}

#[tokio::test]
async fn big_work_is_tried_by_someone_who_did_not_write_it() {
    let dir = TempDir::new().unwrap();
    git(dir.path(), &["init", "-q"]);
    let say = ScriptedProvider::text_reply;
    let script = vec![
        writes(6, "one"),
        say("written"),
        say("1. An empty cell counts as 0"),
        say("all of it, and the empty cell"),
    ];
    let (done, asked) = run(dir.path(), script).await;
    assert_eq!(asked.len(), 4, "one look, not two");
    assert_eq!(done.report, "all of it, and the empty cell");

    let look = &asked[2];
    assert!(from_the_user(look).contains("Build a spreadsheet"));
    let before = format!("{:?}", look.messages);
    assert!(!before.contains("written"), "it doesn't know the writer");
    let tools: Vec<_> = look.tools.iter().map(|tool| tool.name.as_str()).collect();
    assert!(tools.contains(&"terminal") && tools.contains(&"read_file"));
    for changes in ["write_file", "file_edit", "apply_patch", "code_task"] {
        assert!(!tools.contains(&changes), "{changes}: {tools:?}");
    }

    let back = &asked[3];
    assert!(from_the_user(back).contains("An empty cell counts as 0"));
    assert!(
        format!("{:?}", back.messages).contains("written"),
        "the writer"
    );
}

#[tokio::test]
async fn work_that_holds_goes_out_as_it_is() {
    let dir = TempDir::new().unwrap();
    git(dir.path(), &["init", "-q"]);
    let say = ScriptedProvider::text_reply;
    let (done, asked) = run(
        dir.path(),
        vec![writes(6, "one"), say("written"), say("NOTHING.")],
    )
    .await;
    assert_eq!((asked.len(), done.report.as_str()), (3, "written"));
}

/// It costs as much as reading all of the work once more.
#[tokio::test]
async fn small_work_has_no_second_look() {
    let dir = TempDir::new().unwrap();
    git(dir.path(), &["init", "-q"]);
    // The owner's own, there before: none of this run's work.
    for n in 10..30 {
        std::fs::write(dir.path().join(format!("mine{n}.md")), "x").unwrap();
    }
    let say = ScriptedProvider::text_reply;
    let (done, asked) = run(dir.path(), vec![writes(5, "one"), say("written")]).await;
    assert_eq!((asked.len(), done.report.as_str()), (2, "written"));
}

/// A repair that breaks the tests is no reason to lose the work it was for.
#[tokio::test]
async fn a_repair_that_breaks_the_tests_goes_and_the_work_stays() {
    let dir = TempDir::new().unwrap();
    let check = "const t = require('fs').readFileSync('note0.md', 'utf8'); process.exit(t === 'one' || t === 'old' ? 0 : 1)";
    std::fs::write(dir.path().join("check.js"), check).unwrap();
    std::fs::write(dir.path().join("note0.md"), "old").unwrap();
    let scripts = json!({ "scripts": { "test": "node check.js" } }).to_string();
    std::fs::write(dir.path().join("package.json"), scripts).unwrap();
    for step in [&["init", "-q"][..], &["add", "-A"], &["commit", "-qm", "a"]] {
        git(dir.path(), step);
    }
    let say = ScriptedProvider::text_reply;
    let mut script = vec![writes(7, "one"), say("written"), say("1. Wrong word")];
    script.extend([writes(7, "two"), say("repaired"), say("no"), say("no")]);
    let (done, _) = run(dir.path(), script).await;
    let now = std::fs::read_to_string(dir.path().join("note0.md")).unwrap();
    let new = std::fs::read_to_string(dir.path().join("note5.md")).unwrap();
    assert_eq!(
        (now.as_str(), new.as_str()),
        ("one", "one"),
        "{}",
        done.report
    );
    assert!(!done.reverted && done.verify.is_some_and(|tests| tests.passed));
    assert!(done.report.contains("broke the tests"), "{}", done.report);
}
