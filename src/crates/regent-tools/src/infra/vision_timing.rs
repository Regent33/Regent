//! What one picture request took, for the log. A call stops waiting after six
//! seconds, and the request then vanished without a line: reads timed out for
//! two days and nothing said which model was slow, or at what (2026-12-23).

use serde_json::Value;
use std::time::Instant;

/// Written when it goes: after an answer, after an error, or half-way, when
/// nobody waits for the answer any more. Numbers and names only, never the
/// question, the answer or the provider's own words.
pub(super) struct Timed<'a> {
    model: &'a str,
    picture_kb: usize,
    asked: Instant,
    /// When the first of the answer came back.
    first_ms: Option<u64>,
    tokens: [Option<u64>; 3],
    outcome: String,
}

impl<'a> Timed<'a> {
    pub(super) fn new(model: &'a str, data_url: &str) -> Self {
        Self {
            model,
            picture_kb: data_url.len() / 4 * 3 / 1024,
            asked: Instant::now(),
            first_ms: None,
            tokens: [None; 3],
            outcome: "cut off".into(),
        }
    }

    fn ms(&self) -> u64 {
        u64::try_from(self.asked.elapsed().as_millis()).unwrap_or(u64::MAX)
    }

    pub(super) fn first(&mut self) {
        self.first_ms = Some(self.ms());
    }

    pub(super) fn used(&mut self, usage: &Value) {
        self.tokens = [
            usage["prompt_tokens"].as_u64(),
            usage["completion_tokens"].as_u64(),
            usage["completion_tokens_details"]["reasoning_tokens"].as_u64(),
        ];
    }

    /// `HTTP 402`, not the message after it.
    pub(super) fn ended(&mut self, answer: &Result<String, String>) {
        self.outcome = match answer {
            Ok(_) => "answered".into(),
            Err(error) => error.split(':').next().unwrap_or_default().into(),
        };
    }
}

impl Drop for Timed<'_> {
    fn drop(&mut self) {
        let [tokens_in, tokens_out, thinking] = self.tokens;
        tracing::info!(
            model = self.model,
            outcome = %self.outcome,
            picture_kb = self.picture_kb,
            first_ms = self.first_ms,
            total_ms = self.ms(),
            tokens_in,
            tokens_out,
            thinking,
            "picture request"
        );
    }
}

#[test]
fn an_error_is_logged_by_its_kind_not_by_the_providers_words() {
    let mut timed = Timed::new("m", "data:image/jpeg;base64,");
    assert_eq!(timed.outcome, "cut off", "until something came back");
    timed.ended(&Err("HTTP 402: add credit at example.com".into()));
    assert_eq!(timed.outcome, "HTTP 402");
    timed.ended(&Ok("their bank balance".into()));
    assert_eq!(timed.outcome, "answered");
}
