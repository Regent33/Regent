//! Pure coding-harness decisions — no I/O, no framework imports. Three things:
//! how a project is checked (`lanes`), the plan-mode tool subset, and a
//! command's exit/output read into a pass/fail outcome.

mod lanes;

pub use lanes::{BuildTool, Lane, detect_build_tool, lane_for};

/// Plan-mode state. Phase 1 is read-only (understand + produce a plan); phase 2
/// enables the full toolset and executes the approved plan.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    Plan,
    Execute,
    /// Someone else tries the work: reads and runs, edits nothing.
    Check,
}

/// Tools allowed in plan-mode: read-only only — never write, edit, or run
/// terminal/mutating commands. Plan phase is for understanding, not changing.
/// Beyond repo reads, research surfaces that cannot mutate anything: web
/// (library docs, error messages), memory + past-session recall (what was
/// tried before), the skills index's own loaders, and the present moment.
const PLAN_READ_ONLY: &[&str] = &[
    "read_file",
    "glob",
    "search_files",
    "code_map",
    "ls",
    "web_search",
    "web_fetch",
    "memory_search",
    "session_search",
    "skills_list",
    "skill_view",
    "current_time",
];

/// The tool subset for `phase`, derived from the agent's `full` toolset.
/// `Execute` keeps everything; `Check` can run things besides; `Plan` keeps only the read-only allowlist that is
/// actually present (so a missing read tool isn't conjured, and a write tool
/// can never leak into plan-mode).
#[must_use]
pub fn plan_toolset(phase: Phase, full: &[String]) -> Vec<String> {
    let only = |keep: &dyn Fn(&str) -> bool| -> Vec<String> {
        full.iter().filter(|tool| keep(tool)).cloned().collect()
    };
    match phase {
        Phase::Execute => full.to_vec(),
        Phase::Plan => only(&|tool| PLAN_READ_ONLY.contains(&tool)),
        Phase::Check => only(&|tool| {
            PLAN_READ_ONLY.contains(&tool)
                || matches!(tool, "terminal" | "try_page")
                || tool.starts_with("browser_")
        }),
    }
}

/// The parsed result of running a verify command.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct VerifyOutcome {
    pub passed: bool,
    /// One line, for people.
    pub summary: String,
    /// The end of what it printed, for whoever repairs a failure.
    pub output: String,
}

/// So many letters of each output are kept for the repair.
const KEPT: usize = 4_000;

fn end_of(text: &str) -> &str {
    let text = text.trim();
    match text.char_indices().rev().nth(KEPT - 1) {
        Some((at, _)) => &text[at..],
        None => text,
    }
}

/// Reads a finished verify command into a pass/fail outcome. `passed` is exit
/// code 0 (a signal-killed process — `None` — is a failure). `summary` is the
/// last non-empty output line: stdout's on success (test runners print the
/// "ok / N passed" line there), stderr's on failure, falling back across the
/// two so the result is never blank.
#[must_use]
pub fn parse_verify(exit_code: Option<i32>, stdout: &str, stderr: &str) -> VerifyOutcome {
    let passed = exit_code == Some(0);
    let last_line = |s: &str| {
        s.lines()
            .rev()
            .find(|l| !l.trim().is_empty())
            .map(|l| l.trim().to_owned())
            .unwrap_or_default()
    };
    let summary = if passed {
        let s = last_line(stdout);
        if s.is_empty() {
            "verification passed".to_owned()
        } else {
            s
        }
    } else {
        match (last_line(stderr), last_line(stdout)) {
            (e, _) if !e.is_empty() => e,
            (_, o) if !o.is_empty() => o,
            _ => match exit_code {
                Some(c) => format!("verification failed (exit {c})"),
                None => "verification failed (terminated by signal)".to_owned(),
            },
        }
    };
    let output = match passed {
        true => String::new(),
        false => format!("{}\n{}", end_of(stdout), end_of(stderr)),
    };
    VerifyOutcome {
        passed,
        summary,
        output: output.trim().to_owned(),
    }
}

#[cfg(test)]
#[path = "mod_tests.rs"]
mod tests;
