//! Gap L2 budget wrap-up. Split from `turn.rs` (file-size rule).

use super::super::Agent;
use crate::application::agent::telemetry::elapsed_ms;
use regent_kernel::{ChatMessage, RegentError};
use regent_providers::{ChatRequest, Effort};
use std::sync::atomic::AtomicBool;
use std::time::Instant;

impl Agent {
    /// The last turn ended because its steps were used up, and not its tokens:
    /// that limit is the owner's.
    #[must_use]
    pub fn ran_out_of_steps(&self) -> bool {
        self.last_turn_budget_exhausted && self.turn_api_calls >= self.config.max_iterations
    }

    /// What the owner wants to pay in a day (`limits.dollars_a_day`) is used up.
    /// A turn that has begun may say where it stands; no new one begins.
    pub(super) fn day_is_used_up(&self) -> Result<bool, RegentError> {
        let used_up = self.store.day_used_up();
        let used_up = used_up.map_err(|e| RegentError::Store(e.to_string()))?;
        match used_up {
            Some((spent, limit)) if self.turn_api_calls == 0 => Err(RegentError::Input(format!(
                "Today's limit of ${limit:.2} is used up (${spent:.2} so far). Regent goes on \
                 tomorrow, or when you raise the limit: Settings, Advanced, or `regent config \
                 set limits.dollars_a_day`."
            ))),
            used_up => Ok(used_up.is_some()),
        }
    }

    /// Steps so far that worked and did more than read. It only grows.
    #[must_use]
    pub fn acted(&self) -> usize {
        self.acted
    }

    /// Gap L2: budget exhaustion ends the turn with a summary, not a hard
    /// error. One final model call — tool list EMPTY, so it cannot start new
    /// work and cannot recurse into the budget checks — asks for a wrap-up:
    /// done / remaining / where to resume. The turns ledger still records
    /// `budget_exhausted` (via the flag `record_turn_outcome` reads); if this
    /// last call itself fails, `run_turn`'s recovery drops the trailing
    /// wrap-up user message and the transcript stays legal.
    pub(super) async fn budget_wrap_up(&mut self, prompt: &str) -> Result<String, RegentError> {
        self.last_turn_budget_exhausted = true;
        let wrap_up = ChatMessage::user(prompt);
        self.transcript.push(wrap_up.clone())?;
        self.persist(wrap_up, None, None).await?;

        let mut request =
            ChatRequest::new(self.instructions(), self.transcript.messages().to_vec());
        request.picture = self.context_notes.picture();
        // Out of budget, so at the model's own level; but off stays off.
        let set = *self.config.effort.read().unwrap_or_else(|e| e.into_inner());
        if set == Effort::Off {
            request.effort = set;
        }
        let clock = Instant::now();
        // Its words are kept when it is stopped, like any other answer's.
        let spoke = AtomicBool::new(false);
        let response = tokio::select! {
            biased;
            () = self.cancel.cancelled() => return Err(RegentError::Interrupted),
            result = self.complete(&request, &spoke, None, None) => result?,
        };
        // The wrap-up is still a completion the user waits on, so it belongs in
        // `model_ms` — leaving it out would make an exhausted turn look like it
        // spent its time nowhere.
        self.timings.model_ms = self.timings.model_ms.saturating_add(elapsed_ms(clock));
        self.account_usage(&response.usage).await?;

        let text = response
            .message
            .content
            .filter(|t| !t.trim().is_empty())
            .unwrap_or_else(|| {
                "Turn budget exhausted before a wrap-up summary could be produced.".to_owned()
            });
        // Stray tool calls are dropped (none were offered) — persisting them
        // would leave the transcript with forever-pending tools.
        let assistant = ChatMessage::assistant(Some(text.clone()), vec![]);
        let completion_tokens = i64::from(response.usage.completion_tokens);
        self.transcript.push(assistant.clone())?;
        self.persist(assistant, Some(completion_tokens), response.finish_reason)
            .await?;
        tracing::info!(
            api_calls = self.turn_api_calls,
            "turn budget exhausted — wrap-up summary returned"
        );
        Ok(text)
    }
}
