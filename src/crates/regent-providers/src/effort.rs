//! User-selected reasoning effort, and turning thinking off. Default leaves the
//! provider payload unchanged. What each model takes is written down here: a
//! provider answers a level it doesn't know with an error.
use crate::domain::thinking::WithoutThinking;
use crate::infra::{openai_compat::openrouter_discovery_base, unthinking};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Effort {
    #[default]
    Default,
    Low,
    Medium,
    High,
    XHigh,
    Max,
    /// `Max` for the model. On top of that a chat plans, splits the work and
    /// checks it (`regent-agent`).
    Ultra,
    /// Thinking is turned off (`model.thinking`). Not a level to pick.
    #[serde(skip_deserializing)]
    Off,
}

pub(crate) const OPENROUTER: [&str; 2] = ["https://openrouter.ai/api", "https://openrouter.ai"];
pub(crate) const OPENAI: &str = "https://api.openai.com";
const NVIDIA: &str = "https://integrate.api.nvidia.com";
const NVIDIA_GLM: &str = "z-ai/glm-5.3-flash";

pub(crate) fn host(base: &str) -> &str {
    base.trim_end_matches('/').trim_end_matches("/v1")
}

/// The OpenAI models that have an effort setting on this endpoint.
fn openai_takes_effort(model: &str) -> bool {
    ["gpt-5", "gpt-6", "o3", "o4-mini"]
        .iter()
        .any(|prefix| model.starts_with(prefix))
        && !model.contains("chat")
        && !model.contains("-pro")
}

/// The highest level OpenAI's own endpoint takes: `xhigh` came with GPT-5.2
/// and Codex Max, `max` with GPT-5.6 (checked against the live catalog,
/// 2026-12-22).
fn openai_top(model: &str) -> Effort {
    let minor = model.strip_prefix("gpt-5.").and_then(|rest| {
        rest.split(|c: char| !c.is_ascii_digit())
            .next()?
            .parse::<u32>()
            .ok()
    });
    if model.starts_with("gpt-6") || minor.is_some_and(|n| n >= 6) {
        Effort::Max
    } else if model.contains("codex-max") || minor.is_some_and(|n| n >= 2) {
        Effort::XHigh
    } else {
        Effort::High
    }
}

/// The lowest level OpenAI's own endpoint takes: `none` stops the thinking
/// (checked against the live catalog, 2026-12-23).
fn openai_least(model: &str) -> &'static str {
    let any = |names: &[&str]| names.iter().any(|name| model.starts_with(name));
    let codex = model.contains("codex");
    if any(&["gpt-5.3-codex", "gpt-5.4", "gpt-5.5", "gpt-5.6"])
        || any(&["gpt-6-luna", "gpt-6-sol", "gpt-6.1-terra"])
        || (any(&["gpt-5.1", "gpt-5.2"]) && !codex)
    {
        "none"
    } else if model == "gpt-5" || (model.starts_with("gpt-5-") && !codex) {
        "minimal"
    } else {
        "low"
    }
}

/// What keeps a model behind `base` from thinking: how far that goes, and the
/// level to send. No level: there is nothing to turn off, or no known way to.
pub(crate) fn without_thinking(base: &str, model: &str) -> (WithoutThinking, Option<&'static str>) {
    let level = match host(base) {
        host if OPENROUTER.contains(&host) => {
            match unthinking::least(&openrouter_discovery_base(base), model) {
                Some(Some(level)) => level,
                Some(None) => return (WithoutThinking::Stops, None),
                None => return (WithoutThinking::Unknown, Some("low")),
            }
        }
        OPENAI if openai_takes_effort(model) => openai_least(model),
        NVIDIA if model == NVIDIA_GLM => "low",
        _ => return (WithoutThinking::Unknown, None),
    };
    let does = match level {
        "none" => WithoutThinking::Stops,
        _ => WithoutThinking::Least,
    };
    (does, Some(level))
}

/// Anthropic's models that think unless told not to.
pub(crate) fn anthropic_thinks(model: &str) -> bool {
    let families = ["opus-5", "sonnet-5", "haiku-5", "fable-5", "mythos-5"];
    let name = model.strip_prefix("claude-").unwrap_or_default();
    families.iter().any(|family| name.starts_with(family))
}

/// The same for Anthropic's own API, as the fields to send. Only these three
/// take `disabled`, and Sonnet 5.5 has a form of its own; the other 5 models
/// always think. The 4 models don't think unless asked, and nothing here asks.
pub(crate) fn anthropic_without_thinking(model: &str) -> (WithoutThinking, Option<Value>) {
    // The model itself, or a dated copy of it: `claude-opus-5-5` isn't Opus 5.
    let is = |name: &str| {
        let rest = model.strip_prefix(name);
        rest.is_some_and(|rest| rest.is_empty() || rest.starts_with("-20"))
    };
    if is("claude-opus-5") || is("claude-sonnet-5") || is("claude-haiku-5-5") {
        let off = json!({"thinking": {"type": "disabled"}});
        (WithoutThinking::Stops, Some(off))
    } else if is("claude-sonnet-5-5") {
        let off = json!({"thinking": {"type": "between_tools"}});
        (WithoutThinking::Stops, Some(off))
    } else if anthropic_thinks(model) {
        let least = json!({"output_config": {"effort": "low"}});
        (WithoutThinking::Least, Some(least))
    } else if model.starts_with("claude-") {
        (WithoutThinking::Stops, None)
    } else {
        (WithoutThinking::Unknown, None)
    }
}

impl Effort {
    /// The setting with thinking turned off when `thinking` is false. The
    /// saved level isn't touched, so it is back when thinking is.
    #[must_use]
    pub fn when(self, thinking: bool) -> Self {
        if thinking { self } else { Self::Off }
    }

    /// The level a model is asked for: Ultra is its highest.
    fn on_the_wire(self) -> Self {
        if self == Self::Ultra { Self::Max } else { self }
    }

    /// The level itself, or the model's `top` one where it has nothing as
    /// high: a provider answers a level it doesn't know with an error, not a
    /// guess. (OpenRouter takes them all and picks the nearest itself.)
    fn within(self, top: Self) -> Self {
        let rank = |level: Self| level as u8;
        if rank(self) > rank(top) { top } else { self }
    }

    pub(crate) fn apply(self, base: &str, model: &str, body: &mut Value) {
        let level = self.on_the_wire();
        if level == Self::Default {
            return;
        }
        let sent = match host(base) {
            _ if level == Self::Off => {
                let Some(least) = without_thinking(base, model).1 else {
                    return;
                };
                json!(least)
            }
            host if OPENROUTER.contains(&host) => json!(level),
            OPENAI if openai_takes_effort(model) => json!(level.within(openai_top(model))),
            // This endpoint only accepts low, high and max. Stay at or under
            // what was asked for.
            NVIDIA if model == NVIDIA_GLM => json!(match level {
                Self::Max => "max",
                Self::High | Self::XHigh => "high",
                _ => "low",
            }),
            _ => return,
        };
        if OPENROUTER.contains(&host(base)) {
            body["reasoning"] = json!({"effort": sent});
        } else {
            body["reasoning_effort"] = sent;
        }
    }

    /// The level for one of OpenAI's own models, where it has levels.
    pub(crate) fn on_openai(self, model: &str) -> Option<Value> {
        let mut body = json!({});
        self.apply(OPENAI, model, &mut body);
        body.get_mut("reasoning_effort").map(Value::take)
    }

    pub(crate) fn anthropic(self, model: &str, body: &mut Value) {
        if self == Self::Off {
            if let (_, Some(Value::Object(off))) = anthropic_without_thinking(model)
                && let Some(body) = body.as_object_mut()
            {
                body.extend(off);
            }
            return;
        }
        let asked = self.on_the_wire();
        let any = |names: &[&str]| names.iter().any(|name| model.starts_with(name));
        // `max` arrived with the 4.6 models, `xhigh` with Opus 4.7.
        let all = any(&[
            "claude-opus-4-7",
            "claude-opus-4-8",
            "claude-opus-5",
            "claude-sonnet-5",
            "claude-haiku-5",
            "claude-fable-5",
            "claude-mythos-5",
        ]);
        let level = if all {
            asked
        } else if any(&["claude-opus-4-6", "claude-sonnet-4-6"]) {
            match asked {
                Self::XHigh => Self::High,
                other => other,
            }
        } else if any(&["claude-opus-4-5"]) {
            asked.within(Self::High)
        } else {
            return;
        };
        if level != Self::Default {
            body["output_config"] = json!({"effort": level});
        }
    }
}

#[cfg(test)]
#[path = "tests/effort.rs"]
mod tests;
