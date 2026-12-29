//! Shared test doubles: the scripted provider and the session-manager factory.

use async_trait::async_trait;
use or_core::TokenUsage;
use regent_agent::AgentConfig;
use regent_deacon::SessionManager;
use regent_kernel::ChatMessage;
use regent_providers::{ChatProvider, ChatRequest, ChatResponse, ProviderError};
use regent_skills::{FsSkillRepository, SkillLibrary};
use regent_store::Store;
use std::collections::VecDeque;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use tempfile::TempDir;
use tokio::sync::mpsc::unbounded_channel;

pub struct ScriptedProvider {
    pub responses: Mutex<VecDeque<ChatResponse>>,
}

impl ScriptedProvider {
    pub fn with(responses: Vec<ChatResponse>) -> Arc<Self> {
        Arc::new(Self {
            responses: Mutex::new(responses.into()),
        })
    }

    pub fn text_reply(text: &str) -> ChatResponse {
        ChatResponse {
            message: ChatMessage::assistant(Some(text.into()), vec![]),
            usage: TokenUsage {
                prompt_tokens: 10,
                completion_tokens: 5,
                total_tokens: 15,
                ..Default::default()
            },
            finish_reason: Some("stop".into()),
        }
    }

    /// A text reply reporting prompt-cache usage (SPL P2): `input` uncached
    /// prompt tokens plus `cache_read` served from cache. Used to drive the
    /// passthrough acceptance test.
    pub fn cached_reply(text: &str, input: u32, cache_read: u32) -> ChatResponse {
        ChatResponse {
            message: ChatMessage::assistant(Some(text.into()), vec![]),
            usage: TokenUsage {
                prompt_tokens: input + cache_read,
                completion_tokens: 5,
                total_tokens: input + cache_read + 5,
                cache_read_tokens: Some(cache_read),
                cache_write_tokens: Some(0),
                cost_nanos: None,
            },
            finish_reason: Some("stop".into()),
        }
    }
}

#[async_trait]
impl ChatProvider for ScriptedProvider {
    async fn complete(&self, _req: &ChatRequest) -> Result<ChatResponse, ProviderError> {
        self.responses
            .lock()
            .unwrap()
            .pop_front()
            .ok_or_else(|| ProviderError::Parse("script exhausted".into()))
    }

    fn model(&self) -> &str {
        "scripted"
    }
}

pub fn make_session_manager(
    dir: &TempDir,
    provider: Arc<dyn ChatProvider>,
) -> (
    Arc<SessionManager>,
    tokio::sync::mpsc::UnboundedReceiver<String>,
) {
    make_session_manager_with_tools(dir, provider, regent_deacon::ToolsConfig::default())
}

/// `make_session_manager` with a caller-supplied tools config — for tests
/// that flip a knob (e.g. ADR-038's `light_profile` kill-switch).
pub fn make_session_manager_with_tools(
    dir: &TempDir,
    provider: Arc<dyn ChatProvider>,
    tools_cfg: regent_deacon::ToolsConfig,
) -> (
    Arc<SessionManager>,
    tokio::sync::mpsc::UnboundedReceiver<String>,
) {
    let store = Arc::new(Store::open(&dir.path().join("state.db")).unwrap());
    let graph = Arc::new(regent_graph::GraphMemory::new(Arc::clone(&store)));
    let skills = Arc::new(SkillLibrary::new(Arc::new(
        FsSkillRepository::new(dir.path().join("skills")).unwrap(),
    )));
    let (tx, rx) = unbounded_channel();
    let model = provider.model().to_owned();
    let factory: regent_deacon::ProviderFactory = Arc::new(move |_model| Arc::clone(&provider));
    let sm = Arc::new(SessionManager::new(
        factory,
        model,
        store,
        graph,
        skills,
        PathBuf::from("."),
        AgentConfig::default(),
        tools_cfg,
        tx,
    ));
    (sm, rx)
}
