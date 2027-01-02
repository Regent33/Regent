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
         more by themselves; in a git project, a change that broke them is taken back.\n\
         - {STANDARD}"
    )
}

/// All that a look at the work says when it found nothing wrong.
pub const NOTHING: &str = "NOTHING";

/// For a session that didn't write the work and looks at it before the user does
/// (ADR-067). The ends it tries are where a blind judge broke Regent's own.
pub fn check_prompt(task: &str) -> String {
    format!(
        "You didn't write what is in this folder. Someone else did, for the task below, and says \
         that it is done. Find what is wrong with it before the person who asked for it does. You \
         change nothing in the project: what you need for trying goes into a temporary folder, \
         with data of its own.\n\n\
         Task: {task}\n\n\
         - Go through the task sentence by sentence and try each one as that person would: start \
         it, use it, stop it, start it again. What you have only read you don't know.\n\
         - Then the ends: nothing, one, very many; a text where a number belongs; an error as \
         input; the last row and the farthest cell; names with spaces and other letters; two at \
         once; one that never finishes; stopped hard while it saves, and started again over what \
         that left behind.\n\
         - A page people use: open it with `try_page`, every control, by keyboard too (and what \
         a key leaves in the field it opens), past its \
         edges, in a narrow window, in the dark; where the cursor is after each step, what each \
         refusal says, a double click; typing where much hangs on it, and how long the \
         page takes.\n\
         - Read the code as the one who takes it over: one thing done in two places, a rule the \
         tests check that the program doesn't use, parts that \
         guess each other's names, leftovers nobody calls, work repeated for every item, a README \
         that promises what isn't there, a test that would pass with the thing broken.\n\
         - Only what you saw or can show counts. No taste, and no wishes beyond the task.\n\n\
         Reply with what is wrong, the worst first, at most 15 points: how to see it, what comes, \
         what should come. If nothing is, reply with {NOTHING} and no other word."
    )
}

/// What `check_prompt` brought, for the session that did the work.
pub fn found_prompt(found: &str) -> String {
    format!(
        "Someone who didn't write it has tried your work the way the user will, and found \
         this:\n\n{found}\n\n\
         Hold each point against the task. Where it is right, put it right at its cause, with a \
         test that fails without the repair, and look for the same mistake elsewhere. Where it is \
         wrong or beyond the task, leave it and say why. Then reply with the report on the whole \
         task, for the user: they have seen neither your first report nor this list."
    )
}
