//! `usage.get`: tokens and price of this chat, today and the last seven days.
//! `insights.get`: everything since the first chat, and where it went.

use super::Dispatcher;
use crate::domain::config::ProviderKind;
use crate::domain::entities::{RpcRequest, err_response, ok_response};
use regent_store::{Ever, Store, StoreError, UsageBy, UsageOf, UsageSum};
use serde_json::{Value, json};

impl Dispatcher {
    pub(in crate::application::dispatcher) fn used_request(&self, req: RpcRequest) {
        let store = self.sessions.store_handle();
        let found = match req.method.as_str() {
            "insights.get" => insights(store),
            _ => usage(store, req.params["session_id"].as_str()),
        };
        match found {
            Ok(mut found) => {
                if req.method == "usage.get" {
                    found["plan"] = json!(self.has_plan());
                }
                self.send(ok_response(req.id, found));
            }
            Err(e) => self.send(err_response(req.id, -32000, e.to_string())),
        }
    }

    /// Whether a ChatGPT plan is set up. What is left of it OpenAI only shows
    /// on its own page (looked up 2026-12-29).
    fn has_plan(&self) -> bool {
        let config = self.config_snapshot().unwrap_or_default();
        let mut kinds = config.providers.values().map(|spec| spec.kind);
        kinds.any(|kind| kind == ProviderKind::ChatGpt)
    }
}

/// `cost` is in dollars, and that of the `priced` calls alone.
fn lines(sums: &[UsageSum]) -> Value {
    let line = |s: &UsageSum| {
        json!({
            "name": s.name, "calls": s.calls, "input": s.input, "cached": s.cached,
            "output": s.output, "priced": s.priced, "cost": s.cost_nanos as f64 / 1e9,
        })
    };
    sums.iter().map(line).collect()
}

fn usage(store: &Store, chat: Option<&str>) -> Result<Value, StoreError> {
    let part = |of| -> Result<Value, StoreError> {
        let models = store.usage(of, UsageBy::Model)?;
        let kinds = store.usage(of, UsageBy::Kind)?;
        Ok(json!({ "models": lines(&models), "kinds": lines(&kinds) }))
    };
    let mut week = part(UsageOf::Days(7))?;
    week["days"] = lines(&store.usage(UsageOf::Days(7), UsageBy::Day)?);
    let mut found = json!({ "today": part(UsageOf::Days(1))?, "week": week });
    if let Some(chat) = chat {
        let (read, written) = store.chat_tokens(chat)?;
        found["chat"] = part(UsageOf::Chat(chat))?;
        found["chat"]["ever"] = json!({ "input": read, "output": written });
    }
    Ok(found)
}

fn insights(store: &Store) -> Result<Value, StoreError> {
    let r = store.insights()?;
    let ever = |rows: Vec<Ever>| -> Value {
        let line = |(name, sessions, input, output)| json!({ "name": name, "sessions": sessions, "input": input, "output": output });
        rows.into_iter().map(line).collect()
    };
    const EVER: f64 = 36_500.0;
    let mut tools: Vec<_> = store.tool_use_counts(EVER)?.into_iter().collect();
    tools.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    let tools: Vec<_> = (tools.iter().take(10))
        .map(|(name, calls)| json!({ "name": name, "calls": calls }))
        .collect();
    Ok(json!({
        "sessions": r.sessions,
        "turns": r.turns,
        "turns_ok": r.turns_ok,
        "input_tokens": r.input_tokens,
        "output_tokens": r.output_tokens,
        "api_calls": r.api_calls,
        "unreported_usage_calls": r.unreported_usage_calls,
        "legacy_usage_unverified": r.legacy_usage_unverified,
        "messages": r.messages,
        "kinds": ever(store.usage_ever(false)?),
        "models": ever(store.usage_ever(true)?),
        "chats": ever(store.biggest_chats()?),
        "tools": tools,
    }))
}
