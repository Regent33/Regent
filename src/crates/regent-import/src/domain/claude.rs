//! One line of a Claude Code chat (`~/.claude/projects/<folder>/<id>.jsonl`).

use super::draft::{Draft, Who};
use super::injected::own_words;
use super::steps::step;
use serde::Deserialize;
use serde_json::Value;

/// The fields that matter. Each may be anything: the format isn't ours, and one
/// odd field must not cost the line. What a tool returned is never even kept.
#[derive(Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
struct Line {
    #[serde(rename = "type")]
    kind: Value,
    timestamp: Value,
    cwd: Value,
    message: Value,
    attachment: Value,
    is_sidechain: Value,
    is_meta: Value,
    is_compact_summary: Value,
    is_visible_in_transcript_only: Value,
    is_api_error_message: Value,
    origin: Value,
    summary: Value,
    custom_title: Value,
    ai_title: Value,
}

impl Line {
    /// Written by the tool: a helper's words, a summary, an error.
    fn by_the_tool(&self) -> bool {
        let marks = [
            &self.is_sidechain,
            &self.is_meta,
            &self.is_compact_summary,
            &self.is_visible_in_transcript_only,
            &self.is_api_error_message,
        ];
        marks.contains(&&Value::Bool(true))
            || self.message["model"] == "<synthetic>"
            || self.origin["kind"].as_str().is_some_and(|k| k != "human")
    }
}

/// Whether the line made sense.
pub(super) fn line(draft: &mut Draft, raw: &[u8]) -> bool {
    let Ok(line) = serde_json::from_slice::<Line>(raw) else {
        return false;
    };
    let kind = line.kind.as_str().unwrap_or_default();
    match kind {
        "summary" => name(&mut draft.guessed, &line.summary),
        "ai-title" => name(&mut draft.guessed, &line.ai_title),
        "custom-title" => name(&mut draft.named, &line.custom_title),
        "user" | "assistant" | "attachment" if !line.by_the_tool() => {
            draft.at(line.timestamp.as_str());
            if draft.cwd.is_none() {
                draft.cwd = line.cwd.as_str().map(str::to_owned);
            }
            match kind {
                "user" => draft.say(Who::Person, person(&line.message["content"])),
                "assistant" => assistant(draft, &line.message["content"]),
                _ => queued(draft, &line.attachment),
            }
        }
        _ => {}
    }
    !kind.is_empty()
}

/// The newest name counts.
fn name(to: &mut Option<String>, value: &Value) {
    if let Some(text) = value.as_str().filter(|t| !t.trim().is_empty()) {
        *to = Some(text.to_owned());
    }
}

/// Typed while the assistant was still working.
fn queued(draft: &mut Draft, attachment: &Value) {
    let by_hand = attachment["commandMode"]
        .as_str()
        .is_none_or(|mode| mode == "prompt");
    if attachment["type"] == "queued_command" && by_hand {
        draft.say(Who::Person, person(&attachment["prompt"]));
    }
}

fn person(content: &Value) -> String {
    let text = |block: &Value| match block["type"].as_str() {
        Some("text") => own_words(block["text"].as_str().unwrap_or_default()),
        Some("image") => "[picture]".to_owned(),
        Some("document") => "[document]".to_owned(),
        // What a tool returned comes back under the person's name.
        _ => String::new(),
    };
    match content {
        Value::String(words) => own_words(words),
        Value::Array(blocks) => {
            let parts: Vec<String> = blocks.iter().map(text).filter(|t| !t.is_empty()).collect();
            parts.join("\n\n")
        }
        _ => String::new(),
    }
}

fn assistant(draft: &mut Draft, content: &Value) {
    if let Some(words) = content.as_str() {
        return draft.say(Who::Assistant, words.to_owned());
    }
    for block in content.as_array().into_iter().flatten() {
        match block["type"].as_str() {
            Some("text") => {
                let words = block["text"].as_str().unwrap_or_default();
                draft.say(Who::Assistant, words.to_owned());
            }
            Some("tool_use" | "server_tool_use") => {
                let name = block["name"].as_str().unwrap_or_default();
                draft.say(Who::Step, step(name, &block["input"]));
            }
            // Thinking stays where it is.
            _ => {}
        }
    }
}
