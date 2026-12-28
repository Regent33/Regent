//! A background worker cannot start more workers.
//!
//! The 2026-11-19 worker (`sess_4622…`) called `background_task` itself: a job
//! that spawns jobs multiplies against the provider quota and leaves the user
//! with rows nobody started on purpose.

use crate::helpers::{ScriptedProvider, make_session_manager};
use async_trait::async_trait;
use regent_providers::{ChatProvider, ChatRequest, ChatResponse, ProviderError};
use std::sync::{Arc, Mutex};
use tempfile::TempDir;

/// Answers every call with text and keeps the tool surface each one offered:
/// the resident schemas plus the deferred names `load_tools` advertises.
#[derive(Default)]
struct Recorder {
    offered: Mutex<Vec<String>>,
}

#[async_trait]
impl ChatProvider for Recorder {
    async fn complete(&self, req: &ChatRequest) -> Result<ChatResponse, ProviderError> {
        let surface = req
            .tools
            .iter()
            .map(|t| format!("{} {}", t.name, t.description))
            .collect::<Vec<_>>()
            .join("\n");
        self.offered.lock().unwrap().push(surface);
        Ok(ScriptedProvider::text_reply("done"))
    }

    fn model(&self) -> &str {
        "scripted"
    }
}

#[tokio::test]
async fn a_background_session_has_no_background_task() {
    let dir = TempDir::new().unwrap();
    let recorder = Arc::new(Recorder::default());
    let (sm, _rx) = make_session_manager(&dir, Arc::clone(&recorder) as Arc<dyn ChatProvider>);
    sm.install_admin(regent_deacon::AdminDeps::default());

    sm.run_detached_task("do a thing", None, None, async |_| {})
        .await
        .unwrap();
    let offered = recorder.offered.lock().unwrap().clone();
    let first = offered.first().expect("the worker made a call");
    assert!(
        first.contains("write_file"),
        "control: the worker has tools"
    );
    assert!(
        !first.contains("background_task"),
        "a worker must not be able to start workers"
    );
}
