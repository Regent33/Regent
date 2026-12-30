//! One line of a Codex chat (`~/.codex/sessions/…/rollout-….jsonl`).

use super::draft::{Draft, Who};
use super::injected::own_words;
use super::steps::step;
use serde_json::Value;

/// Whether the line made sense.
pub(super) fn line(draft: &mut Draft, raw: &[u8]) -> bool {
    let Ok(line) = serde_json::from_slice::<Value>(raw) else {
        return false;
    };
    draft.at(line["timestamp"].as_str());
    let payload = &line["payload"];
    match line["type"].as_str() {
        // A copy of a chat repeats the head of the first one: only the file's
        // own, the first, counts.
        Some("session_meta") => {
            if draft.cwd.is_none() {
                draft.cwd = payload["cwd"].as_str().map(str::to_owned);
                draft.helper = !payload["source"]["subagent"].is_null();
            }
        }
        Some("event_msg") => match payload["type"].as_str() {
            Some("user_message") => {
                let words = payload["message"].as_str().unwrap_or_default();
                draft.say(Who::Typed, own_words(words));
            }
            Some("thread_name_updated") => {
                draft.named = payload["thread_name"].as_str().map(str::to_owned);
            }
            _ => {}
        },
        Some("response_item") => item(draft, payload),
        // The first versions wrote the items down without a wrapper.
        Some("message" | "function_call" | "local_shell_call") => item(draft, &line),
        _ => {}
    }
    line.is_object()
}

fn item(draft: &mut Draft, item: &Value) {
    let name = item["name"].as_str().unwrap_or_default();
    match item["type"].as_str() {
        Some("message") => {
            let words = words(&item["content"]);
            match item["role"].as_str() {
                Some("user") => {
                    let own: Vec<String> = words.iter().map(|w| own_words(w)).collect();
                    let own: Vec<String> = own.into_iter().filter(|w| !w.is_empty()).collect();
                    draft.say(Who::Person, own.join("\n\n"));
                }
                Some("assistant") => draft.say(Who::Assistant, words.join("\n\n")),
                // The developer's and the system's are not part of the chat.
                _ => {}
            }
        }
        Some("function_call") => {
            let input = item["arguments"].as_str().unwrap_or_default();
            let input = serde_json::from_str(input).unwrap_or(Value::Null);
            draft.say(Who::Step, step(name, &input));
        }
        Some("custom_tool_call") => draft.say(Who::Step, step(name, &item["input"])),
        Some("local_shell_call") => draft.say(Who::Step, step("shell", &item["action"])),
        Some("web_search_call") => draft.say(Who::Step, step("web search", &item["action"])),
        // Reasoning and what the tools returned stay where they are.
        _ => {}
    }
}

fn words(content: &Value) -> Vec<&str> {
    let blocks = content.as_array().into_iter().flatten();
    blocks
        .filter_map(|block| match block["type"].as_str() {
            Some("input_text" | "output_text" | "text") => block["text"].as_str(),
            Some("input_image") => Some("[picture]"),
            _ => None,
        })
        .collect()
}
