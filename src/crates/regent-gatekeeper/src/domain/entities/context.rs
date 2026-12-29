//! What a caller adds to a decision: the session it is for, and how its
//! answers turn into an action, which the ledger records next to them.

use super::answer::Answer;
use serde_json::Value;
use std::collections::BTreeMap;
use tokio::sync::mpsc::UnboundedSender;

/// What Regent does (or, in shadow, would do) with one set of answers.
#[derive(Debug, Clone, PartialEq)]
pub enum Reading {
    /// `action` is "none" or a list such as "preload:documents,prefetch:current_time";
    /// `thresholds` are the values it was read at.
    Act { action: String, thresholds: Value },
    /// The answers contradict each other (plan §7): fall back to today.
    Contradiction,
}

pub type Interpreter = dyn Fn(&BTreeMap<String, Answer>) -> Reading + Send + Sync;

#[derive(Default)]
pub struct DecisionContext<'a> {
    pub session_id: Option<String>,
    pub interpret: Option<&'a Interpreter>,
    /// The deadline an acting decision would have. Shadow may wait longer to
    /// learn Jev's real speed and answers; an answer later than this is
    /// recorded, answers and all, but books as a `late` fallback.
    pub act_within: Option<std::time::Duration>,
    /// Told the ledger row's number once it is written.
    pub logged: Option<UnboundedSender<i64>>,
}
