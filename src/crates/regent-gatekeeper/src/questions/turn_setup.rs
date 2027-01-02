//! Turn setup (plan §4.1, §7–§9): one call as a turn starts. Does it need
//! tools, which deferred groups, which read-only lookup would answer it, and
//! (with a fast model set) would a quick model do? Phase 2 only logs what
//! Regent would do; nothing acts on it, except `superpowers` (Part B), which
//! the deacon acts on under its own switch.

use crate::domain::entities::answer::Answer;
use crate::domain::entities::context::Reading;
use crate::domain::entities::question::{Question, QuestionSet};
use crate::domain::entities::safe_state::{SafeState, StateBuilder, StateError};
use serde_json::json;
use std::collections::BTreeMap;

const MESSAGE_CHARS: usize = 1_200;
const STATE_CAP: usize = 2_048;

pub use groups::GROUPS;

mod groups;

/// What is asked depends on what Regent could act on: `tier` only with a fast
/// model, screen lookups only with desktop control. Each shape is its own
/// version, because an option list changes what a confidence means. `@2`
/// added the `superpowers` question, `@4` showing media, `@5` code.
#[must_use]
pub fn version(tier: bool, screen: bool) -> &'static str {
    match (tier, screen) {
        (false, false) => "turn_setup@5",
        (true, false) => "turn_setup@5+tier",
        (false, true) => "turn_setup@5+screen",
        (true, true) => "turn_setup@5+tier+screen",
    }
}

/// The owner's own words and two flags; never history, paths, or files (§8).
pub fn state(
    message: &str,
    has_attachment: bool,
    editor_open: bool,
) -> Result<SafeState, StateError> {
    StateBuilder::new(STATE_CAP)
        .text("user_message", message, MESSAGE_CHARS)
        .flag("has_attachment", has_attachment)
        .flag("editor_open", editor_open)
        .build()
}

fn choice(instructions: &str, options: &[(&str, &str)]) -> Question {
    let criteria = options
        .iter()
        .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
        .collect();
    Question::Choice {
        instructions: instructions.to_owned(),
        criteria,
    }
}

fn noul(instructions: String) -> Question {
    Question::Noul {
        instructions,
        criteria: None,
    }
}

#[must_use]
pub fn questions(tier: bool, screen: bool) -> QuestionSet {
    let mut set = BTreeMap::new();
    if tier {
        let options = [
            (
                "quick",
                "A short conversational or factual reply; no tools, files, code, or planning",
            ),
            (
                "main",
                "Needs tools, files, code, research, planning, or careful writing",
            ),
            ("unclear", "Cannot tell from `user_message` alone"),
        ];
        set.insert(
            "tier".to_owned(),
            choice("How much work does `user_message` ask for?", &options),
        );
    }
    let needs =
        "`user_message` asks Regent to read, create, change, run, search, or schedule something";
    set.insert("needs_tools".to_owned(), noul(needs.to_owned()));
    let build = "`user_message` asks Regent to build, change, fix, debug, test, plan, or review software or a multi-step project";
    set.insert("superpowers".to_owned(), noul(build.to_owned()));
    for (group, what, _) in GROUPS {
        set.insert(
            format!("grp_{group}"),
            noul(format!("`user_message` {what}")),
        );
    }
    let mut lookups = vec![
        ("none", "No lookup below answers it"),
        ("current_time", "The current local date or time"),
        ("memory", "Something the user told Regent before"),
        ("past_sessions", "An earlier conversation with Regent"),
    ];
    if screen {
        lookups.extend([
            ("windows", "Which apps or windows are open"),
            ("screen", "What is on the screen now"),
        ]);
    }
    let pick = "Which single lookup would answer `user_message` directly?";
    set.insert("prefetch".to_owned(), choice(pick, &lookups));
    QuestionSet {
        version: version(tier, screen),
        questions: set,
    }
}

/// §9's starting thresholds; refit on labelled turns before anything goes live.
pub const QUICK_CONFIDENCE: f64 = 0.80;
pub const QUICK_MAX_TOOLS: f64 = 0.20;
pub const ESCALATE: f64 = 0.70;
pub const PRELOAD: f64 = 0.80;
pub const PREFETCH_CONFIDENCE: f64 = 0.70;
/// The build-style question is the one answer the deacon acts on (spec B).
pub const SUPERPOWERS: f64 = 0.70;
/// Below this, a Choice never triggers anything.
pub const FLOOR: f64 = 0.50;

/// What the turn looked like to code, for reading the answers.
#[derive(Debug, Clone, Copy, Default)]
pub struct Situation {
    pub has_attachment: bool,
    /// The session is on the light profile, so tools would need escalating.
    pub light: bool,
}

fn choice_of(a: Option<&Answer>) -> Option<(&str, f64)> {
    match a? {
        Answer::Choice {
            choice, confidence, ..
        } => Some((choice.as_str(), *confidence)),
        _ => None,
    }
}

fn noul_of(a: Option<&Answer>) -> f64 {
    match a {
        Some(Answer::Noul { noul }) => *noul,
        _ => 0.0,
    }
}

/// What Regent would do with these answers (§9), or a contradiction (§7).
#[must_use]
pub fn read(answers: &BTreeMap<String, Answer>, situation: Situation) -> Reading {
    let tier = choice_of(answers.get("tier"));
    let needs_tools = noul_of(answers.get("needs_tools"));
    let groups: Vec<(&str, f64)> = GROUPS
        .iter()
        .map(|(g, ..)| (*g, noul_of(answers.get(&format!("grp_{g}")))))
        .collect();
    let prefetch = choice_of(answers.get("prefetch")).filter(|(_, c)| *c >= FLOOR);
    // §7: a quick turn that needs tools, or a lookup on a certain main turn.
    let quick = tier.is_some_and(|(t, _)| t == "quick");
    let certain_main = tier.is_some_and(|(t, c)| t == "main" && c >= 0.8);
    if (quick && (needs_tools >= 0.5 || groups.iter().any(|(_, p)| *p >= 0.5)))
        || (certain_main && prefetch.is_some_and(|(p, _)| p != "none"))
    {
        return Reading::Contradiction;
    }
    let mut actions = Vec::new();
    if tier.is_some_and(|(t, c)| t == "quick" && c >= QUICK_CONFIDENCE)
        && needs_tools <= QUICK_MAX_TOOLS
        && !situation.has_attachment
    {
        actions.push("fast_model".to_owned());
    }
    if situation.light && needs_tools >= ESCALATE {
        actions.push("pre_escalate".to_owned());
    }
    actions.extend(
        groups
            .iter()
            .filter(|(_, p)| *p >= PRELOAD)
            .map(|(g, _)| format!("preload:{g}")),
    );
    if let Some((lookup, _)) = prefetch.filter(|(p, c)| *p != "none" && *c >= PREFETCH_CONFIDENCE) {
        actions.push(format!("prefetch:{lookup}"));
    }
    if noul_of(answers.get("superpowers")) >= SUPERPOWERS {
        actions.push("superpowers".to_owned());
    }
    let action = if actions.is_empty() {
        "none".to_owned()
    } else {
        actions.join(",")
    };
    let thresholds = json!({
        "quick_confidence": QUICK_CONFIDENCE, "quick_max_tools": QUICK_MAX_TOOLS,
        "escalate": ESCALATE, "preload": PRELOAD,
        "prefetch_confidence": PREFETCH_CONFIDENCE, "superpowers": SUPERPOWERS, "floor": FLOOR,
    });
    Reading::Act { action, thresholds }
}

#[cfg(test)]
#[path = "tests/turn_setup.rs"]
mod tests;
