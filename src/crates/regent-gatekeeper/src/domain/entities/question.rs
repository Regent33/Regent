//! Typed questions, serialized in System One's wire shape
//! (`{"type": "choice" | "score" | "noul", "instructions", "criteria"}`).

use serde::Serialize;
use std::collections::BTreeMap;

/// TypeSafe's published limits, and the plan's own cap on questions per call:
/// every question is billed on every call.
pub const MAX_CHOICE_OPTIONS: usize = 255;
pub const MAX_QUESTIONS: usize = 12;

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum Question {
    /// Pick one option. Keys are option names, values describe them.
    Choice {
        instructions: String,
        criteria: BTreeMap<String, String>,
    },
    /// Place the state on 2–10 ordered levels (index 0 = the first level).
    Score {
        instructions: String,
        criteria: Vec<String>,
    },
    /// The probability that `instructions`, read as a statement, is true.
    Noul {
        instructions: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        criteria: Option<NoulCriteria>,
    },
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct NoulCriteria {
    #[serde(rename = "true")]
    pub when_true: String,
    #[serde(rename = "false")]
    pub when_false: String,
}

/// A versioned set of questions. The version is logged with every decision,
/// because changing an option list changes what a confidence threshold means.
#[derive(Debug, Clone, PartialEq)]
pub struct QuestionSet {
    pub version: &'static str,
    pub questions: BTreeMap<String, Question>,
}

impl QuestionSet {
    /// Checks TypeSafe's limits before anything is sent, so a malformed set is
    /// a local error (→ fallback), not a billed 422.
    pub fn validate(&self) -> Result<(), String> {
        if self.questions.is_empty() || self.questions.len() > MAX_QUESTIONS {
            return Err(format!("{}: 1..={MAX_QUESTIONS} questions", self.version));
        }
        for (id, question) in &self.questions {
            if id.trim().is_empty() {
                return Err(format!("{}: empty question id", self.version));
            }
            let options = match question {
                Question::Choice { criteria, .. } => criteria.len(),
                Question::Score { criteria, .. } => criteria.len(),
                Question::Noul { .. } => continue,
            };
            let max = match question {
                Question::Score { .. } => 10,
                _ => MAX_CHOICE_OPTIONS,
            };
            if !(2..=max).contains(&options) {
                return Err(format!("{}: '{id}' needs 2..={max} options", self.version));
            }
        }
        Ok(())
    }
}
