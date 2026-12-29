//! The doom-loop guard (gap L1), widened. Live, 2026-10-19: GLM 5.3 Flash
//! spent 54 and 88 rounds re-calling `current_time`, `skill_view`,
//! `memory_search` and `load_tools` with the same arguments, alternating them
//! so no single call ever repeated three times in a row, and never answered.
//! A lookup asked again with the same arguments only returns what it already
//! returned, so it isn't run again; the model is told to use what it has. A
//! turn that keeps doing it ends early, with a reply.

use std::collections::HashSet;

/// Same arguments, same answer, nothing changed: safe to answer from before.
const LOOKUPS: &[&str] = &[
    "current_time",
    "load_tools",
    "skill_view",
    "skills_list",
    "memory_search",
    "session_search",
    "session_list",
];
/// Rounds in a row made only of repeated lookups before the turn wraps up.
const STALLED_ROUNDS: u32 = 2;
/// Repeated lookups in one turn, however mixed in, before it wraps up. In a
/// week of real sessions, every turn that reached 8 was a loop with no reply.
const MAX_REPEATS: u32 = 8;

pub(super) const REPEAT_NUDGE: &str = "You already made this exact call earlier in this \
turn; its result is above. Don't call it again: use that result, call the tool that does \
the job, or answer the user.";

/// Synthetic result for the third identical single-call batch in a row (a
/// call that isn't a lookup, such as `terminal`, can legitimately repeat).
pub(super) const DOOM_LOOP_NUDGE: &str = "You have made this exact call 3 times in a row \
with identical arguments. Change your approach: use a different tool, different arguments, \
or explain to the user why you are stuck.";

pub(super) type Call = (String, String);

#[derive(Default)]
pub(super) struct LoopGuard {
    seen: HashSet<Call>,
    last_two: Vec<Vec<Call>>,
    stalled: u32,
    repeats: u32,
}

impl LoopGuard {
    /// The third identical single-call batch in a row.
    pub(super) fn doom_loop(&mut self, batch: &[Call]) -> bool {
        if batch.len() == 1 && self.last_two.len() == 2 && self.last_two.iter().all(|b| b == batch)
        {
            return true;
        }
        self.last_two.push(batch.to_vec());
        if self.last_two.len() > 2 {
            self.last_two.remove(0);
        }
        false
    }

    /// For each call, whether to skip it as a repeated lookup.
    pub(super) fn repeats(&mut self, batch: &[Call]) -> Vec<bool> {
        let skip: Vec<bool> = batch
            .iter()
            .map(|call| !self.seen.insert(call.clone()) && LOOKUPS.contains(&call.0.as_str()))
            .collect();
        let skipped = skip.iter().filter(|s| **s).count() as u32;
        self.repeats += skipped;
        self.stalled = if skipped as usize == batch.len() {
            self.stalled + 1
        } else {
            0
        };
        skip
    }

    /// Time to stop calling tools and answer.
    pub(super) fn stuck(&self) -> bool {
        self.stalled >= STALLED_ROUNDS || self.repeats >= MAX_REPEATS
    }
}

#[cfg(test)]
#[path = "tests/loop_guard.rs"]
mod tests;
