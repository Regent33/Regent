//! Tool dispatch for one assistant batch: the loop guard, partitioned
//! (parallel-read / serial-write) execution, result persistence, tools that
//! `load_tools` brought in, and the deferred-tool reveal when a tool keeps
//! failing.

use super::loop_guard::{Call, DOOM_LOOP_NUDGE, LoopGuard, REPEAT_NUDGE};
use super::output_check::RetryState;
use super::{spoken_point, turn_support};
use crate::application::agent::Agent;
use crate::application::agent::prefetch::{apart, to_be_shown};
use crate::application::agent::telemetry::elapsed_ms;
use crate::application::delegation::share::{Shared, TURN};
use regent_kernel::{ChatMessage, RegentError, ToolCall, ToolDefinition, tool_error_json};
use std::sync::{Arc, PoisonError};
use std::time::Instant;

impl Agent {
    /// Executes one assistant message's tool calls and records their results.
    /// The loop guard answers the third identical single-call batch in a row,
    /// and any lookup repeated with the same arguments, with a nudge instead
    /// of running it; the caller ends a turn the guard calls stuck.
    pub(super) async fn dispatch_tools(
        &mut self,
        assistant: &ChatMessage,
        guard: &mut LoopGuard,
        definitions: &mut Vec<ToolDefinition>,
        retry: &mut RetryState,
    ) -> Result<(), RegentError> {
        let batch: Vec<Call> = assistant
            .tool_calls
            .iter()
            .map(|c| (c.name.clone(), c.arguments.clone()))
            .collect();
        // Counted first: a doom-loop nudge returns early, and a model repeating
        // one lookup must still reach the guard's stuck limit.
        let skip = guard.repeats(&batch);
        if guard.doom_loop(&batch) {
            tracing::warn!(
                tool = batch[0].0,
                "doom loop detected — skipping dispatch, nudging the model"
            );
            let call = &assistant.tool_calls[0];
            let message =
                ChatMessage::tool_result(&call.id, &call.name, tool_error_json(DOOM_LOOP_NUDGE));
            self.transcript.push(message.clone())?;
            self.persist(message, None, None).await?;
            return Ok(());
        }
        let early = std::mem::take(
            self.ran_early
                .get_mut()
                .unwrap_or_else(PoisonError::into_inner),
        );
        let mut run: Vec<ToolCall> = assistant
            .tool_calls
            .iter()
            .zip(&skip)
            .filter(|(_, skipped)| !**skipped)
            .map(|(call, _)| match self.provider.sees_pictures() {
                true => to_be_shown(call),
                false => call.clone(),
            })
            .collect();
        // Its first steps may be done already, or all there will be of it.
        let mut settled = match run.first_mut() {
            Some(first) if !early.is_empty() && !skip[0] => early.rest_of(first),
            _ => None,
        };
        if settled.is_some() {
            run.remove(0);
        }
        // One left by a step that was cut short is not this one's.
        drop(self.tool_context.outside().take_picture());
        if run.len() < batch.len() {
            tracing::warn!(
                repeated = batch.len() - run.len(),
                "repeated lookups answered from earlier results"
            );
        }

        // Partitioned dispatch (gap L3): contiguous runs of read-only calls
        // execute in parallel; mutating calls execute serially, in call
        // order — two file_edits on the same file (or an edit racing the
        // build in `terminal`) must never interleave. Results re-attach in
        // original call order either way (runs execute in order; join_all
        // preserves input order within a run).
        let aloud = self
            .delta_sink
            .as_ref()
            .filter(|_| spoken_point::walkthrough(&run));
        let shared = Shared {
            provider: Arc::clone(&self.provider),
            spent: self.spent.clone(),
        };
        let dispatch_runs = TURN.scope(
            shared,
            turn_support::dispatch_partitioned(
                &self.catalog,
                &self.tool_context,
                &run,
                aloud,
                (early.order.then(false), early.failed),
            ),
        );
        // Interruptible: a cancel drops the in-flight dispatch future, which
        // drops every tool — including delegated children (they run as
        // futures inside this tree) — so cancellation propagates downward.
        let clock = Instant::now();
        let results = tokio::select! {
            biased;
            () = self.cancel.cancelled() => return Err(RegentError::Interrupted),
            results = dispatch_runs => results,
        };
        self.timings.tools_ms = self.timings.tools_ms.saturating_add(elapsed_ms(clock));
        let mut failed = Vec::new();
        let mut ran = results.into_iter();
        for (i, (call, skipped)) in assistant.tool_calls.iter().zip(&skip).enumerate() {
            let mut result = if *skipped {
                serde_json::json!({ "repeat": true, "note": REPEAT_NUDGE }).to_string()
            } else if let Some(settled) = settled.take() {
                settled
            } else {
                let result = ran.next().unwrap_or_default();
                match i == 0 && !early.is_empty() {
                    true => early.whole(&result),
                    false => result,
                }
            };
            // The screen's, or what a connector made: Blender, Roblox Studio.
            if let Some(picture) = self.tool_context.outside().take_picture() {
                let (text, picture) = apart(result, Some(picture));
                result = text;
                if let Some(mut picture) = picture {
                    picture.call.clone_from(&call.id);
                    self.context_notes.show(Some(picture));
                }
            }
            retry.job_at_work |= super::promise_check::sets_a_job_to_work(&call.name, &result);
            if turn_support::is_error(&result) {
                failed.push(call.name.clone());
            } else if !skipped && !regent_kernel::is_read_only_tool(&call.name) {
                self.acted += 1;
            }
            let message = ChatMessage::tool_result(&call.id, &call.name, result);
            self.transcript.push(message.clone())?;
            self.persist(message, None, None).await?;
        }
        // What `load_tools` just brought in is listed from the very next model
        // call. Listed only next turn, a model can't see the schema, and GLM 5.3
        // Flash called load_tools ["terminal"] 76 times instead (live,
        // 2026-10-19). The cache resets once either way: now, not next turn.
        if run.iter().any(|call| call.name == "load_tools") {
            let listed = self.catalog.definitions();
            if listed.len() > definitions.len() {
                *definitions = listed;
                self.note_cache_reset("tiering");
            }
        }
        // Not at the first failure: after one mistyped edit every request of a
        // coding task carried 15,000 tokens of tools instead of 4,000, and the
        // provider read the whole chat anew (benchmark, 2026-12-28).
        let stuck = failed.iter().any(|name| retry.failing.contains(name));
        retry.failing = failed;
        if stuck {
            let revealed = self.catalog.reveal_all_deferred();
            if revealed > 0 {
                *definitions = self.catalog.definitions();
                // Same deliberate Tier-0 change as the reasoning-only reveal —
                // attribute it so the ledger baseline is rebased once.
                self.note_cache_reset("tiering");
                tracing::warn!(
                    model = self.provider.model(),
                    revealed,
                    "a tool keeps failing — revealing deferred tools for the next model iteration"
                );
            }
        }
        Ok(())
    }
}
