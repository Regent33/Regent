//! Files that something runs or obeys later without being asked: git's hooks, a
//! shell's start file, an editor's tasks, an agent's own rules.

use crate::infra::apply_patch::written_by;
use regent_sandbox::PROTECTED_IN_WRITABLE;
use serde_json::Value;
use std::path::Path;

/// Names that count wherever they stand in a path, besides those the sandbox
/// keeps from a command. Those lists were two, and twelve names were on one of
/// them only (blind test, 2026-12-28).
const ALSO: &[&str] = &[
    ".githooks",
    ".ssh",
    ".claude",
    ".zshenv",
    ".bash_login",
    ".bash_logout",
    "launchagents",
    "launchdaemons",
    "autostart",
];

/// Whether a file tool's call, made in `here`, writes such a file.
pub(super) fn acts_later(tool: &str, args: &Value, here: &Path) -> bool {
    if !["write_file", "file_edit", "apply_patch"].contains(&tool) {
        return false;
    }
    let named = args["path"].as_str().map(str::to_owned);
    let patched = match tool {
        "apply_patch" => written_by(args["patch"].as_str().unwrap_or_default()),
        _ => Vec::new(),
    };
    named
        .into_iter()
        .chain(patched)
        .any(|path| later(&path, here))
}

fn later(path: &str, here: &Path) -> bool {
    let names: Vec<String> = path.split(['/', '\\']).map(as_opened).collect();
    // The Start menu's folder, and not a project's own `startup`.
    let with_windows = names.windows(2).any(|two| two == ["programs", "startup"]);
    with_windows
        || names.iter().enumerate().any(|(at, name)| {
            // Where Regent puts what he makes, and where Claude Code keeps whole
            // copies of a project. And `HEAD` alone is only a file: git takes a
            // folder for a repository when `objects` lies beside it.
            let next = names.get(at + 1).map_or("", String::as_str);
            let harmless = matches!(
                (name.as_str(), next),
                (".regent", "artifacts") | (".claude", "worktrees")
            );
            if harmless || (name == "head" && !here.join(path).with_file_name("objects").exists()) {
                return false;
            }
            let mut listed = PROTECTED_IN_WRITABLE.iter().chain(ALSO);
            name.ends_with("profile.ps1")
                || listed.any(|n| n.eq_ignore_ascii_case(name) || short_for(n, name))
                || short_for("microsoft.powershell_profile.ps1", name)
        })
}

/// A name as Windows opens it: `.git.`, `.git ` and `.git::$INDEX_ALLOCATION`
/// are all `.git`.
fn as_opened(name: &str) -> String {
    let name = name.trim_start();
    let end = match name.find(':') {
        // `C:`, a drive.
        Some(1) | None => name.len(),
        Some(at) => at,
    };
    name[..end].trim_end_matches(['.', ' ']).to_lowercase()
}

/// `GIT~1` is `.git` to Windows: a short name is the first six letters, or two
/// and four figures. `SAMRIV~1` is only somebody's home folder.
fn short_for(listed: &str, name: &str) -> bool {
    let Some((stem, _)) =
        (name.split_once('~')).filter(|(_, after)| after.starts_with(|c: char| c.is_ascii_digit()))
    else {
        return false;
    };
    let long = listed.trim_start_matches('.').to_lowercase();
    let long = long.rsplit_once('.').map_or(&*long, |(name, _)| name);
    let long = long.replace('.', "");
    let starts = |letters: usize| long.chars().take(letters).collect::<String>();
    let figures = |stem: &str| {
        let (two, four) = stem.split_at_checked(2).unwrap_or_default();
        four.len() == 4 && two == starts(2) && four.chars().all(|c| c.is_ascii_hexdigit())
    };
    stem == starts(6) || figures(stem)
}

#[cfg(test)]
#[path = "../tests/provenance_later.rs"]
mod tests;
