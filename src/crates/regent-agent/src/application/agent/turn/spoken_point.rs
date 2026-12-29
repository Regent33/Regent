//! Butler and Regent anywhere answer "where is…" with `point_at`, and each
//! call carries `say`: the sentence to speak as its mark appears. When every
//! call in a reply is a point that landed and says something, those words are
//! the answer and the turn ends there, with no second model call (4-21 s on
//! the call model, measured 2026-10-18) to say what the first already knew.
//! `show_media` answers "show me…" the same way, `open_url` and `play` "open…",
//! and the last action of `computer_use` "click…", once it is known to have
//! worked.

use super::super::Agent;
use super::goes_on::{about_the_rest, asked_for_more, opens};
use super::output_check::{GO_ON, NOT_YET, RetryState};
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

pub(super) fn say(call: &ToolCall) -> Option<String> {
    let args = serde_json::from_str::<Value>(&call.arguments).ok()?;
    // With several steps, some models write it on the last one.
    let last = args["then"].as_array().and_then(|then| then.last());
    let last = last.and_then(|step| match step["action"] == "say" {
        true => step.get("say").or(step.get("text")),
        false => step.get("say"),
    });
    words(args.get("say").or(last)?)
}

fn words(said: &Value) -> Option<String> {
    let said = said.as_str()?.trim();
    (!said.is_empty()).then(|| said.to_owned())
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

    /// Whether the job goes on after this step, whatever was said with it. "I'll
    /// draw a simple house in Paint now" came with nothing but Paint's opening,
    /// and the turn ended on it, twice in a row (2026-12-27).
    pub(super) fn only_began(&self, assistant: &ChatMessage, spoken: &str) -> bool {
        about_the_rest(assistant, spoken)
            || (assistant.tool_calls.iter().all(opens) && self.asked().is_some_and(asked_for_more))
    }

    /// What a call says while it works on (`meanwhile`): now, before the work,
    /// so nobody waits in silence. Once a turn.
    pub(super) fn say_meanwhile(&self, assistant: &ChatMessage, retry: &mut RetryState) {
        let Some(sink) = &self.delta_sink else { return };
        for call in assistant
            .tool_calls
            .iter()
            .filter(|c| c.name == "computer_use")
        {
            let args: Value = serde_json::from_str(&call.arguments).unwrap_or_default();
            if let Some(said) = words(&args["meanwhile"])
                && !std::mem::replace(&mut retry.said_ahead, true)
            {
                sink(&format!("{said} "));
            }
        }
    }

    /// What this turn was asked, without what the App adds about the screen
    /// behind an empty line.
    fn asked(&self) -> Option<&str> {
        let mut messages = self.transcript.messages().iter().rev();
        let asked = messages.find(|m| m.role == Role::User)?;
        asked.content.as_deref()?.split("\n\n").next()
    }

    /// The turn goes on. Words about what comes next are said now, once a turn;
    /// others were about something that isn't done yet, and are not.
    pub(super) fn say_ahead(&self, assistant: &ChatMessage, spoken: &str, retry: &mut RetryState) {
        if !about_the_rest(assistant, spoken) {
            retry.go_on = Some(NOT_YET);
            return;
        }
        retry.go_on = Some(GO_ON);
        if !std::mem::replace(&mut retry.said_ahead, true)
            && let Some(sink) = &self.delta_sink
        {
            sink(&format!("{spoken} "));
        }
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
