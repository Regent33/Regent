use crate::domain::entities::{ChatRequest, ChatResponse};
use crate::domain::errors::ProviderError;
use crate::domain::thinking::WithoutThinking;
use async_trait::async_trait;

/// A callback that receives assistant-text deltas as they stream in. Used to
/// surface live output to a UI without waiting for the full turn.
pub type DeltaSink<'a> = &'a (dyn Fn(&str) + Send + Sync);

/// Hands out what a signed-in account answers with instead of a key. It lasts
/// an hour, so it is asked for before every request.
#[async_trait]
pub trait AccessTokens: Send + Sync {
    /// One that works now. `refused`: the one that was just turned down, so a
    /// newer one is needed.
    async fn token(&self, refused: Option<&str>) -> Result<String, ProviderError>;
}

/// The chat contract with native (OpenAI-style) tool calling. Why this
/// exists instead of or-conduit's `ConduitProvider`: that contract is
/// text-only (tool use by parsing ReAct text); Regent requires structured
/// parallel `tool_calls` with `tool_call_id` plumbing (ADR-002).
#[async_trait]
pub trait ChatProvider: Send + Sync {
    async fn complete(&self, request: &ChatRequest) -> Result<ChatResponse, ProviderError>;

    fn model(&self) -> &str;

    /// The active model's context window in tokens, when its family is known
    /// (`model_windows::window_for_model`); `None` for unrecognized models, so
    /// the caller falls back to its configured default. The default impl reads
    /// `self.model()`, so `FallbackChat` reports the ACTIVE chain member's
    /// window for free — compaction math follows a failover (ADR-038 P0a).
    fn context_window(&self) -> Option<u32> {
        crate::domain::model_windows::window_for_model(self.model())
    }

    /// Can the active model be sent a picture? Only when that is known: a model
    /// nobody could look up gets the text on the picture instead.
    fn sees_pictures(&self) -> bool {
        false
    }

    /// Is there anything to ask? Not without its key or sign-in.
    fn can_answer(&self) -> bool {
        true
    }

    /// What the active model does when it is asked not to think.
    fn without_thinking(&self) -> WithoutThinking {
        WithoutThinking::Unknown
    }

    /// Whether the active model has a quicker queue (`ChatRequest::fast`).
    fn fast_mode(&self) -> crate::FastMode {
        crate::FastMode::No
    }

    /// Streaming variant: invoke `on_delta` for each assistant-text fragment
    /// as it arrives, returning the fully-accumulated response. The default
    /// is non-streaming — it calls `complete` and emits the whole reply once,
    /// so providers without a streaming path still satisfy the contract.
    async fn complete_streaming(
        &self,
        request: &ChatRequest,
        on_delta: DeltaSink<'_>,
    ) -> Result<ChatResponse, ProviderError> {
        let response = self.complete(request).await?;
        if let Some(sink) = &request.on_thinking {
            sink.send(response.message.reasoning.as_deref().unwrap_or_default());
        }
        if let Some(text) = &response.message.content
            && !text.trim().is_empty()
        {
            on_delta(text);
        }
        Ok(response)
    }
}
