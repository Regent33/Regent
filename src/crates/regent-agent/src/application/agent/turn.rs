//! The turn loop: assemble context → (interruptible) model call → execute
//! tools → observe → check stop conditions. Stop conditions (budget,
//! interrupt) are checked here, never left to the model. Compression runs as a
//! child-session split, never by mutating history.
//! Split across: model_call.rs (request + usage), ask_model.rs (the round
//! trip), output_check.rs (repair
//! retries), dispatch.rs (doom-loop guard + tool execution).

use super::telemetry::elapsed_ms;
use super::{Agent, TurnTimings};
use crate::application::delegation::share::Spent;
use crate::domain::prompts::{STUCK_PROMPT, WRAP_UP_PROMPT};
use goes_on::on_the_way;
use output_check::{GO_ON, OutputCheck, RetryState};
use regent_kernel::{ChatMessage, RegentError};
use std::time::Instant;

mod ask_model;
mod dispatch;
pub(crate) mod early_steps;
mod goes_on;
mod loop_guard;
mod model_call;
mod output_check;
mod promise_check;
mod spoken_point;
mod turn_support;
mod ultra;
mod wrap_up;
pub(super) use turn_support::is_error;

/// The interrupt flavour of `NO_REPLY`: says WHO stopped it, so the model
/// reads the next message as a redirect rather than as a retry after a fault.
const INTERRUPTED_NOTE: &str = "(no reply — the user interrupted me before I answered)";

impl Agent {
    /// Runs one user turn and records its outcome in the turns ledger. On
    /// success — or an interrupted turn that left a partial tool exchange — the
    /// background review fork (if configured) is spawned, fire-and-forget,
    /// never blocking the reply.
    pub async fn run_turn(&mut self, user_text: &str) -> Result<String, RegentError> {
        self.run_turn_within(user_text, Spent::default()).await
    }

    /// The same for an agent of a turn: what it uses is counted with that turn.
    pub(crate) async fn run_turn_within(
        &mut self,
        user_text: &str,
        spent: Spent,
    ) -> Result<String, RegentError> {
        self.spent = spent;
        // A single message no window can hold fails HERE, with an actionable
        // message, instead of burning a provider call on a guaranteed 400 —
        // compaction can't shrink one message it must protect. Same chars/4
        // convention as the compression preflight.
        let input_est = user_text.len() as u64 / 4;
        let max = self.effective_max_context();
        if input_est > u64::from(max) {
            return Err(RegentError::Input(format!(
                "input is ~{}k tokens but {}'s context window is ~{}k — save it \
                 to a file and point me at it (I read documents in slices), or \
                 split it across messages",
                input_est / 1000,
                self.provider.model(),
                max / 1000
            )));
        }
        let started_at = regent_store::now_epoch();
        // Reset HERE, not inside the loop below: the turn's first store write is
        // the user message, which `run_turn_inner` persists before it reaches
        // its own bookkeeping. Resetting there discarded that write's cost and
        // left it in the unattributed residual — which the residual is
        // documented NOT to contain, so a blocking SQLite append under WAL
        // contention was being reported as in-memory work.
        self.timings = TurnTimings::default();
        let clock = Instant::now();
        let result = self.run_turn_inner(user_text).await;
        self.context_notes.show(None);
        // A successful turn is always review-worthy. A failed/interrupted turn is
        // only worth reviewing if it left a *partial tool exchange* (settling
        // pending tools produced rows) — a turn that reverted to pre-turn state
        // has nothing new to learn, and re-reviewing old history is wasteful.
        let mut review_worthy = result.is_ok();
        if result.is_err() {
            // A failed/interrupted turn can leave the transcript illegal for the
            // next turn in two ways:
            //  1. an assistant message with tool calls but no results (interrupted
            //     mid-dispatch) — settle them with synthetic results, persisted so
            //     a resumed session replaying the store stays legal;
            //  2. a trailing user message with no reply — close it with a note
            //     saying no answer came, which keeps the QUESTION in context.
            //     (It used to be dropped: barging in on "make a deck about X"
            //     and typing "proceed" left the model a transcript containing
            //     only "proceed".)
            let settled = self
                .transcript
                .settle_pending_tools("interrupted before completion");
            review_worthy = !settled.is_empty();
            for msg in settled {
                let _ = self.persist(msg, None, None).await;
            }
            let by_user = matches!(&result, Err(RegentError::Interrupted));
            let note = if by_user {
                INTERRUPTED_NOTE
            } else {
                regent_kernel::NO_REPLY
            };
            // They read these words, so they stay: reopened, a stopped chat
            // said only that it was stopped (2026-12-27).
            let half = std::mem::take(self.half_said.get_mut().unwrap_or_else(|e| e.into_inner()));
            let closed = if half.trim().is_empty() {
                self.transcript.close_trailing_user(note)
            } else {
                self.transcript.close_half_said(&half, by_user)
            };
            if let Some(msg) = closed {
                let _ = self.persist(msg, None, None).await;
            }
        }
        // Stamped after the recovery writes above, not before them: the caller
        // is still blocked here, and those are `persist` calls that bill
        // `store_ms`. Stamping earlier let the buckets exceed the total on
        // exactly the interrupted turns people complain about.
        self.timings.total_ms = elapsed_ms(clock);
        self.record_turn_outcome(&result, started_at).await;
        if review_worthy {
            self.spawn_review_if_configured();
        }
        result
    }

    async fn run_turn_inner(&mut self, user_text: &str) -> Result<String, RegentError> {
        let user = ChatMessage::user(user_text);
        self.transcript.push(user.clone())?;
        self.persist(user, None, None).await?;
        self.attach_prefetched(user_text).await?;

        // Built once per turn from the same catalog — byte-stable ordering.
        // `mut` only so the reasoning-only recovery can rebuild it after
        // revealing deferred tools (the rare stuck path; the happy path never
        // reassigns it, so the cached tool-list prefix is untouched).
        let mut definitions = self.catalog.definitions();
        self.turn_api_calls = 0;
        self.last_turn_budget_exhausted = false;
        self.last_request_input_tokens = None;
        self.last_turn_cache_read = None;
        self.last_turn_cache_write = None;
        // A routing-epoch provider swap (stamped by the deacon before the turn)
        // is the one reset cause that originates outside this loop — seed it now.
        // Only tiering may override it: a definitions reveal must remain visible
        // so the deacon can rebase its ledger. `None` normally.
        self.last_cache_reset = self.pending_cache_reset.take();
        // Model the current provider answers as, captured before the loop: a
        // change mid-turn means the fallback chain failed over (SPL §3.2).
        let start_model = self.provider.model().to_owned();
        // Gap L1, widened: repeated calls this turn (see `loop_guard`).
        let mut guard = loop_guard::LoopGuard::default();
        let mut retry = RetryState::new();

        loop {
            if self.cancel.is_cancelled() {
                return Err(RegentError::Interrupted);
            }
            if self.turn_api_calls >= self.config.max_iterations {
                return self.budget_wrap_up(WRAP_UP_PROMPT).await;
            }
            if self.day_is_used_up()? {
                return self.budget_wrap_up(WRAP_UP_PROMPT).await;
            }
            // Per-turn token ceiling: halt before spending past the cap (the
            // call that crosses it completes; the next iteration stops here).
            if self.spent.reaches(self.config.max_turn_tokens) {
                tracing::warn!(
                    ceiling = self.config.max_turn_tokens,
                    api_calls = self.turn_api_calls,
                    "per-turn token ceiling reached — wrapping up turn"
                );
                return self.budget_wrap_up(WRAP_UP_PROMPT).await;
            }
            // A model switch since the last call (a long job) lands now, before
            // compaction sizes against the window of whoever answers next.
            self.refresh_provider();
            // History-side levers in tier order (§3.8 + gap C3): stub stale
            // tool results, then collapse older exchanges' fat arguments —
            // both push the compaction trigger below out further.
            let levers = Instant::now();
            self.maybe_prune();
            self.maybe_collapse();
            self.timings.levers_ms = self.timings.levers_ms.saturating_add(elapsed_ms(levers));
            let compaction = Instant::now();
            self.maybe_compress().await?;
            self.timings.compact_ms = self
                .timings
                .compact_ms
                .saturating_add(elapsed_ms(compaction));

            let response = self
                .call_model(&mut definitions, &retry, &start_model)
                .await?;

            let mut assistant = response.message;
            let goes_on = on_the_way(&mut assistant);
            match self.check_model_output(&assistant, &mut definitions, &mut retry)? {
                OutputCheck::Retry => continue,
                OutputCheck::Proceed => {}
            }
            retry.go_on = goes_on.then_some(GO_ON);
            let completion_tokens = i64::from(response.usage.completion_tokens);
            self.transcript.push(assistant.clone())?;
            self.persist(
                assistant.clone(),
                Some(completion_tokens),
                response.finish_reason.clone(),
            )
            .await?;

            if assistant.tool_calls.is_empty() {
                // Said while this answer was written: the turn goes on.
                if self.between_steps().await? {
                    continue;
                }
                return Ok(assistant.content.unwrap_or_default());
            }

            self.say_meanwhile(&assistant, &mut retry);
            self.dispatch_tools(&assistant, &mut guard, &mut definitions, &mut retry)
                .await?;
            if let Some(spoken) = self.said_while_showing(&assistant) {
                if !self.only_began(&assistant, &spoken) {
                    return self.finish_spoken(&assistant, spoken).await;
                }
                self.say_ahead(&assistant, &spoken, &mut retry);
            }
            if guard.stuck() {
                tracing::warn!(
                    api_calls = self.turn_api_calls,
                    "turn stuck repeating lookups — wrapping up"
                );
                return self.budget_wrap_up(STUCK_PROMPT).await;
            }
            self.between_steps().await?;
        }
    }
}
