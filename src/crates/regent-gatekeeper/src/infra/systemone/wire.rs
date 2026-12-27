//! System One wire format — pure build and parse, shared by both backends.
//!
//! Request: `{model, state, questions}`. Response: `{model, answers, usage}`,
//! where each answer is tagged by `type` (TypeSafe API reference, read
//! 2026-09-25). OpenRouter's extra fields (`id`, `provider`, `usage.cost`) are
//! read when present and never required.
//!
//! The parser trusts nothing: an answer that is missing, of the wrong type, out
//! of range, or naming an option that wasn't offered rejects the WHOLE response
//! — a partial or malformed answer is a fallback, never a guess.

use crate::domain::entities::answer::Answer;
use crate::domain::entities::question::{Question, QuestionSet};
use crate::domain::entities::safe_state::SafeState;
use serde::Deserialize;
use serde_json::{Value, json};
use std::collections::BTreeMap;

/// Far above any real answer set; a body this size is hostile or broken.
pub const MAX_RESPONSE_BYTES: usize = 256 * 1024;

#[must_use]
pub fn build_request(model: &str, state: &SafeState, questions: &QuestionSet) -> Value {
    json!({
        "model": model,
        "state": state.json(),
        "questions": questions.questions,
    })
}

#[derive(Debug, Clone, PartialEq)]
pub struct WireAnswers {
    pub answers: BTreeMap<String, Answer>,
    /// The model that actually answered (may differ from the one asked for).
    pub model: String,
    pub input_tokens: u32,
    /// `usage.cost` when the route reports it (OpenRouter).
    pub cost_usd: Option<f64>,
}

#[derive(Deserialize)]
struct RawResponse {
    #[serde(default)]
    model: String,
    answers: BTreeMap<String, RawAnswer>,
    #[serde(default)]
    usage: RawUsage,
}

#[derive(Deserialize, Default)]
struct RawUsage {
    #[serde(default)]
    input_tokens: u64,
    #[serde(default)]
    cost: Option<f64>,
}

#[derive(Deserialize)]
#[serde(tag = "type", rename_all = "lowercase")]
enum RawAnswer {
    Choice {
        choice: String,
        probabilities: BTreeMap<String, f64>,
        confidence: f64,
    },
    Score {
        score: f64,
        probabilities: BTreeMap<String, f64>,
        confidence: f64,
    },
    Noul {
        noul: f64,
    },
}

pub fn parse_response(body: &[u8], questions: &QuestionSet) -> Result<WireAnswers, String> {
    if body.len() > MAX_RESPONSE_BYTES {
        return Err(format!("response is {} bytes", body.len()));
    }
    // Kind and position only: serde's message quotes the offending value, and a
    // reply that echoes the request would carry state text into the ledger.
    let raw: RawResponse = serde_json::from_slice(body).map_err(|e| {
        format!(
            "unreadable response ({:?} at line {}, column {})",
            e.classify(),
            e.line(),
            e.column()
        )
    })?;
    let mut answers = BTreeMap::new();
    for (id, question) in &questions.questions {
        let answer = raw
            .answers
            .get(id)
            .ok_or_else(|| format!("no answer for '{id}'"))?;
        answers.insert(id.clone(), check(id, question, answer)?);
    }
    let cost_usd = match raw.usage.cost {
        Some(c) if !(c.is_finite() && c >= 0.0) => return Err("bad usage.cost".to_owned()),
        other => other,
    };
    Ok(WireAnswers {
        answers,
        model: raw.model,
        input_tokens: u32::try_from(raw.usage.input_tokens).unwrap_or(u32::MAX),
        cost_usd,
    })
}

fn check(id: &str, question: &Question, answer: &RawAnswer) -> Result<Answer, String> {
    match (question, answer) {
        (
            Question::Choice { criteria, .. },
            RawAnswer::Choice {
                choice,
                probabilities,
                confidence,
            },
        ) => {
            if !criteria.contains_key(choice) {
                return Err(format!("'{id}' chose an option it was not offered"));
            }
            probs(id, probabilities, |k| criteria.contains_key(k))?;
            unit(id, *confidence)?;
            Ok(Answer::Choice {
                choice: choice.clone(),
                probabilities: probabilities.clone(),
                confidence: *confidence,
            })
        }
        (
            Question::Score { criteria, .. },
            RawAnswer::Score {
                score,
                probabilities,
                confidence,
            },
        ) => {
            let top = (criteria.len() - 1) as f64;
            if !(score.is_finite() && (0.0..=top).contains(score)) {
                return Err(format!("'{id}' score {score} is outside 0..={top}"));
            }
            let level = |k: &str| k.parse::<usize>().is_ok_and(|i| i < criteria.len());
            probs(id, probabilities, level)?;
            unit(id, *confidence)?;
            Ok(Answer::Score {
                score: *score,
                probabilities: probabilities.clone(),
                confidence: *confidence,
            })
        }
        (Question::Noul { .. }, RawAnswer::Noul { noul }) => {
            unit(id, *noul)?;
            Ok(Answer::Noul { noul: *noul })
        }
        _ => Err(format!("'{id}' answered with the wrong type")),
    }
}

fn unit(id: &str, x: f64) -> Result<(), String> {
    if x.is_finite() && (0.0..=1.0).contains(&x) {
        Ok(())
    } else {
        Err(format!("'{id}' has a value outside 0..=1"))
    }
}

fn probs(
    id: &str,
    probabilities: &BTreeMap<String, f64>,
    known: impl Fn(&str) -> bool,
) -> Result<(), String> {
    for (key, p) in probabilities {
        if !known(key) {
            return Err(format!("'{id}' has a probability for an unknown option"));
        }
        unit(id, *p)?;
    }
    Ok(())
}

#[cfg(test)]
#[path = "tests/wire.rs"]
mod tests;
