//! A chat that got too long: the older part becomes a summary, the newest
//! messages stay as they are, and it goes on in a child session. Split from
//! `lifecycle.rs` (file-size rule).

use crate::application::agent::Agent;
use crate::domain::compression;
use regent_kernel::{ChatMessage, RegentError, SessionId};
use regent_providers::{ChatRequest, ChatResponse};
use regent_store::StoreError;
use std::sync::Arc;

/// ADR-038 P3: the one-line identity re-anchor injected ahead of every
/// compaction summary (see `maybe_compress`). One sentence on purpose —
/// re-anchoring is a nudge back to the trained register, not a second
/// system prompt.
pub const IDENTITY_REANCHOR: &str = "[Identity re-anchor: you are Regent — continue in the \
     character, values, and voice your system prompt and constitution define.]";

impl Agent {
    /// One call, to the owner's model for summaries where there is one. When
    /// that one can't (its window is too small, its credit is used up), the
    /// chat's own does it: a summary must never be what ends a chat.
    async fn summarize(&self, request: &ChatRequest) -> Result<ChatResponse, RegentError> {
        if let Some(own) = self.config.summary_model.get() {
            match own.complete(request).await {
                Ok(summary) => return Ok(summary),
                Err(error) => {
                    tracing::warn!(%error, model = own.model(), "the model for summaries failed; the chat's own takes over");
                }
            }
        }
        Ok(self.provider.complete(request).await?)
    }

    /// Preflight compression: when the estimated prompt
    /// crosses the threshold, summarize the head, keep the newest messages
    /// verbatim, and split into a **child session** (lineage) — the original
    /// session is ended with reason "compressed" and never mutated.
    pub(crate) async fn maybe_compress(&mut self) -> Result<(), RegentError> {
        // `None` covers both "disabled by config" and Gap C4: once a pass failed
        // to shrink below threshold, another would just split sessions forever —
        // the breaker stays open. Same accessor the status meter reads, so the
        // marked threshold is always the enforced one.
        let Some(threshold) = self.compaction_threshold() else {
            return Ok(());
        };
        // The tool catalog is part of the request whether or not the transcript
        // knows it, so it counts toward the trigger: compaction has to leave
        // room for a fixed cost it can never shrink.
        let fixed = self.tool_schema_tokens();
        if self.estimate() <= threshold {
            return Ok(());
        }
        // Nothing to summarize our way out of: the catalog alone does not fit.
        // Say that instead of spending a summarizer call to discover it and
        // then reporting "compaction ineffective", which names the wrong cause.
        if fixed >= threshold {
            self.compression_broken = true;
            tracing::warn!(
                tool_schema_tokens = fixed,
                threshold,
                window = self.effective_max_context(),
                "the tool catalog alone exceeds the compaction threshold — \
                 compaction cannot help; use a larger window or a smaller catalog"
            );
            return Ok(());
        }
        self.compress(threshold).await?;
        Ok(())
    }

    /// "Compact": the owner wants the older part summed up now, however full it
    /// is. `false`: there is nothing older than the newest messages.
    pub async fn compact_now(&mut self) -> Result<bool, RegentError> {
        let max = self.effective_max_context();
        let threshold = self.compaction_threshold().unwrap_or(max);
        // Where the automatic one gave up, this is another try.
        self.compression_broken = false;
        self.compress(threshold).await
    }

    fn estimate(&self) -> u32 {
        compression::estimate_tokens(&self.system_prompt, self.transcript.messages())
            + self.tool_schema_tokens()
    }

    /// Sums up all but the newest messages. `false`: there was nothing to.
    async fn compress(&mut self, threshold: u32) -> Result<bool, RegentError> {
        let settings = &self.config.compression;
        let (fixed, estimate) = (self.tool_schema_tokens(), self.estimate());
        let Some((head, tail)) =
            compression::split_for_compression(self.transcript.messages(), settings.protect_last_n)
        else {
            return Ok(false);
        };
        tracing::info!(
            estimate,
            threshold,
            summarized = head.len(),
            kept = tail.len(),
            "context compression triggered"
        );

        // One summarizer call on the same provider chain (auxiliary models
        // arrive with the memory milestone).
        let summary_request = ChatRequest::new(
            compression::SUMMARIZER_SYSTEM,
            vec![ChatMessage::user(compression::render_for_summary(&head))],
        );
        let summary_response = self.summarize(&summary_request).await?;
        self.account_usage(&summary_response.usage).await?;
        let summary_text = summary_response
            .message
            .content
            .unwrap_or_else(|| "(summarizer returned no text)".to_owned());

        // ADR-038 P3: one-line identity re-anchor at the compaction boundary.
        // A byte-stable identity block alone doesn't keep the model ATTENDING
        // to it as context grows (attention decay — the persona-drift
        // finding, plan §8.1 Q6); a single post-compaction re-anchor restores
        // the trained register. Token-free in cache terms: compaction resets
        // the cache here anyway.
        let summary_text = format!("{IDENTITY_REANCHOR}\n\n{summary_text}");

        let new_transcript = compression::rebuild_transcript(&summary_text, tail)?;

        // Gap C4 post-telemetry + circuit breaker: if the rewrite didn't get
        // us back under threshold (protected tail too fat, summary too long),
        // don't try again this session.
        let post_estimate =
            compression::estimate_tokens(&self.system_prompt, new_transcript.messages()) + fixed;
        if post_estimate > threshold {
            self.compression_broken = true;
            tracing::warn!(
                tokens_before = estimate,
                tokens_after = post_estimate,
                threshold,
                "compaction ineffective — circuit breaker open for this session"
            );
        }

        // Session split: child carries the same frozen prompt; parent points
        // back for lineage walks.
        let child_id = SessionId::generate();
        let store = Arc::clone(&self.store);
        let old_id = self.session_id.clone();
        let child_for_write = child_id.clone();
        let source = self.config.source.clone();
        let model = self.provider.model().to_owned();
        let system_prompt = self.system_prompt.clone();
        let messages = new_transcript.messages().to_vec();
        tokio::task::spawn_blocking(move || -> Result<(), StoreError> {
            store.create_session(
                &child_for_write,
                &source,
                Some(&model),
                Some(&system_prompt),
                Some(&old_id),
            )?;
            for message in &messages {
                store.append_message(&child_for_write, message, None, None)?;
            }
            store.go_on_as(&old_id, &child_for_write)?;
            store.end_session(&old_id, "compressed")
        })
        .await
        .map_err(|join_error| RegentError::Store(join_error.to_string()))??;

        // Episodic anchor: the summary that just left the context window
        // becomes a graph node tied to the parent session — recallable via
        // memory_search long after the transcript is gone.
        if let Some(graph) = self.graph.clone() {
            let old = self.session_id.clone();
            let summary = summary_text.clone();
            let episode =
                tokio::task::spawn_blocking(move || graph.record_episode(old.as_str(), &summary))
                    .await;
            match episode {
                Ok(Ok(node_id)) => tracing::info!(node_id, "episode recorded"),
                Ok(Err(error)) => tracing::warn!(%error, "episode capture failed"),
                Err(join_error) => tracing::warn!(%join_error, "episode task failed"),
            }
        }

        tracing::info!(
            parent = %self.session_id, child = %child_id,
            tokens_before = estimate, tokens_after = post_estimate,
            "session split complete"
        );
        // SPL cache-reset seam: compaction rewrites history wholesale — this turn
        // is full-price on the new child session. Overrides a pruning reason.
        self.note_cache_reset("compaction");
        self.session_id = child_id;
        self.transcript = new_transcript;
        self.context_notes.rearm(); // the history is a new, shorter one
        Ok(true)
    }
}
