//! `import.*` over the wire, on made-up chats in a temporary home.

use crate::helpers::{ScriptedProvider, make_session_manager};
use regent_deacon::{Dispatcher, RpcRequest, SessionManager};
use regent_import::{Importer, Places};
use serde_json::{Value, json};
use std::sync::{Arc, Mutex};
use tempfile::TempDir;
use tokio::sync::mpsc::UnboundedReceiver;

struct Rig {
    home: TempDir,
    sessions: Arc<SessionManager>,
    engine: Dispatcher,
    lines: UnboundedReceiver<String>,
    /// How far it said it was, each time.
    progress: Vec<Value>,
}

impl Rig {
    fn new() -> Self {
        let home = TempDir::new().unwrap();
        let provider = Arc::new(ScriptedProvider {
            responses: Mutex::default(),
        });
        let (sessions, _) = make_session_manager(&home, provider);
        let (tx, lines) = tokio::sync::mpsc::unbounded_channel();
        let chats = Importer::new(
            Places::under(home.path()),
            Arc::clone(sessions.store_handle()),
        );
        let engine = Dispatcher::new(Arc::clone(&sessions), tx).with_chats(chats);
        Self {
            home,
            sessions,
            engine,
            lines,
            progress: Vec::new(),
        }
    }

    fn chat(&self, id: &str) {
        let folder = self.home.path().join(".claude/projects/p");
        std::fs::create_dir_all(&folder).unwrap();
        let line = |role: &str, text: &str| {
            json!({"type": role, "timestamp": "2026-12-01T10:00:00Z", "cwd": "/work/site",
                "message": {"role": role, "content": text}})
        };
        let text = format!(
            "{}\n{}\n",
            line("user", "Fix the ferry page"),
            line("assistant", "Done.")
        );
        std::fs::write(folder.join(format!("{id}.jsonl")), text).unwrap();
    }

    async fn send(&mut self, method: &str, params: Value) -> Result<Value, String> {
        let request = json!({"jsonrpc": "2.0", "id": 8, "method": method, "params": params});
        let request: RpcRequest = serde_json::from_value(request).unwrap();
        self.engine.handle(request).await;
        loop {
            let line: Value = serde_json::from_str(&self.lines.recv().await.unwrap()).unwrap();
            if line["method"] == "import.progress" {
                self.progress.push(line["params"].clone());
            } else if let Some(error) = line["error"]["message"].as_str() {
                return Err(error.to_owned());
            } else {
                return Ok(line["result"].clone());
            }
        }
    }
}

const TOOL: &str = "claude-code";

#[tokio::test]
async fn chats_are_listed_copied_opened_and_taken_back() {
    let mut rig = Rig::new();
    rig.chat("a");
    rig.chat("b");
    let tool = json!({"tool": TOOL});
    let listed = rig.send("import.list", tool.clone()).await.unwrap();
    assert_eq!(listed["chats"].as_array().unwrap().len(), 2);
    assert_eq!(listed["chats"][0]["title"], "Fix the ferry page");
    assert_eq!(listed["chats"][0]["state"], "new");
    assert_eq!(listed["undo"], 0);

    let done = rig.send("import.start", json!({"tool": TOOL, "ids": ["a"]}));
    assert_eq!(done.await.unwrap()["added"], 1);
    let done = rig.send("import.start", json!({"tool": TOOL, "all": true}));
    let done = done.await.unwrap();
    assert_eq!((&done["added"], &done["already"]), (&json!(1), &json!(1)));
    let last = json!({"tool": TOOL, "done": 2, "total": 2});
    assert_eq!(rig.progress.last(), Some(&last));

    let list = json!({"user_facing": true});
    let sessions = rig.send("session.list", list.clone()).await.unwrap();
    assert_eq!(sessions.as_array().unwrap().len(), 2);
    assert_eq!(sessions[0]["source"], TOOL);
    let id = sessions[0]["session_id"].clone();
    let opened = rig.send("session.resume", json!({"session_id": id})).await;
    assert_eq!(opened.unwrap()["session_id"], id);
    let history = rig.send("session.history", json!({"session_id": id}));
    assert_eq!(history.await.unwrap()[1]["text"], "Done.");
    assert_eq!(rig.sessions.active_sessions().await, 1);

    for _ in 0..2 {
        let undone = rig.send("import.undo", tool.clone()).await.unwrap();
        assert_eq!(undone, json!({"removed": 1, "kept": 0}));
    }
    assert_eq!(rig.send("session.list", list).await.unwrap(), json!([]));
    assert_eq!(rig.sessions.active_sessions().await, 0, "the open one too");
}

#[tokio::test]
async fn a_request_must_say_which_tool_and_which_chats() {
    let mut rig = Rig::new();
    let error = rig.send("import.list", json!({"tool": "other"})).await;
    assert!(error.unwrap_err().contains("claude-code or codex"));
    let error = rig.send("import.start", json!({"tool": TOOL})).await;
    assert!(error.unwrap_err().contains("say which chats"));
    let ids = json!({"tool": TOOL, "ids": "a"});
    assert!(rig.send("import.start", ids).await.is_err());
}

/// Every other test's engine is built without a folder to read, and stays so.
#[tokio::test]
async fn an_engine_that_was_not_told_where_the_chats_are_reads_none() {
    let mut rig = Rig::new();
    let (tx, lines) = tokio::sync::mpsc::unbounded_channel();
    rig.engine = Dispatcher::new(Arc::clone(&rig.sessions), tx);
    rig.lines = lines;
    let error = rig.send("import.list", json!({"tool": TOOL})).await;
    assert!(error.unwrap_err().contains("isn't available"));
}
