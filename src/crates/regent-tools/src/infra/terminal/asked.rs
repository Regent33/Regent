//! What is asked about a command only because something from outside was read
//! before it (ADR-051). Split from `terminal.rs` (file-size rule).

use crate::domain::contracts::TerminalBackend;
use crate::domain::entities::ToolContext;
use crate::domain::guard_outside::{
    addresses, deleted, deletes_or_sends, only_looks, written_over,
};
use crate::domain::paths::{folders_named, network_refusal};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

/// `tools.jobs_run_programs`, set from the owner's settings.
static JOBS_RUN: AtomicBool = AtomicBool::new(false);

pub fn let_jobs_run_programs(on: bool) {
    JOBS_RUN.store(on, Ordering::Release);
}

#[must_use]
pub fn jobs_run_programs() -> bool {
    JOBS_RUN.load(Ordering::Acquire)
}

/// What was read, if a program may not start here without the owner's yes: text
/// from outside, and nothing that keeps a program from sending files out. A
/// script says nothing about what it does (blind audit 2026-12-28).
#[must_use]
pub fn program_waits(
    backend: &dyn TerminalBackend,
    command: &str,
    ctx: &ToolContext,
) -> Option<&'static str> {
    let outside = ctx.outside();
    let from = outside.programs_wait()?;
    let free = backend.holds_the_network()
        || only_looks(command)
        || outside.unattended() && jobs_run_programs();
    (!free).then_some(from)
}

/// Asks for that yes, which lasts until something new is read. `Err` says why
/// not. Everything that starts the project's or the model's programs goes
/// through here, also a test run that nobody typed.
pub async fn may_start(
    backend: &dyn TerminalBackend,
    command: &str,
    ctx: &ToolContext,
) -> Result<(), String> {
    let Some(from) = program_waits(backend, command, ctx) else {
        return Ok(());
    };
    // Taking only the network from a job was tried and doesn't work on Windows
    // (docs/backlog/sandbox-private-folders.md).
    if ctx.outside().unattended() {
        return Err(format!(
            "Not run: this job read {from}, nobody is here to say yes, and a program on this \
             computer could send the user's files out. Do it with your other tools, or leave it. \
             Next time run programs before you read from outside. Say in your report what was left \
             out, and that the user can allow it for jobs: Settings, Safety, or `regent sandbox \
             jobs on`."
        ));
    }
    let reason = format!(
        "Regent read {from}, and a program on this computer can send your files out. Yes counts \
         until he reads something new from outside."
    );
    let answer = ctx.ask_person("terminal", command, &reason).await;
    if answer.denied() {
        return Err(answer.feedback().map_or_else(
            || "the user said no to running programs after this was read".to_owned(),
            |said| format!("command denied: {said}"),
        ));
    }
    ctx.outside().let_programs_run();
    Ok(())
}

/// One address may carry this many letters that nobody gave.
const LETTERS: usize = 100;

/// Why a command is asked about once something from outside was read: it
/// deletes, or it takes something out.
pub(super) fn wanted_by_a_page(
    command: &str,
    here: &Path,
    ctx: &ToolContext,
) -> Option<&'static str> {
    let outside = ctx.outside();
    outside.source()?;
    let carries = |address| outside.unseen(address) > LETTERS;
    deletes_or_sends(command)
        .or_else(|| empties(command, here).then_some("writes over what is in a file"))
        .or_else(|| {
            addresses(command)
                .any(carries)
                .then_some("an address in it carries words that neither you nor what was read gave")
        })
}

/// Bigger ones are gone when they are deleted.
const COPIED: u64 = 50 * 1024 * 1024;

/// The files a terminal call deletes by their names: a copy of each is kept
/// first, so that they can be put back.
#[must_use]
pub fn files_deleted(args: &serde_json::Value, root: &Path) -> Vec<PathBuf> {
    let word = |key| args.get(key).and_then(serde_json::Value::as_str);
    let command = word("command").unwrap_or_default();
    let here = root.join(word("cwd").unwrap_or_default());
    let folders = folders_named(command, &here);
    let small = |path: &PathBuf| {
        std::fs::metadata(path).is_ok_and(|file| file.is_file() && file.len() <= COPIED)
    };
    deleted(command)
        .filter(|name| network_refusal(name).is_none())
        .flat_map(|name| folders.iter().map(move |folder| folder.join(name)))
        .filter(small)
        .collect()
}

/// Whether what a file holds goes: `type nul > thesis.txt` was as good as
/// `del thesis.txt`, and nobody was asked (blind test, 2026-12-28).
fn empties(command: &str, here: &Path) -> bool {
    let over: Vec<&str> = written_over(command).collect();
    if over.is_empty() {
        return false;
    }
    let folders = folders_named(command, here);
    over.into_iter().any(|name| {
        let unclear = name.contains(['$', '%', '!', '`', '*', '?']);
        let holds = |folder: &PathBuf| {
            std::fs::metadata(folder.join(name)).is_ok_and(|file| file.is_file() && file.len() > 0)
        };
        unclear || (network_refusal(name).is_none() && folders.iter().any(holds))
    })
}
