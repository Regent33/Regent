//! Puts an answer together from the events it arrives in.

use super::{refusal, thoughts};
use crate::domain::entities::ChatResponse;
use crate::domain::errors::ProviderError;
use crate::infra::adapters::assistant_message;
use or_core::TokenUsage;
use regent_kernel::ToolCall;
use serde_json::Value;

#[derive(Default)]
pub(super) struct Answer {
    text: String,
    thinking: String,
    sealed: Vec<Value>,
    calls: Vec<ToolCall>,
    usage: TokenUsage,
    finish: Option<String>,
    /// Whether the model uses the thinking of earlier questions: `all_turns`, or
    /// only `current_turn`.
    pub(super) context: String,
    /// Its name at OpenAI, for the next step to be compared with.
    pub(super) id: String,
    /// Why it was read anew, such as `tools_changed`, or that OpenAI can't say;
    /// empty when the step before it was found.
    pub(super) anew: String,
}

/// What an event adds that somebody may be waiting for.
#[derive(Debug, PartialEq)]
pub(super) enum Heard {
    Words(String),
    Thought(String),
    Nothing,
}

fn text<'a>(value: &'a Value, at: &str) -> &'a str {
    value.pointer(at).and_then(Value::as_str).unwrap_or("")
}

/// Whether the model has begun to write: a word, or a step to take.
pub(super) fn is_output(event: &Value) -> bool {
    let kind = text(event, "/type");
    kind == "response.output_text.delta" || kind == "response.function_call_arguments.delta"
}

impl Answer {
    pub(super) fn push(&mut self, event: &Value) -> Result<Heard, ProviderError> {
        let delta = text(event, "/delta");
        match text(event, "/type") {
            "response.output_text.delta" | "response.refusal.delta" => {
                self.text.push_str(delta);
                return Ok(Heard::Words(delta.to_owned()));
            }
            "response.reasoning_summary_text.delta" => {
                self.thinking.push_str(delta);
                return Ok(Heard::Thought(delta.to_owned()));
            }
            "response.reasoning_summary_part.added" if !self.thinking.is_empty() => {
                self.thinking.push_str("\n\n");
                return Ok(Heard::Thought("\n\n".to_owned()));
            }
            "response.output_item.done" => return Ok(self.item(&event["item"])),
            "response.completed" => self.done(&event["response"], None),
            "response.incomplete" => {
                let why = text(event, "/response/incomplete_details/reason");
                let why = if why == "max_output_tokens" {
                    "length"
                } else {
                    why
                };
                self.done(&event["response"], Some(why));
            }
            "response.failed" => return Err(refusal::of_event(&event["response"]["error"])),
            "error" if event["error"].is_object() => {
                return Err(refusal::of_event(&event["error"]));
            }
            "error" => return Err(refusal::of_event(event)),
            _ => {}
        }
        Ok(Heard::Nothing)
    }

    fn item(&mut self, item: &Value) -> Heard {
        match text(item, "/type") {
            "reasoning" => self.sealed.push(item.clone()),
            "function_call" => self.calls.push(ToolCall {
                id: text(item, "/call_id").to_owned(),
                name: text(item, "/name").to_owned(),
                arguments: text(item, "/arguments").to_owned(),
            }),
            // Whole at once, when no word of it came before.
            "message" if self.text.is_empty() => {
                let parts = item["content"].as_array().into_iter().flatten();
                self.text = parts.map(|part| text(part, "/text")).collect();
                return Heard::Words(self.text.clone());
            }
            _ => {}
        }
        Heard::Nothing
    }

    fn done(&mut self, response: &Value, why: Option<&str>) {
        let count = |at: &str| {
            let n = response.pointer(at).and_then(Value::as_u64);
            n.and_then(|n| u32::try_from(n).ok())
        };
        self.usage = TokenUsage {
            prompt_tokens: count("/usage/input_tokens").unwrap_or(0),
            completion_tokens: count("/usage/output_tokens").unwrap_or(0),
            total_tokens: count("/usage/total_tokens").unwrap_or(0),
            cache_read_tokens: count("/usage/input_tokens_details/cached_tokens"),
            cache_write_tokens: count("/usage/input_tokens_details/cache_write_tokens"),
            cost_nanos: Some(0),
        };
        self.context = text(response, "/reasoning/context").to_owned();
        self.id = text(response, "/id").to_owned();
        self.anew = match text(response, "/prompt_cache_diagnostics/type") {
            "cache_miss" => text(response, "/prompt_cache_diagnostics/reason"),
            "cache_hit" => "",
            unsure => unsure,
        }
        .to_owned();
        let tools = if self.calls.is_empty() {
            "stop"
        } else {
            "tool_calls"
        };
        self.finish = Some(why.unwrap_or(tools).to_owned());
    }

    /// Without a last event the line was cut: then there is no
    /// `finish_reason`, which is how the rest of Regent tells.
    pub(super) fn finish(self, model: &str) -> ChatResponse {
        let some = |text: String| (!text.is_empty()).then_some(text);
        let mut message = assistant_message(some(self.text), self.calls, some(self.thinking));
        message.thinking_signature = thoughts::pack(model, &self.sealed);
        ChatResponse {
            message,
            usage: self.usage,
            finish_reason: self.finish,
        }
    }
}
