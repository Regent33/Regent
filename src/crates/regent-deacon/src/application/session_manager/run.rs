//! The operational methods on `SessionManager`: `run_turn` (one turn on a
//! session — live credential re-merge, routing-epoch provider swap, then the
//! interruptible turn). Split from the registry struct in `mod.rs` for size;
//! the struct's private fields are reachable here because this module is a
//! descendant of the one defining it. How turns end: `closing.rs`.

use super::SessionManager;
use crate::domain::entities::RpcNotification;
use crate::domain::errors::DeaconError;
use regent_kernel::SessionId;
use regent_providers::ChatProvider;
use serde_json::json;
use std::sync::Arc;
use tokio_util::sync::CancellationToken;

impl SessionManager {
    pub async fn run_turn(
        &self,
        session_id: &SessionId,
        text: &str,
    ) -> Result<String, DeaconError> {
        self.run_turn_with_provider(session_id, text, None).await
    }

    /// Run one turn on an explicitly selected provider/model without changing
    /// the session or app default. The original provider is restored before
    /// releasing the session lock, so concurrent sessions are unaffected.
    pub async fn run_turn_with_model(
        &self,
        session_id: &SessionId,
        text: &str,
        model_override: Option<&str>,
    ) -> Result<String, DeaconError> {
        let provider = model_override.map(|model| self.provider_for_model(model));
        self.run_turn_with_provider(session_id, text, provider)
            .await
    }

    /// Run one turn with an already resolved provider. Explicit routes are
    /// resolved strictly by the dispatcher before this boundary, so they can
    /// never silently fall back to the app default.
    pub async fn run_turn_with_provider(
        &self,
        session_id: &SessionId,
        text: &str,
        provider_override: Option<Arc<dyn ChatProvider>>,
    ) -> Result<String, DeaconError> {
        // A new user message re-arms the desktop emergency stop (a chord never does).
        regent_tools::infra::computer_use::human::rearm();
        self.go_on(session_id, text, provider_override).await
    }

    /// The same for a turn nobody has just asked for (a scheduled job, work in
    /// the background, the next round toward a goal): after an emergency stop
    /// it doesn't get the screen back.
    pub(super) async fn go_on(
        &self,
        session_id: &SessionId,
        text: &str,
        provider_override: Option<Arc<dyn ChatProvider>>,
    ) -> Result<String, DeaconError> {
        // Pick up keys saved since this deacon started — the Settings panel,
        // manage_keys, and hand edits all write $REGENT_HOME/.env. A long-lived
        // deacon (the voice server's survives app restarts) re-merges them so a
        // new key works THIS turn, no restart.
        let merged = regent_tools::reload_credentials_from_dotenv();
        if merged > 0 {
            tracing::info!(merged, "re-merged updated credentials from .env");
            self.keys_changed();
        }
        let (agent_arc, interrupt_arc, epoch_arc, conversation_key, connectors) = {
            let entries = self.entries.lock().await;
            match entries.get(session_id) {
                Some(e) => (
                    Arc::clone(&e.agent),
                    Arc::clone(&e.interrupt),
                    Arc::clone(&e.provider_epoch),
                    e.conversation_key.clone(),
                    Arc::clone(&e.connectors),
                ),
                None => return Err(DeaconError::SessionNotFound(session_id.to_string())),
            }
        };

        let mut agent = agent_arc.lock().await;
        self.follow_connectors(&mut agent, &connectors, conversation_key.as_deref());
        let override_model = provider_override
            .as_ref()
            .map(|provider| provider.model().to_owned());
        let provider_was_overridden = provider_override.is_some();
        // A model/key/config change (here, or in config.yaml by another deacon)?
        // A fresh provider applies it to THIS turn. Costs the cached prefix.
        self.follow_config();
        let epoch = self.routing_epoch();
        if epoch_arc.load(std::sync::atomic::Ordering::Acquire) != epoch {
            agent.set_limits(&self.template());
        }
        if let Some(provider) = provider_override {
            agent.set_provider(provider);
            agent.mark_provider_routed();
        } else if epoch_arc.load(std::sync::atomic::Ordering::Acquire) != epoch {
            agent.set_provider(self.provider_for(conversation_key.as_deref()));
            epoch_arc.store(epoch, std::sync::atomic::Ordering::Release);
            agent.mark_provider_routed(); // SPL P2 (§3.1): the cold cache is this turn's.
        }
        // Checked again before each model call: a job takes a switch next step.
        agent.set_provider_refresh(
            (!provider_was_overridden)
                .then(|| self.provider_refresh(&epoch_arc, conversation_key.as_deref())),
        );
        // W3 step 5 — the memory canary: memory saved since this session's
        // prompt was frozen, which is the only thing retrieval can add that the
        // block does not already carry (see `memory_canary`). Off by default,
        // and a no-op on an ordinary turn.
        let text = &*self.canary_note(session_id, text).await;

        agent.reset_interrupt();
        let agent_cancel = agent.cancel_handle();

        let session_cancel = CancellationToken::new();
        *interrupt_arc.lock().await = Some(session_cancel.clone());

        let watcher = tokio::spawn(async move {
            session_cancel.cancelled().await;
            agent_cancel.cancel();
        });

        super::prefetch::look_at_the_project(&mut agent, conversation_key.as_deref()).await;
        self.listen_as_chat(session_id, &mut agent);
        let result = agent.run_turn(text).await;
        let answer = result.as_deref().ok();
        self.settle_own_cards(session_id, answer, agent.has_read().1);
        if result.is_err() {
            self.forget_steering(session_id);
        }
        // Reveal-on-stuck grows Tier-0 tool definitions inside the turn. Rebase
        // while this agent's turn mutex is still held, before any next turn can
        // clear the attribution or telemetry can inspect the old baseline.
        if agent.last_cache_reset() == Some("tiering") {
            let definitions = serde_json::to_string(&agent.tool_definitions()).unwrap_or_default();
            self.rebase_tool_definitions(session_id, &definitions).await;
        }
        // Emit post-turn context usage so the CLI status line can show the
        // context-fill bar + model (Hermes-style). Best-effort; other surfaces
        // (HTTP/gateway) don't read this notification, so it's harmless there.
        if result.is_ok() {
            let (context_tokens, max_context_tokens) = agent.context_usage();
            let (input_tokens, output_tokens) = agent.last_turn_usage();
            let usage_complete = agent.last_turn_usage_complete();
            let last_request_input_tokens = agent.last_request_input_tokens();
            let model =
                override_model.unwrap_or_else(|| self.model_for(conversation_key.as_deref()));
            let notification = RpcNotification::new(
                "turn.usage",
                json!({
                    "session_id": session_id.to_string(),
                    "context_tokens": context_tokens,
                    "max_context_tokens": max_context_tokens,
                    // Additive (M8 status-bar context meter): the just-finished
                    // turn's token spend + the context budget under the name the
                    // desktop expects. `context_max` == `max_context_tokens`.
                    "input_tokens": input_tokens,
                    "output_tokens": output_tokens,
                    // How much of the input the provider had ready, at a
                    // tenth of the price or less. `null`: it didn't say.
                    "cache_read_tokens": agent.last_turn_cache_usage().0,
                    "usage_complete": usage_complete,
                    "last_request_input_tokens": last_request_input_tokens,
                    "context_max": max_context_tokens,
                    // Additive: how much of `context_tokens` is the tool
                    // catalog. It is fixed per turn and not reducible by
                    // compaction, so "73% full" reads very differently when a
                    // large slice of it is schemas the user never sent.
                    "tool_schema_tokens": agent.tool_schema_tokens(),
                    // Additive: the estimate at which compaction fires and the
                    // session splits into a summarized child. 100% of the window
                    // is the wrong landmark for a meter — this is the one that
                    // actually happens to the user. `null` when compaction can't
                    // fire (disabled, or breaker open).
                    "compact_at_tokens": agent.compaction_threshold(),
                    // This is deliberately an estimate of the NEXT request;
                    // provider-reported observed request size is separate.
                    "context_estimated": true,
                    "model": model,
                    // Additive: per-phase wall clock for this turn, in ms.
                    // Until now no surface could say WHY a reply took as long
                    // as it did — only that it had.
                    "timings_ms": super::turn_meta::timings_json(agent.last_turn_timings()),
                }),
            );
            if let Ok(line) = serde_json::to_string(&notification) {
                self.out_tx.send(line).ok();
            }
        }
        if provider_was_overridden {
            agent.set_provider(self.provider_for(conversation_key.as_deref()));
            epoch_arc.store(epoch, std::sync::atomic::Ordering::Release);
            // The following default-model turn also starts a fresh provider
            // cache because this one-shot turn intentionally changed routes.
            agent.mark_provider_routed();
        }
        watcher.abort();
        *interrupt_arc.lock().await = None;
        // Move the idle clock: this session is demonstrably alive, so the
        // sweep must not treat it as walked-away-from for another interval.
        if let Some(entry) = self.entries.lock().await.get(session_id) {
            entry
                .last_turn_at
                .store(super::now_epoch(), std::sync::atomic::Ordering::Release);
        }
        result.map_err(DeaconError::Core)
    }
}
