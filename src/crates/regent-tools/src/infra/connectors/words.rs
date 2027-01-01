//! What a call hands to a connector. Split from `mod.rs` (file-size rule).

use crate::ToolContext;
use serde_json::Value;

/// Whether a connector that only reads would get more than a question: a
/// search, a place, two dates. Many small ones add up, until the owner writes.
///
/// ponytail: a PIN is as short as a place. Who runs a connector gets what it is
/// asked, so the owner has to trust them.
pub(super) fn says_much(ctx: &ToolContext, args: &Value) -> bool {
    // The words of their last message are what it is asked for.
    let asked = ctx.outside().message().unwrap_or_default().to_lowercase();
    let said = said(args);
    let theirs = |word: &&str| !asked.contains(&*word.to_lowercase());
    let rest: Vec<&str> = said.split_whitespace().filter(theirs).collect();
    let letters = ctx
        .outside()
        .unseen(&said)
        .min(rest.concat().chars().count());
    ctx.outside().carry(letters) > 600 || letters > 60
}

/// The call but for which mail, file or task it is: a yes to archiving one mail
/// covered "delete for ever" and a note to another channel (blind test,
/// 2026-12-29).
pub(super) fn but_for_ids(args: &Value) -> String {
    let id = |text: &str| {
        text.len() <= 100
            && text.contains(|c: char| c.is_ascii_digit())
            && text
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || "-_=:".contains(c))
    };
    match args {
        Value::String(text) if id(text) => String::new(),
        Value::Array(items) => items.iter().map(but_for_ids).collect(),
        Value::Object(fields) => (fields.iter())
            .map(|(name, value)| format!("{name}: {}\n", but_for_ids(value)))
            .collect(),
        Value::Number(_) | Value::Null => String::new(),
        other => other.to_string(),
    }
}

/// The words in a call, without the names of its fields.
pub(super) fn said(args: &Value) -> String {
    match args {
        Value::String(text) => format!("{text}\n"),
        Value::Array(items) => items.iter().map(said).collect(),
        Value::Object(fields) => fields.values().map(said).collect(),
        Value::Null => String::new(),
        other => format!("{other}\n"),
    }
}
/// A question that ran out isn't a no, and the model can say which it was.
pub(super) fn not_done(answer: &crate::ApprovalDecision) -> String {
    let why = answer.feedback().unwrap_or("the user said no.");
    format!("Not done: {why}")
}
