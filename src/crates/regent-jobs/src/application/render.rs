//! Turning job rows into the note prepended to a user turn.
//!
//! Kept separate from the ledger because this is where honesty is enforced in
//! words: every finished job is rendered with the caveat its evidence supports,
//! and an interrupted one is never dressed up as either success or failure.

use crate::domain::job::{Completion, Fact, JobState};
use regent_store::domain::job_entities::JobRow;

/// A finished result longer than this is trimmed — the full output still lives
/// in the job's session transcript, which `session_id` points at.
const RESULT_MAX_CHARS: usize = 4000;

fn completion_of(job: &JobRow) -> Completion {
    Completion {
        process_completed: Fact::parse(&job.process_completed),
        artifact_produced: Fact::parse(&job.artifact_produced),
        result_validated: Fact::parse(&job.result_validated),
        outcome_achieved: Fact::parse(&job.outcome_achieved),
    }
}

fn trimmed(text: &str) -> String {
    let mut out = text.trim().to_owned();
    if out.chars().count() > RESULT_MAX_CHARS {
        out = out.chars().take(RESULT_MAX_CHARS).collect();
        out.push_str("… (trimmed)");
    }
    out
}

fn render_finished(job: &JobRow, note: &mut String) {
    let state = JobState::parse(&job.state);
    let headline = match state {
        JobState::Succeeded => "FINISHED",
        JobState::Failed => "FAILED",
        JobState::Cancelled => "CANCELLED",
        JobState::Interrupted => "INTERRUPTED — cut off by a restart, NOT finished",
        _ => "NO VERIFIED RESULT",
    };
    note.push_str(&format!("- {headline}: {}\n", job.label));

    if let Some(result) = job.result.as_deref().filter(|r| !r.trim().is_empty()) {
        note.push_str(&format!("  Result: {}\n", trimmed(result)));
    }
    if let Some(error) = job.error.as_deref().filter(|e| !e.trim().is_empty()) {
        note.push_str(&format!("  Error: {}\n", trimmed(error)));
    }
    if let Some(caveat) = completion_of(job).caveat() {
        note.push_str(&format!("  Caveat: {caveat}\n"));
    }
    if state == JobState::Interrupted {
        note.push_str(
            "  This job never ran to the end. Say so plainly; do not imply it is done, \
             and offer to start it again.\n",
        );
    }
    // The six-runner evening (2026-11-19): each inconclusive job was followed
    // by a fresh runner nobody asked for.
    if state == JobState::Inconclusive {
        note.push_str(
            "  Tell the user what it reported, and ask the user before starting another job \
             for the same work.\n",
        );
    }
}

/// The model's only view of a live job, so it carries the ledger's progress:
/// with just the age, the model invented "still reading and planning".
fn render_live(job: &JobRow, now: f64, note: &mut String) {
    let mins = ((now - job.created_at).max(0.0) / 60.0) as u64;
    let progress = match (job.step, job.last_activity.as_deref()) {
        (0, _) => "no steps yet".to_owned(),
        (step, Some(last)) => format!("step {step}, last: {last}"),
        (step, None) => format!("step {step}"),
    };
    let headline = match job.deadline_at {
        _ if super::is_paused(job) => format!("PAUSED ({mins}m, waiting for the user to resume it"),
        Some(deadline) if now >= deadline => format!("OVERDUE ({mins}m, past its deadline"),
        _ => format!("STILL RUNNING ({mins}m"),
    };
    note.push_str(&format!(
        "- {headline}, {progress}): {} [{}; job.get for detail]\n",
        job.label, job.id
    ));
}

/// Builds the system note. Returns an empty string when there is nothing to
/// report, so the caller can leave the user's turn untouched.
#[must_use]
pub fn render_updates(finished: &[JobRow], live: &[JobRow]) -> String {
    if finished.is_empty() && live.is_empty() {
        return String::new();
    }
    let now = regent_store::infra::db::now_epoch();
    let mut note = String::new();
    for job in finished {
        render_finished(job, &mut note);
    }
    for job in live {
        render_live(job, now, &mut note);
    }
    note
}

#[cfg(test)]
#[path = "../tests/render.rs"]
mod tests;
