//! An answer's first tool call, heard while the model still writes it. A plan
//! of ten steps takes seconds to write, and the first needs none of the rest.

use serde_json::Value;
use std::fmt;
use std::sync::{Arc, Mutex, PoisonError};

type Hear = dyn Fn(&str, &str) + Send + Sync;

/// Hears the name of the call and each new piece of its arguments.
#[derive(Clone)]
pub struct CallSink {
    hear: Arc<Hear>,
    /// Which part of the answer the call is, and its name.
    first: Arc<Mutex<Option<(u64, String)>>>,
}

impl fmt::Debug for CallSink {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CallSink")
    }
}

impl CallSink {
    pub fn new(hear: impl Fn(&str, &str) + Send + Sync + 'static) -> Self {
        Self {
            hear: Arc::new(hear),
            first: Arc::default(),
        }
    }

    /// The same listener, with `before` told first each time.
    #[must_use]
    pub(crate) fn after(&self, before: impl Fn() + Send + Sync + 'static) -> Self {
        let hear = Arc::clone(&self.hear);
        Self::new(move |name, piece| {
            before();
            hear(name, piece);
        })
    }

    /// One event of a stream, as OpenAI (both formats) or Anthropic sends it.
    pub fn event(&self, event: &Value) {
        let Some((slot, name, piece)) = piece(event) else {
            return;
        };
        let mut first = self.first.lock().unwrap_or_else(PoisonError::into_inner);
        if first.is_none() {
            *first = name.map(|name| (slot, name.to_owned()));
        }
        let Some((_, name)) = first.as_ref().filter(|(own, _)| *own == slot) else {
            return;
        };
        if !piece.is_empty() {
            let name = name.clone();
            drop(first);
            (self.hear)(&name, piece);
        }
    }
}

/// Which call this event is about, its name when it begins, and what was added.
fn piece(event: &Value) -> Option<(u64, Option<&str>, &str)> {
    let text = |at: &str| event.pointer(at).and_then(Value::as_str);
    let number = |at: &str| event.pointer(at).and_then(Value::as_u64).unwrap_or(0);
    match text("/type") {
        Some("response.output_item.added") if text("/item/type") == Some("function_call") => {
            Some((number("/output_index"), text("/item/name"), ""))
        }
        Some("response.function_call_arguments.delta") => {
            Some((number("/output_index"), None, text("/delta")?))
        }
        Some("content_block_start") if text("/content_block/type") == Some("tool_use") => {
            Some((number("/index"), text("/content_block/name"), ""))
        }
        Some("content_block_delta") => Some((number("/index"), None, text("/delta/partial_json")?)),
        Some(_) => None,
        None => {
            let call = "/choices/0/delta/tool_calls/0";
            event.pointer(call)?;
            let of = |part: &str| text(&format!("{call}{part}"));
            let name = of("/function/name").filter(|name| !name.is_empty());
            let piece = of("/function/arguments").unwrap_or_default();
            // Some hosts give every call the number 0: a new name is a new one.
            Some((number(&format!("{call}/index")), name, piece))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn heard(events: &[Value]) -> String {
        let all = Arc::new(Mutex::new(String::new()));
        let to = Arc::clone(&all);
        let sink = CallSink::new(move |name, piece| {
            to.lock().unwrap().push_str(&format!("{name}:{piece} "));
        });
        events.iter().for_each(|event| sink.event(event));
        all.lock().unwrap().clone()
    }

    #[test]
    fn the_first_call_is_heard_from_every_kind_of_provider() {
        let args = |slot: u64, piece: &str| json!({"type": "response.function_call_arguments.delta", "output_index": slot, "delta": piece});
        let begins = |slot: u64, name: &str| json!({"type": "response.output_item.added", "output_index": slot, "item": {"type": "function_call", "name": name}});
        let word =
            json!({"type": "response.output_text.delta", "output_index": 0, "delta": "On it."});
        let responses = [
            word,
            begins(1, "play"),
            args(1, "{\"a"),
            args(1, "\":1}"),
            begins(2, "open"),
            args(2, "{}"),
        ];
        assert_eq!(heard(&responses), "play:{\"a play:\":1} ");

        let chat = |function: Value| json!({"choices": [{"delta": {"tool_calls": [{"index": 0, "function": function}]}}]});
        let chat = [
            json!({"choices": [{"delta": {"content": "Hi"}}]}),
            chat(json!({"name": "play", "arguments": ""})),
            chat(json!({"arguments": "{}"})),
        ];
        assert_eq!(heard(&chat), "play:{} ");

        let anthropic = [
            json!({"type": "content_block_start", "index": 1, "content_block": {"type": "tool_use", "name": "play"}}),
            json!({"type": "content_block_delta", "index": 1, "delta": {"type": "input_json_delta", "partial_json": "{}"}}),
            json!({"type": "content_block_delta", "index": 0, "delta": {"type": "text_delta", "text": "x"}}),
        ];
        assert_eq!(heard(&anthropic), "play:{} ");
    }
}
