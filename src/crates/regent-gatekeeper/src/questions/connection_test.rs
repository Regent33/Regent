//! The owner's "Test connection" and `bench`: a fixed, made-up state and two
//! questions (one Noul, one Choice), so a test proves the whole wire — both
//! answer shapes — without a word of user data.

use crate::domain::entities::question::{Question, QuestionSet};
use crate::domain::entities::safe_state::{SafeState, StateBuilder};

pub const VERSION: &str = "connection_test@1";

/// Canned text only; nothing from the owner's sessions ever lands here.
const SAMPLE: &str = "Hi Regent! What time is it in Manila right now?";

#[must_use]
pub fn state() -> SafeState {
    StateBuilder::new(512)
        .text("sample_message", SAMPLE, 200)
        .build()
        .expect("the canned state fits its cap")
}

#[must_use]
pub fn questions() -> QuestionSet {
    let greeting = Question::Noul {
        instructions: "`sample_message` opens with a greeting".into(),
        criteria: None,
    };
    let tier = Question::Choice {
        instructions: "How much work does `sample_message` ask for?".into(),
        criteria: [
            ("quick", "A short conversational or factual reply"),
            ("main", "Needs tools, files, code, research, or planning"),
            ("unclear", "Cannot tell from `sample_message` alone"),
        ]
        .map(|(k, v)| (k.to_owned(), v.to_owned()))
        .into(),
    };
    QuestionSet {
        version: VERSION,
        questions: [("greeting".to_owned(), greeting), ("tier".to_owned(), tier)].into(),
    }
}

#[cfg(test)]
#[path = "tests/connection_test.rs"]
mod tests;
