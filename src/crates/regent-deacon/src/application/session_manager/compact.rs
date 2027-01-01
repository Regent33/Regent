//! "Compact" and how full a chat is: what the App's and the terminal's context
//! view stand on.

use super::SessionManager;
use super::turn_meta::timings_json;
use crate::domain::entities::RpcNotification;
use crate::domain::errors::DeaconError;
use regent_agent::{Agent, SUMMARY_NOTE};
use regent_kernel::SessionId;
use regent_store::StoredMessage;
use serde_json::json;
use std::sync::Arc;

/// What became of a wish to compact.
#[derive(Debug, PartialEq, Eq)]
pub enum Compacted {
    /// A turn is running; nothing changed.
    Busy,
    /// Nothing is older than the newest messages.
    Nothing,
    /// Tokens before and after, and the session it goes on in.
    Done(u32, u32, SessionId),
}

/// Where to open a chat.
pub(super) enum Opened {
    /// This engine has it open, under this number.
    Live(SessionId),
    Cold(SessionId),
}

/// So often a chat may have been shortened and still be shown whole.
const MOST_TIMES: usize = 40;

/// `after` begins with the summary, and perhaps a bridge; then come copies of the
/// last messages of `before`.
fn joined(mut before: Vec<StoredMessage>, after: Vec<StoredMessage>) -> Vec<StoredMessage> {
    let same = |a: &StoredMessage, b: &StoredMessage| {
        a.message.role == b.message.role
            && a.message.content == b.message.content
            && a.message.tool_call_id == b.message.tool_call_id
    };
    let copies = |skip: usize| {
        let rest = after.get(skip..).unwrap_or_default();
        let most = rest.len().min(before.len());
        let fits = |n: &usize| {
            let end = &before[before.len() - n..];
            end.iter().zip(rest).all(|(a, b)| same(a, b))
        };
        (1..=most).rev().find(fits).map(|n| skip + n)
    };
    // A chat saved by an older Regent may have changed since: then only the summary goes.
    let skip = copies(1).or_else(|| copies(2)).unwrap_or(1);
    before.extend(after.into_iter().skip(skip));
    before
}

impl SessionManager {
    /// Sums up the older part of a chat now. Never waits on a running turn.
    pub async fn compact(&self, session_id: &SessionId) -> Result<Compacted, DeaconError> {
        let (agent, key) = {
            let entries = self.entries.lock().await;
            let entry = entries
                .get(session_id)
                .ok_or_else(|| DeaconError::SessionNotFound(session_id.to_string()))?;
            (Arc::clone(&entry.agent), entry.conversation_key.clone())
        };
        let Ok(mut agent) = agent.try_lock() else {
            return Ok(Compacted::Busy);
        };
        let before = agent.context_usage().0;
        if !agent.compact_now().await? {
            return Ok(Compacted::Nothing);
        }
        self.tell_usage(session_id, &agent, &self.model_for(key.as_deref()));
        let after = agent.context_usage().0;
        Ok(Compacted::Done(before, after, agent.session_id().clone()))
    }

    /// A chat that was shortened is one chat, by its newest number. This engine
    /// may still have it open under an older one: it lets go of that, so that no
    /// chat is open twice, unless an answer runs there.
    pub(super) async fn newest_of(&self, id: SessionId) -> Result<Opened, DeaconError> {
        let newest = self.follow(id)?;
        let mut entries = self.entries.lock().await;
        if entries.contains_key(&newest) {
            return Ok(Opened::Live(newest));
        }
        let mut at = newest.clone();
        for _ in 0..MOST_TIMES {
            let Some(older) = self.store.went_on_from(&at)? else {
                break;
            };
            if let Some(entry) = entries.get(&older) {
                if entry.agent.try_lock().is_err() {
                    return Ok(Opened::Live(older));
                }
                entries.remove(&older);
            }
            self.store.hand_jobs_on(&older, &newest)?;
            at = older;
        }
        Ok(Opened::Cold(newest))
    }

    pub(crate) fn follow(&self, mut id: SessionId) -> Result<SessionId, DeaconError> {
        for _ in 0..MOST_TIMES {
            match self.store.went_on_as(&id)? {
                Some(next) => id = next,
                None => break,
            }
        }
        Ok(id)
    }

    /// A chat as it was said, for showing it: one that was shortened begins in
    /// the session before, and the copies of its newest messages come once.
    pub fn whole_chat(&self, id: &SessionId) -> Result<Vec<StoredMessage>, DeaconError> {
        let mut at = self.follow(id.clone())?;
        let mut rows = self.session_history(&at)?;
        for _ in 0..MOST_TIMES {
            let summed_up = rows.first().and_then(|m| m.message.content.as_deref());
            if !summed_up.is_some_and(|text| text.starts_with(SUMMARY_NOTE)) {
                break;
            }
            let Some(before) = self.store.session_meta(&at)?.parent_session_id else {
                break;
            };
            at = SessionId::from_string(before);
            let Ok(before) = self.session_history(&at) else {
                break; // deleted since
            };
            rows = joined(before, rows);
        }
        Ok(rows)
    }

    /// The number of the newest message in a chat.
    pub fn newest_row(&self, id: &SessionId) -> Result<i64, DeaconError> {
        Ok(self.store.newest_message(&self.follow(id.clone())?)?)
    }

    /// Emits how full the chat is and what the last turn used. Best-effort.
    pub(super) fn tell_usage(&self, session_id: &SessionId, agent: &Agent, model: &str) {
        let (context_tokens, max_context_tokens) = agent.context_usage();
        let (input_tokens, output_tokens) = agent.last_turn_usage();
        let usage_complete = agent.last_turn_usage_complete();
        let last_request_input_tokens = agent.last_request_input_tokens();
        let notification = RpcNotification::new(
            "turn.usage",
            json!({
                "session_id": session_id.to_string(),
                // Its number from now on, once it was shortened.
                "goes_on_as": (agent.session_id() != session_id).then(|| agent.session_id().as_str()),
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
                "timings_ms": timings_json(agent.last_turn_timings()),
            }),
        );
        if let Ok(line) = serde_json::to_string(&notification) {
            self.out_tx.send(line).ok();
        }
    }
}
