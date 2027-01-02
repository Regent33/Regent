//! Which commands build or test a project and do nothing else. Where the
//! Windows sandbox stops one, it may run outside once the owner said yes for
//! that project (ADR-059), so anything unclear is a no: it stays in there.

use super::contracts::CommandOutput;
use super::guard_outside::only_looks;
use regent_kernel::paths::on_another_computer;
use std::path::Path;

const CARGO: &[&str] = &[
    "build", "b", "check", "c", "clippy", "test", "t", "run", "r", "bench", "doc", "nextest",
];
/// Programs that test or check, by themselves or behind `npx`.
const RUNNERS: &[&str] = &["vitest", "jest", "playwright", "mocha", "ava", "tsc"];
/// A project's own scripts by their first word: `test`, `build:prod`.
const SCRIPTS: &[&str] = &[
    "test",
    "build",
    "check",
    "lint",
    "typecheck",
    "type-check",
    "e2e",
    "ci",
    "verify",
    "coverage",
    "compile",
];
/// What a shell would read as more than words. `2>&1` is taken out before.
const SHELL: &[char] = &[
    '\n', '\r', ';', '>', '<', '`', '$', '%', '^', '(', ')', '!', '{', '}',
];

/// Why the sandbox, and not the project, made this fail, if it did. Since
/// ADR-066 builds work in there, but not on every computer.
/// ponytail: a list of three. Add to it, or drop one that no computer has left.
#[must_use]
pub fn stopped(out: &CommandOutput) -> Option<&'static str> {
    // `Error: spawn EPERM`, `Error: spawnSync C:\...\node.exe EPERM`.
    let refused = |line: &str| line.contains("spawn") && line.contains(" EPERM");
    // With `2>&1` all of it is in the first.
    let said = |what: &dyn Fn(&str) -> bool| {
        [&out.stdout, &out.stderr]
            .iter()
            .any(|text| text.lines().any(what))
    };
    if out.sandbox.is_none() || out.exit_code == Some(0) {
        None
    } else if said(&|line| line.contains("failed to create jobserver")) {
        Some("Cargo can't start inside the sandbox on this computer")
    } else if said(&|line| line.contains("SEC_E_NO_CREDENTIALS")) {
        Some(
            "Windows gives a program in the sandbox no encrypted connection, so cargo can't download",
        )
    } else if said(&refused) {
        Some("one program can't start another and read it inside the sandbox on this computer")
    } else {
        None
    }
}

/// Whether `command`, run in `cwd`, builds or tests `project` and at most
/// shortens what that says: `cd app && cargo test 2>&1 | findstr error`.
#[must_use]
pub fn builds(command: &str, cwd: &Path, project: &Path) -> bool {
    let line = command.replace("2>&1", " ");
    if line.contains(SHELL) || !within(cwd, project) {
        return false;
    }
    let mut here = cwd.to_path_buf();
    let mut any = false;
    for step in line.split("&&") {
        let mut parts = step.split('|');
        let first: Vec<&str> = parts
            .next()
            .unwrap_or_default()
            .split_whitespace()
            .collect();
        if first.iter().any(|word| word.contains('&')) {
            return false;
        }
        match first.as_slice() {
            ["cd" | "chdir", "/d", to @ ..] | ["cd" | "chdir", to @ ..] if !to.is_empty() => {
                let to = to.join(" ");
                let to = to.trim_matches('"');
                if on_another_computer(to) {
                    return false;
                }
                here.push(to);
                if !within(&here, project) {
                    return false;
                }
            }
            words if one(words) => any = true,
            // Works in the sandbox too, and is often written before a test.
            ["cargo", "fmt", ..] => {}
            words if only_looks(&words.join(" ")) && !words.is_empty() => {}
            _ => return false,
        }
        if !parts.all(|part| !part.trim().is_empty() && !part.contains('&') && only_looks(part)) {
            return false;
        }
    }
    any
}

fn within(folder: &Path, project: &Path) -> bool {
    let real = |path: &Path| std::fs::canonicalize(path).ok();
    match (real(folder), real(project)) {
        (Some(folder), Some(project)) => folder.starts_with(project),
        _ => false,
    }
}

fn one(words: &[&str]) -> bool {
    let Some((program, rest)) = words.split_first() else {
        return false;
    };
    let program = program.to_ascii_lowercase();
    let program = program.trim_end_matches(".exe").trim_end_matches(".cmd");
    // `cargo +nightly --locked test`
    let first = rest.iter().find(|w| !w.starts_with(['-', '+'])).copied();
    let first = first.unwrap_or_default();
    let script = |name: &str| SCRIPTS.contains(&name.split(':').next().unwrap_or_default());
    let after = |word: &str| {
        let mut words = rest.iter().skip_while(|w| **w != word).skip(1);
        words
            .find(|w| !w.starts_with('-'))
            .copied()
            .unwrap_or_default()
    };
    match program {
        "cargo" => CARGO.contains(&first),
        "npm" | "pnpm" | "yarn" | "bun" => match first {
            "test" | "t" => true,
            "run" | "run-script" => script(after(first)),
            "exec" | "x" | "dlx" => RUNNERS.contains(&after(first)),
            // These two run a script by its bare name, or a program.
            name => matches!(program, "pnpm" | "yarn") && (script(name) || RUNNERS.contains(&name)),
        },
        "npx" | "bunx" => RUNNERS.contains(&first),
        "node" => rest
            .iter()
            .any(|w| *w == "--test" || w.starts_with("--test-")),
        name => RUNNERS.contains(&name),
    }
}

#[cfg(test)]
#[path = "tests/builds.rs"]
mod tests;
