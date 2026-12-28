//! A request in the Responses format, kept to what a ChatGPT plan takes: no
//! `system` items, no answer length, no temperature, and tools in a namespace.
//! <https://developers.openai.com/siwc/token-sharing-open-source/models-and-inference>

use super::thoughts;
use crate::domain::entities::ChatRequest;
use crate::effort::Effort;
use crate::infra::adapters::{NOT_THEIR_WORDS, behind_its_look, replayed_arguments};
use regent_kernel::{ChatMessage, Picture, Role};
use serde_json::{Value, json};

const NAMESPACE: &str = "regent";

pub(super) fn body(model: &str, request: &ChatRequest) -> Value {
    let mut input = Vec::with_capacity(request.messages.len() + 1);
    if !request.system.is_empty() {
        // As the first item, not as `instructions`: those are never cached.
        input.push(json!({"role": "developer", "content": request.system}));
    }
    let is_user = |message: &ChatMessage| message.role == Role::User;
    let asked = request.messages.iter().rposition(is_user).unwrap_or(0);
    for (at, message) in request.messages.iter().enumerate() {
        // The thinking goes back with the tool results of the same turn only.
        if at > asked {
            input.extend(thoughts::unpack(message, model));
        }
        say(message, &mut input);
    }
    if let Some(picture) = &request.picture {
        show(&mut input, picture);
    }
    let mut body = json!({"model": model, "input": input, "store": false, "stream": true});
    if !request.tools.is_empty() {
        let tools: Vec<Value> = request
            .tools
            .iter()
            .map(|t| {
                json!({"type": "function", "name": t.name, "description": t.description,
                       "parameters": t.parameters, "strict": false})
            })
            .collect();
        body["tools"] = json!([{"type": "namespace", "name": NAMESPACE,
            "description": "What Regent can do on this computer and online.", "tools": tools}]);
    }
    if let Some(level) = request.effort.on_openai(model) {
        body["reasoning"]["effort"] = level;
    }
    if request.on_thinking.is_some() {
        body["reasoning"]["summary"] = json!("auto");
    }
    body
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
