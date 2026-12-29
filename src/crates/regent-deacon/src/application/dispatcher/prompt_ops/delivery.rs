//! Metadata for a completed turn and the one-turn model override.
use super::{Dispatcher, SessionId, SessionManager, json};
use crate::application::dispatcher::artifacts_ops::artifacts_root;
use crate::application::dispatcher::{made, providers_ops};
use regent_providers::ChatProvider;
use std::sync::Arc;

pub(super) async fn turn_complete(
    sessions: &SessionManager,
    session_id: &SessionId,
    started: f64,
) -> serde_json::Value {
    // Additive (desktop status-bar ctx meter): the just-finished
    // turn's token spend + context budget. The desktop populates
    // the meter only when ALL THREE are present, so attach them
    // to the SUCCESS turn.complete. Best-effort: an unknown
    // session simply omits them (payload stays back-compatible).
    let mut complete = json!({"session_id": session_id.to_string()});
    if let Some((
        input_tokens,
        output_tokens,
        context_max,
        cache_read,
        cache_write,
        usage_complete,
        last_request_input_tokens,
    )) = sessions.last_turn_usage(session_id).await
        && let Some(obj) = complete.as_object_mut()
    {
        obj.insert("input_tokens".into(), json!(input_tokens));
        obj.insert("output_tokens".into(), json!(output_tokens));
        obj.insert("context_max".into(), json!(context_max));
        obj.insert("usage_complete".into(), json!(usage_complete));
        if let Some(last_input) = last_request_input_tokens {
            obj.insert("last_request_input_tokens".into(), json!(last_input));
        }
        // Additive (SPL §3.3): the cached/fresh split, present
        // only when the provider reported prompt-cache usage.
        if let Some(read) = cache_read {
            obj.insert("cache_read_tokens".into(), json!(read));
        }
        if let Some(write) = cache_write {
            obj.insert("cache_write_tokens".into(), json!(write));
        }
    }
    // Additive (SPL §3.1): why this turn was full-price, when
    // known — omitted entirely when the prefix carried over.
    if let Some(reason) = sessions.last_turn_cache_reset(session_id).await
        && let Some(obj) = complete.as_object_mut()
    {
        obj.insert("cache_reset".into(), json!(reason));
    }
    // Additive (SPL §3.3): build-time stable-prefix tier hashes
    // so clients can watch Tier 0/1 stability across turns. The
    // call also runs the fail-open cache_bust check. Best-effort
    // like the usage fields — omitted for an unknown session.
    if let Some((tier0_hash, tier1_hash)) = sessions.turn_prefix_hashes(session_id).await
        && let Some(obj) = complete.as_object_mut()
    {
        obj.insert("tier0_hash".into(), json!(tier0_hash));
        obj.insert("tier1_hash".into(), json!(tier1_hash));
    }
    // Additive: the files this turn made, for the cards under the answer.
    if let Ok(messages) = sessions.session_history(session_id) {
        let look = move || made::since(&artifacts_root(), &messages, started);
        let made = tokio::task::spawn_blocking(look).await.unwrap_or_default();
        if !made.is_empty() {
            complete["made"] = json!(made);
        }
    }
    complete
}

impl Dispatcher {
    /// The provider `/with <provider>/<model> <task>` names for this turn, with
    /// `text` cut down to the task; `None` for any other text. The error is the
    /// RPC code and what to tell the owner.
    pub(super) fn one_turn_provider(
        &self,
        text: &mut String,
    ) -> Result<Option<Arc<dyn ChatProvider>>, (i32, String)> {
        let Some((model, prompt)) = with_model_prompt(text).map_err(|why| (-32602, why))? else {
            return Ok(None);
        };
        let Some(cfg) = self.config_snapshot() else {
            let why = "/with requires a configured providers map";
            return Err((-32602, why.to_owned()));
        };
        if providers_ops::split_provider_model(&cfg, &model).is_none() {
            let why = format!(
                "unknown model route '{model}' — use /with <configured-provider>/<model> <task>"
            );
            return Err((-32602, why));
        }
        let provider = providers_ops::explicit_provider(&cfg, &model);
        *text = prompt;
        provider.map(Some).map_err(|error| {
            (
                -32000,
                format!("cannot use explicit model route '{model}': {error}"),
            )
        })
    }
}

fn with_model_prompt(text: &str) -> Result<Option<(String, String)>, String> {
    let trimmed = text.trim_start();
    let Some(rest) = trimmed
        .strip_prefix("/with")
        .filter(|rest| rest.is_empty() || rest.starts_with(char::is_whitespace))
    else {
        return Ok(None);
    };
    let rest = rest.trim_start();
    let Some((model, prompt)) = rest.split_once(char::is_whitespace) else {
        return Err("usage: /with <provider>/<model> <task>".to_owned());
    };
    let prompt = prompt.trim();
    if !model.contains('/') || prompt.is_empty() {
        return Err("usage: /with <provider>/<model> <task>".to_owned());
    }
    Ok(Some((model.to_owned(), prompt.to_owned())))
}

#[cfg(test)]
mod with_model_tests {
    use super::with_model_prompt;

    #[test]
    fn parses_a_one_turn_model_route_without_rewriting_plain_chat() {
        assert_eq!(
            with_model_prompt("/with nvidia/nvidia/nemotron review this").unwrap(),
            Some((
                "nvidia/nvidia/nemotron".to_owned(),
                "review this".to_owned()
            ))
        );
        assert_eq!(with_model_prompt("ordinary chat").unwrap(), None);
        assert!(with_model_prompt("/with nvidia/model").is_err());
    }
}
