//! Prompts for the coding harness (plan / execute / fix, or a whole task). Public —
//! the deacon's code.start frames its turns identically.
//! Split from `harness.rs` (file-size rule).

use crate::domain::VerifyOutcome;

/// How a new project is laid out, and an old one left as it is.
const STANDARD: &str = "Architecture standard — the default for NEW projects and new features: monorepo \
    layout, feature-based organization, clean architecture. A feature lives in \
    features/<name>/ with presentation / application / domain / data layers; \
    dependencies point INWARD only (presentation -> domain <- data; domain imports \
    nothing from the outer layers). Keep files under ~200 lines; create folders only \
    when first used — never scaffold empty structure. In an EXISTING codebase, conform \
    to its established layout instead; restructuring is never a side effect of a task.";

/// Plan-phase turn text. Applies Claude Code's plan-mode discipline: a hard
/// read-only constraint that supersedes other instructions, explore-and-reuse,
/// and a structured, concise-but-executable plan. Public so other surfaces (the
/// deacon's `code.plan` RPC) frame the plan turn identically.
pub fn plan_prompt(task: &str) -> String {
    format!(
        "Plan mode is active — this is a READ-ONLY phase. You MUST NOT make any edits or run \
         any mutating tools; only the read-only tools (read_file, glob, search_files, ls) are \
         available to you. This supersedes any other instruction to edit.\n\n\
         Task: {task}\n\n\
         Explore the codebase with the read-only tools to understand what's needed, then write a \
         concise, executable PLAN. If this is a BUG FIX, step 1 of the plan is a failing test \
         that reproduces the bug — the fix is done only when that test passes. Structure the \
         plan as:\n\
         - Context — why this change is needed, the problem it addresses\n\
         - Approach — your single recommended approach (not a list of alternatives)\n\
         - Files — the specific files to create or modify\n\
         - Reuse — existing code to build on, with file paths\n\
         - Verification — how to confirm it works (the tests/build to run)\n\n\
         {STANDARD}\n\n\
         Keep it scannable but detailed enough to execute. Output the plan as your reply."
    )
}

/// Fix-turn text after a red verify (gap H4): the failure output goes back to
/// the SAME execute agent, bounded by `max_fix_attempts`, with the revert
/// backstop unchanged. Public so the deacon's `code.start` loop frames its fix
/// turns identically.
pub fn fix_prompt(outcome: &VerifyOutcome) -> String {
    let output = regent_kernel::redact_secrets(&outcome.output);
    format!(
        "Verification failed: {}\n\n\
         The end of its output:\n{output}\n\n\
         Diagnose the root cause and fix it. Do not expand scope; do not disable or delete tests \
         to make them pass.",
        outcome.summary
    )
}

/// Execute-phase turn text. The plan is approved; implement it with the full
/// toolset, fix root causes, reuse code, and don't expand scope. Public so the
/// deacon's `code.start` RPC frames the execute turn identically.
pub fn execute_prompt(task: &str, plan: &str) -> String {
    format!(
        "Execute mode — the plan below is APPROVED. Implement it now using your full toolset; \
         don't expand scope beyond the plan. When done, reply with a concise report \
         of what you changed.\n\n\
         Task: {task}\n\n\
         Approved plan:\n{plan}"
    )
}

/// The next one of the same chat, in the session that did the one before.
pub fn next_task_prompt(task: &str) -> String {
    format!(
        "The next coding task from the user, in the same project and under the same rules. What \
         you have read and changed still holds: read again only what may have changed since. Then \
         reply with a concise report of what you changed.\n\n\
         Task: {task}"
    )
}

/// A whole coding task, handed over by a chat: nobody is shown a plan, so the
/// session that looks is the one that does it.
pub fn task_prompt(task: &str) -> String {
    format!(
        "A coding task from the user. Do all of it, then reply with a concise report of what you \
         changed.\n\n\
         Task: {task}\n\n\
         - Look first, and only at what the task needs. Ask for all the files and searches you \
         can name in ONE step; they run at the same time.\n\
         - A bug: find what causes it, not only where it shows. If the project has tests, add \
         the one that fails because of it.\n\
         - Change what the task asks for and nothing else, with what the code already has. Make \
         edits that don't depend on each other in one step.\n\
         - Run the tests or the build for what you changed. When you are done they run once \
         more by themselves; in a git project, a change that leaves them red is taken back.\n\
         - {STANDARD}"
    )
}
