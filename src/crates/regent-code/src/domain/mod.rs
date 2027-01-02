//! Pure coding-harness decisions — no I/O, no framework imports. Three things:
//! detect the repo's verify lane from its manifests, choose the plan-mode tool
//! subset, and read a command's exit/output into a pass/fail outcome.

/// The verify lane detected for a repo — the test/build command run after an
/// edit batch.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BuildTool {
    Cargo,
    Npm,
    Make,
    Pytest,
}

impl BuildTool {
    /// The argv this lane runs to verify (program first). Pure mapping; the
    /// infra runner spawns it.
    #[must_use]
    pub fn verify_command(self) -> &'static [&'static str] {
        match self {
            BuildTool::Cargo => &["cargo", "test"],
            BuildTool::Npm => &["npm", "test"],
            BuildTool::Make => &["make", "test"],
            BuildTool::Pytest => &["pytest"],
        }
    }
}

/// Returns the file name of `path` (after the last `/` or `\`).
fn basename(path: &str) -> &str {
    path.rsplit(['/', '\\']).next().unwrap_or(path)
}

fn has(files: &[String], manifest: &str) -> bool {
    files.iter().any(|f| basename(f) == manifest)
}

/// Detects the verify lane from a list of files (typically the repo root's
/// entries). Precedence is **Cargo > Npm > Pytest > Make**: a language-native
/// runner is more specific than a generic `Makefile`, which often just wraps it.
/// Returns `None` when no known manifest is present (verify is then skipped).
#[must_use]
pub fn detect_build_tool(files: &[String]) -> Option<BuildTool> {
    if has(files, "Cargo.toml") {
        return Some(BuildTool::Cargo);
    }
    if has(files, "package.json") {
        return Some(BuildTool::Npm);
    }
    if has(files, "pyproject.toml")
        || has(files, "setup.py")
        || has(files, "pytest.ini")
        || has(files, "tox.ini")
    {
        return Some(BuildTool::Pytest);
    }
    if has(files, "Makefile") {
        return Some(BuildTool::Make);
    }
    None
}

/// What `npm` can check in a project with this `package.json`: its tests, else its
/// types, else its build. `None`: nothing yet. The `test` that `npm init` writes
/// only ever fails.
#[must_use]
pub fn npm_check(package_json: &str) -> Option<&'static str> {
    let text = package_json.trim_start_matches('\u{feff}');
    // One that can't be read is broken, and npm says how.
    let Ok(manifest) = serde_json::from_str::<serde_json::Value>(text) else {
        return Some("test");
    };
    let real = |name: &str| {
        let script = manifest["scripts"][name].as_str();
        script.is_some_and(|script| !script.contains("no test specified"))
    };
    let checks = [
        ("test", "test"),
        ("typecheck", "run typecheck"),
        ("build", "run build"),
    ];
    (checks.into_iter().find(|(name, _)| real(name))).map(|(_, args)| args)
}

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
