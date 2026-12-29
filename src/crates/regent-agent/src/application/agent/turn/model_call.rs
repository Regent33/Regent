//! One model call: build the request from the live transcript (plus any
//! request-local repair messages), run it interruptibly, and account usage.

use super::output_check::{
    PROMISED_WORK_REPAIR, PSEUDO_TOOL_REPAIR, REASONING_ONLY_REPAIR, RetryState,
};
use crate::application::agent::Agent;
use crate::application::agent::telemetry::elapsed_ms;
use or_core::TokenUsage;
use regent_kernel::{ChatMessage, Picture, RegentError, ToolDefinition};
use regent_providers::{ChatRequest, ChatResponse};
use std::sync::Arc;
use std::time::Instant;

impl Agent {
    /// Builds and runs one (interruptible) completion, then folds its token
    /// usage into the per-turn counters and notes a mid-turn failover.
    pub(super) async fn call_model(
        &mut self,
        definitions: &mut Vec<ToolDefinition>,
        retry: &RetryState,
        start_model: &str,
    ) -> Result<ChatResponse, RegentError> {
        let mut request_messages = self.transcript.messages().to_vec();
        // Request-local, like the repairs below: never in the transcript.
        self.context_notes.apply(&mut request_messages);
        if retry.repair_reasoning_only {
            request_messages.push(ChatMessage::user(REASONING_ONLY_REPAIR));
        }
        if retry.repair_pseudo_tool {
            request_messages.push(ChatMessage::user(PSEUDO_TOOL_REPAIR));
        }
        if retry.repair_promised_work {
            request_messages.push(ChatMessage::user(PROMISED_WORK_REPAIR));
        }
        if let Some(go_on) = retry.go_on {
            request_messages.push(ChatMessage::user(go_on));
        }
        let picture = self.context_notes.picture();
        let mut request = self.request(request_messages, definitions.clone(), picture);

        // The provider round trip alone: everything before it is request
        // assembly and everything after is accounting, and the whole point of
        // the breakdown is to say which of the three the user is waiting on.
        let clock = Instant::now();
        let mut response = self.ask_model(&mut request, definitions).await?;
        response.message.reasoning_ms = request.on_thinking.and_then(|sink| sink.ms());
        let model_ms = elapsed_ms(clock);
        self.timings.model_ms = self.timings.model_ms.saturating_add(model_ms);
        self.account_usage(&response.usage).await?;
        tracing::debug!(
            api_calls = self.turn_api_calls,
            model = self.provider.model(),
            model_ms,
            "model call complete"
        );
        // Sticky failover: the fallback chain swapped providers mid-turn, so
        // the new model's cache is cold — attribute this turn to failover.
        if self.provider.model() != start_model {
            self.note_cache_reset("failover");
        }
        Ok(response)
    }

    /// What it was told, and the model it is right now. Every model keeps a
    /// cache of its own, so none is lost to this.
    pub(super) fn instructions(&self) -> String {
        ChatRequest::instructions(&self.system_prompt, self.provider.model())
    }

    /// One request with this session's settings on it.
    pub(in crate::application::agent) fn request(
        &self,
        messages: Vec<ChatMessage>,
        tools: Vec<ToolDefinition>,
        picture: Option<Picture>,
    ) -> ChatRequest {
        let mut request = ChatRequest::new(self.instructions(), messages).with_tools(tools);
        request.picture = picture;
        request.chat = Some(self.session_id.to_string());
        self.think_as_set(&mut request);
        if let Some(budget) = self.config.thinking_budget {
            request = request.with_thinking(budget);
        }
        // SPL P2: opt into explicit prompt-cache breakpoints when the
        // session's cadence policy asks for them (deacon sets it per source).
        // `None` = today's request, no breakpoints; non-Anthropic providers
        // ignore it either way.
        if let Some(policy) = self.config.cache_policy {
            request = request.with_cache(policy);
        }
        // Bounded completions for internal turns (see `max_output_tokens`).
        // Unset for chat, so a long answer is never clipped.
        if let Some(limit) = self.config.max_output_tokens {
            request.max_tokens = Some(limit);
        }
        request
    }

    /// Store writes are blocking SQLite calls — bridged off the runtime in
    /// exactly one place. `&mut self` only so the turn can bill the time here
    /// rather than at each of the eight call sites.
    pub(crate) async fn persist(
        &mut self,
        message: ChatMessage,
        token_count: Option<i64>,
        finish_reason: Option<String>,
    ) -> Result<(), RegentError> {
        let store = Arc::clone(&self.store);
        let session_id = self.session_id.clone();
        let clock = Instant::now();
        let written = tokio::task::spawn_blocking(move || {
            store.append_message(&session_id, &message, token_count, finish_reason.as_deref())
        })
        .await;
        self.timings.store_ms = self.timings.store_ms.saturating_add(elapsed_ms(clock));
        // Counted as well as timed: the duration floors to 0 on a local append,
        // so the count is the only part of this that can prove the write was
        // billed to THIS turn rather than reset out from under it.
        self.timings.message_writes = self.timings.message_writes.saturating_add(1);
        written.map_err(|join_error| RegentError::Store(join_error.to_string()))??;
        Ok(())
    }

    /// The one accounting boundary for every successful provider response,
    /// including ordinary, compaction, and budget-wrap-up calls.
    pub(crate) async fn account_usage(&mut self, usage: &TokenUsage) -> Result<(), RegentError> {
        // A real request necessarily has prompt tokens. Some adapters can
        // produce total/cache-shaped zero values when the provider omitted the
        // usage object, so those fields cannot prove input/output reporting.
        let reported = usage.prompt_tokens > 0;
        self.turn_api_calls = self.turn_api_calls.saturating_add(1);
        self.record_usage(
            i64::from(usage.prompt_tokens),
            i64::from(usage.completion_tokens),
            reported,
        )
        .await?;
        self.spent.add(usage);
        if !reported {
            self.spent.missed_one();
        }
        self.last_request_input_tokens = reported.then_some(usage.prompt_tokens);
        if let Some(read) = usage.cache_read_tokens {
            self.last_turn_cache_read =
                Some(self.last_turn_cache_read.unwrap_or(0).saturating_add(read));
        }
        if let Some(write) = usage.cache_write_tokens {
            self.last_turn_cache_write = Some(
                self.last_turn_cache_write
                    .unwrap_or(0)
                    .saturating_add(write),
            );
        }
        Ok(())
    }

    async fn record_usage(
        &mut self,
        input: i64,
        output: i64,
        reported: bool,
    ) -> Result<(), RegentError> {
        let store = Arc::clone(&self.store);
        let session_id = self.session_id.clone();
        let clock = Instant::now();
        let recorded = tokio::task::spawn_blocking(move || {
            store.record_usage(&session_id, input, output, reported)
        })
        .await;
        self.timings.store_ms = self.timings.store_ms.saturating_add(elapsed_ms(clock));
        recorded.map_err(|join_error| RegentError::Store(join_error.to_string()))??;
        Ok(())
    }
}
