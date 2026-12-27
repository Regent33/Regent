//! Butler and Regent anywhere answer "where is…" with `point_at`, and each
//! call carries `say`: the sentence to speak as its mark appears. When every
//! call in a reply is a point that landed and says something, those words are
//! the answer and the turn ends there, with no second model call (4-21 s on
//! the call model, measured 2026-10-18) to say what the first already knew.
//! `show_media` answers "show me…" the same way, `open_url` and `play` "open…",
//! and the last action of `computer_use` "click…", once it is known to have
//! worked.

use super::super::Agent;
use regent_kernel::{ChatMessage, RegentError, Role, ToolCall};
use serde_json::Value;

/// The tools that put something on screen, and what each result carries when
/// it did.
const SHOWS: [(&str, &str); 4] = [
    ("point_at", "point"),
    ("show_media", "media"),
    ("open_url", "opened"),
    ("play", "playing"),
];
/// Set by `computer_use` when its last action worked and carried a `say`.
const DONE: &str = "done";

fn shows(tool: &str) -> Option<&'static str> {
    SHOWS.iter().find(|(name, _)| *name == tool).map(|s| s.1)
}

fn say(call: &ToolCall) -> Option<String> {
    let args = serde_json::from_str::<Value>(&call.arguments).ok()?;
    let say = args.get("say")?.as_str()?.trim();
    (!say.is_empty()).then(|| say.to_owned())
}

/// Steps for the owner to do one by one (`point_at` with `wait`). Each is said
/// as its mark goes up, not when the last one has landed: that is minutes away.
pub(super) fn walkthrough(calls: &[ToolCall]) -> bool {
    let waits = |call: &ToolCall| {
        serde_json::from_str::<Value>(&call.arguments).is_ok_and(|a| a["wait"] == true)
    };
    calls.iter().all(|call| shows(&call.name).is_some()) && calls.iter().any(waits)
}

/// What to say for one step of a walkthrough, once `result` shows it landed.
/// It ends like a sentence: a call speaks sentence by sentence.
pub(super) fn step_said(call: &ToolCall, result: &str) -> Option<String> {
    let result = serde_json::from_str::<Value>(result).ok()?;
    result.get(shows(&call.name)?)?;
    let say = say(call)?;
    let stop = if say.ends_with(['.', '!', '?', '…']) {
        ""
    } else {
        "."
    };
    Some(format!(" {say}{stop}"))
}

impl Agent {
    /// What to say and stop on: `assistant` only pointed or showed things,
    /// every one landed, and each carries a `say`. The words come from the model's own calls,
    /// never from a tool's result, so nothing a tool reads can end a turn.
    pub(super) fn said_while_showing(&self, assistant: &ChatMessage) -> Option<String> {
        let calls = &assistant.tool_calls;
        if let Some(said) = self.said_when_done(calls) {
            return Some(said);
        }
        if calls.is_empty() || calls.iter().any(|call| shows(&call.name).is_none()) {
            return None;
        }
        // This batch's results are the tool messages at the end.
        let results: Vec<&ChatMessage> = self
            .transcript
            .messages()
            .iter()
            .rev()
            .take_while(|m| m.role == Role::Tool)
            .collect();
        let landed = |id: &str, key: &str| {
            results.iter().any(|m| {
                m.tool_call_id.as_deref() == Some(id)
                    && m.content
                        .as_deref()
                        .and_then(|c| serde_json::from_str::<Value>(c).ok())
                        .is_some_and(|v| v.get(key).is_some())
            })
        };
        let mut said = Vec::with_capacity(calls.len());
        for call in calls {
            let say = say(call)?;
            if !landed(&call.id, shows(&call.name)?) {
                return None;
            }
            said.push(say);
        }
        Some(said.join(" "))
    }

    /// The words for the last of an answer's screen actions, once the computer
    /// has made sure that it worked. One before it that failed ends the list,
    /// so then this one was never done.
    fn said_when_done(&self, calls: &[ToolCall]) -> Option<String> {
        let last = calls.last().filter(|call| call.name == "computer_use")?;
        // Anything else came back with something it still has to read.
        let only_acts = |call: &ToolCall| {
            let args: Value = serde_json::from_str(&call.arguments).unwrap_or_default();
            ["computer_use", "open_url"].contains(&call.name.as_str())
                && !regent_tools::is_read_only(&call.name, &args)
                && args["question"].is_null()
        };
        if !calls.iter().all(only_acts) {
            return None;
        }
        let mut results = self.transcript.messages().iter().rev();
        let result = results.find(|m| m.tool_call_id.as_deref() == Some(&last.id))?;
        let result = serde_json::from_str::<Value>(result.content.as_deref()?).ok()?;
        say(last).filter(|_| result[DONE] == true)
    }

    /// Ends the turn on `spoken`: streamed like any reply (so a call speaks
    /// it), then kept as the turn's last message.
    pub(super) async fn finish_spoken(
        &mut self,
        assistant: &ChatMessage,
        spoken: String,
    ) -> Result<String, RegentError> {
        let before = assistant
            .content
            .as_deref()
            .map(str::trim)
            .filter(|c| !c.is_empty());
        // A walkthrough's words were said step by step.
        if let Some(sink) = &self.delta_sink
            && !walkthrough(&assistant.tool_calls)
        {
            sink(&if before.is_some() {
                format!(" {spoken}")
            } else {
                spoken.clone()
            });
        }
        let reply = ChatMessage::assistant(Some(spoken.clone()), vec![]);
        self.transcript.push(reply.clone())?;
        self.persist(reply, None, Some("stop".to_owned())).await?;
        Ok(before.map_or_else(|| spoken.clone(), |b| format!("{b} {spoken}")))
    }
}
