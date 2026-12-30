//! A request in the Responses format, kept to what a ChatGPT plan takes: no
//! `system` items, no answer length, no temperature, and tools in a namespace.
//! <https://developers.openai.com/siwc/token-sharing-open-source/models-and-inference>

use super::thoughts;
use crate::domain::entities::{ChatRequest, THIS_CHAT};
use crate::effort::Effort;
use crate::infra::adapters::{NOT_THEIR_WORDS, behind_its_look, replayed_arguments};
use regent_kernel::{ChatMessage, Picture, Role, ToolDefinition};
use serde_json::{Value, json};
use std::collections::HashMap;

const NAMESPACE: &str = "regent";

/// A place up to which OpenAI keeps the text ready for the next request.
pub(super) const CUT: &str = "prompt_cache_breakpoint";
/// The lane a request goes on (see `lanes`), in the text and in a header. The
/// header is what a plan's requests follow; the key alone changed nothing.
pub(super) const CHAT: &str = "prompt_cache_key";
pub(super) const SAME_COMPUTER: &str = "session-id";
/// Asks why a step had to be read anew, compared with the one before. It costs
/// nothing and changes nothing.
/// <https://developers.openai.com/api/docs/guides/prompt-caching/diagnostics>
pub(super) const COMPARE: &str = "prompt_cache_options";
/// Tools that a chat got later, where it got them.
pub(super) const LATER: &str = "additional_tools";

pub(super) fn body(model: &str, request: &ChatRequest) -> Value {
    let mut input = Vec::with_capacity(request.messages.len() + 1);
    instruct(&request.system, &mut input);
    let came = arrivals(request);
    let mut waiting = Vec::new();
    for (at, message) in request.messages.iter().enumerate() {
        // All of it, that of earlier questions too: OpenAI leaves out what a
        // model doesn't use. Left out here, all behind it was read anew.
        // <https://developers.openai.com/api/docs/guides/reasoning>
        input.extend(thoughts::unpack(message, model));
        say(message, &mut input);
        let with_this = |t: &&ToolDefinition| came.get(t.name.as_str()) == Some(&at);
        waiting.extend(request.tools.iter().filter(with_this).map(function));
        // Behind the last of several results that belong together.
        let more = request.messages.get(at + 1);
        if !waiting.is_empty() && more.is_none_or(|next| next.role != Role::Tool) {
            let tools = namespace(std::mem::take(&mut waiting));
            input.push(json!({"type": LATER, "role": "developer", "tools": tools}));
        }
    }
    if let Some(picture) = &request.picture {
        show(&mut input, picture);
    }
    let mut body = json!({"model": model, "input": input, "store": false, "stream": true});
    let from_the_start = |t: &&ToolDefinition| !came.contains_key(t.name.as_str());
    let tools: Vec<Value> = (request.tools.iter().filter(from_the_start))
        .map(function)
        .collect();
    if !tools.is_empty() {
        body["tools"] = namespace(tools);
    }
    if let Some(level) = request.effort.on_openai(model) {
        body["reasoning"]["effort"] = level;
    }
    if request.on_thinking.is_some() {
        body["reasoning"]["summary"] = json!("auto");
    }
    body
}

/// The instructions, as the first items and not as `instructions`: those are
/// never kept ready. First what every chat has, with a cut behind it, so that a
/// new chat pays a twentieth for it; then what is this chat's.
fn instruct(system: &str, input: &mut Vec<Value>) {
    let (always, now) = system.split_at(system.find(THIS_CHAT).unwrap_or(0));
    if !always.is_empty() {
        input.push(json!({"role": "developer", "content": [
            {"type": "input_text", "text": always, CUT: {"mode": "explicit"}}]}));
    }
    if !now.is_empty() {
        input.push(json!({"role": "developer", "content": now.trim_start()}));
    }
}

/// Which tools `load_tools` brought in, and with which message. They stay
/// there: one more tool among the first ones, and OpenAI reads the whole chat
/// anew at the full price (measured 2026-12-28: a quarter was kept ready
/// where another agent had nine tenths).
/// <https://developers.openai.com/api/docs/guides/tools-tool-search>
fn arrivals(request: &ChatRequest) -> HashMap<&str, usize> {
    let mut came = HashMap::new();
    for (at, message) in request.messages.iter().enumerate() {
        if message.tool_name.as_deref() != Some("load_tools") {
            continue;
        }
        let said = message.content.as_deref().unwrap_or_default();
        let result: Value = serde_json::from_str(said).unwrap_or_default();
        for loaded in result["loaded"].as_array().into_iter().flatten() {
            let known = |t: &&ToolDefinition| loaded["name"] == t.name.as_str();
            if let Some(tool) = request.tools.iter().find(known) {
                came.entry(tool.name.as_str()).or_insert(at);
            }
        }
    }
    came
}

fn function(t: &ToolDefinition) -> Value {
    json!({"type": "function", "name": t.name, "description": t.description,
           "parameters": t.parameters, "strict": false})
}

fn namespace(tools: Vec<Value>) -> Value {
    json!([{"type": "namespace", "name": NAMESPACE,
        "description": "What Regent can do on this computer and online.", "tools": tools}])
}

/// The request without cuts, for a model that doesn't know them.
pub(super) fn without_cuts(body: &mut Value) -> bool {
    let items = body["input"].as_array_mut().into_iter().flatten();
    let blocks = items.filter_map(|item| item.get_mut("content")?.as_array_mut());
    let cut = |block: &mut Value| block.as_object_mut()?.remove(CUT);
    blocks.flatten().filter_map(cut).count() > 0
}

/// The request with every tool among the first ones.
pub(super) fn all_at_the_start(body: &mut Value) -> bool {
    let mut later = Vec::new();
    if let Some(items) = body["input"].as_array_mut() {
        items.retain_mut(|item| {
            let is_later = item["type"] == LATER;
            if is_later && let Some(tools) = item["tools"][0]["tools"].as_array_mut() {
                later.append(tools);
            }
            !is_later
        });
    }
    let any = !later.is_empty();
    match body["tools"][0]["tools"].as_array_mut() {
        Some(tools) => tools.append(&mut later),
        None if any => body["tools"] = namespace(later),
        None => {}
    }
    any
}

/// One question about one picture. Asked not to think, it answers sooner.
pub(super) fn look(model: &str, question: &str, data_url: &str, think: bool) -> Value {
    let content = json!([{"type": "input_text", "text": question},
                         {"type": "input_image", "image_url": data_url}]);
    let mut body = json!({"model": model, "store": false, "stream": true,
                          "input": [{"role": "user", "content": content}]});
    let effort = if think { Effort::Low } else { Effort::Off };
    if let Some(level) = effort.on_openai(model) {
        body["reasoning"] = json!({"effort": level});
    }
    body
}

fn say(message: &ChatMessage, input: &mut Vec<Value>) {
    let text = message.content.as_deref().unwrap_or_default();
    match message.role {
        Role::User => input.push(json!({"role": "user", "content": text})),
        Role::Assistant => {
            if !text.is_empty() {
                input.push(json!({"role": "assistant", "content": text}));
            }
            input.extend(message.tool_calls.iter().map(|call| {
                json!({"type": "function_call", "name": call.name, "namespace": NAMESPACE,
                       "call_id": call.id, "arguments": replayed_arguments(call)})
            }));
        }
        Role::Tool => input.push(json!({"type": "function_call_output",
            "call_id": message.tool_call_id, "output": text})),
    }
}

/// The user's last message becomes text and the picture.
fn show(input: &mut Vec<Value>, picture: &Picture) {
    let url = format!("data:{};base64,{}", picture.mime, picture.base64);
    let result = ("type", "function_call_output");
    if let Some(at) = behind_its_look(input, picture, result, "call_id") {
        let content = json!([
            {"type": "input_text", "text": NOT_THEIR_WORDS},
            {"type": "input_image", "image_url": url},
        ]);
        input.insert(at, json!({"role": "user", "content": content}));
        return;
    }
    if let Some(user) = input.iter_mut().rfind(|item| item["role"] == "user") {
        user["content"] = json!([
            {"type": "input_text", "text": user["content"]},
            {"type": "input_text", "text": NOT_THEIR_WORDS},
            {"type": "input_image", "image_url": url},
        ]);
    }
}
