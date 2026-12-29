//! A Library on a home of its own, and a made-up model that writes its pages.

use crate::helpers::{ScriptedProvider, make_session_manager};
use async_trait::async_trait;
use regent_deacon::{Dispatcher, RpcRequest, SessionManager};
use regent_providers::{ChatProvider, ChatRequest, ChatResponse, ProviderError};
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use tempfile::TempDir;
use tokio::sync::mpsc::UnboundedReceiver;

/// Reads a source written as `Topic = claim; Topic = claim`: a page a topic,
/// each linked to the others. `says` is what it answers instead, once.
#[derive(Default)]
pub struct Reader {
    pub asked: Mutex<Vec<ChatRequest>>,
    pub says: Mutex<Option<String>>,
    /// How many tokens it can hold, when that is known.
    pub window: Mutex<Option<u32>>,
}

#[async_trait]
impl ChatProvider for Reader {
    async fn complete(&self, request: &ChatRequest) -> Result<ChatResponse, ProviderError> {
        self.asked.lock().unwrap().push(request.clone());
        let said = self.says.lock().unwrap().take();
        let answer = said.unwrap_or_else(|| {
            let asked = request.messages[0].content.clone().unwrap();
            let source = asked.split_once("<source name=").unwrap().1;
            let source = source.split_once('\n').unwrap().1;
            let source = source.split("</source>").next().unwrap();
            let topics: Vec<(&str, &str)> = source
                .split(';')
                .filter_map(|part| part.split_once('='))
                .map(|(topic, claim)| (topic.trim(), claim.trim()))
                .collect();
            let links: Vec<_> = topics.iter().map(|(topic, _)| topic).collect();
            let pages: Vec<_> = topics
                .iter()
                .map(|(topic, claim)| json!({"title": topic, "claims": [claim], "links": links}))
                .collect();
            json!({ "pages": pages }).to_string()
        });
        Ok(ScriptedProvider::text_reply(&answer))
    }

    fn model(&self) -> &str {
        "reader"
    }

    fn context_window(&self) -> Option<u32> {
        *self.window.lock().unwrap()
    }
}

pub struct Rig {
    pub dir: TempDir,
    pub model: Arc<Reader>,
    pub sessions: Arc<SessionManager>,
    engine: Dispatcher,
    replies: UnboundedReceiver<String>,
}

impl Rig {
    pub fn new() -> Self {
        let dir = TempDir::new().unwrap();
        let model = Arc::new(Reader::default());
        let (sessions, _) = make_session_manager(&dir, model.clone());
        let (tx, replies) = tokio::sync::mpsc::unbounded_channel();
        let engine =
            Dispatcher::new(Arc::clone(&sessions), tx).with_config_file(dir.path().to_owned());
        Self {
            dir,
            model,
            sessions,
            engine,
            replies,
        }
    }

    /// The reply to one request: `Err` is its message. Nothing else may be
    /// said on the way, such as a card to approve something.
    pub async fn send(&mut self, method: &str, params: Value) -> Result<Value, String> {
        let request: RpcRequest = serde_json::from_value(
            json!({"jsonrpc": "2.0", "id": 8, "method": method, "params": params}),
        )
        .unwrap();
        self.engine.handle(request).await;
        let reply: Value = serde_json::from_str(&self.replies.recv().await.unwrap()).unwrap();
        assert_eq!(reply["id"], 8, "{reply}");
        match reply["error"]["message"].as_str() {
            Some(error) => Err(error.to_owned()),
            None => Ok(reply["result"].clone()),
        }
    }

    /// Puts a file next to the Library and returns its path.
    pub fn file(&self, name: &str, bytes: &[u8]) -> String {
        let folder = self.dir.path().join("downloads");
        std::fs::create_dir_all(&folder).unwrap();
        let path = folder.join(name);
        std::fs::write(&path, bytes).unwrap();
        path.to_string_lossy().into_owned()
    }

    pub async fn add(&mut self, name: &str, bytes: &[u8]) -> Result<Value, String> {
        let path = self.file(name, bytes);
        self.send("library.add", json!({"path": path, "yes": true}))
            .await
    }

    pub fn page(&self, title: &str) -> String {
        let path = format!("library/pages/{title}.md");
        std::fs::read_to_string(self.dir.path().join(path)).unwrap()
    }

    /// Every file under the home, except the database and the downloads.
    pub fn files(&self) -> BTreeMap<PathBuf, Vec<u8>> {
        let mut files = BTreeMap::new();
        gather(self.dir.path(), &mut files);
        files
    }
}

fn gather(folder: &Path, files: &mut BTreeMap<PathBuf, Vec<u8>>) {
    for entry in std::fs::read_dir(folder).unwrap() {
        let path = entry.unwrap().path();
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        if path.is_dir() {
            if name != "downloads" {
                gather(&path, files);
            }
        } else if !name.starts_with("state.db") && name != ".lock" {
            files.insert(path.clone(), std::fs::read(&path).unwrap());
        }
    }
}
