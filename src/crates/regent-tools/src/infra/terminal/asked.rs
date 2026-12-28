//! What is asked about a command only because something from outside was read
//! before it (ADR-051). Split from `terminal.rs` (file-size rule).

use super::TerminalTool;
use crate::domain::entities::ToolContext;
use crate::domain::guard_outside::{addresses, deletes_or_sends, only_looks};
use regent_kernel::tool_error_json;

impl TerminalTool {
    /// Asks once an answer before a program runs, after text from outside was
    /// read and where nothing keeps a program from sending files out: a script
    /// says nothing about what it does (blind audit 2026-12-28). `Some`: no.
    ///
    /// ponytail: a job has nobody to ask and goes on, so its page can still
    /// have a script send something. Closing the owner's own folders to such
    /// commands would end that (docs/backlog/sandbox-private-folders.md).
    pub(super) async fn may_send(&self, command: &str, ctx: &ToolContext) -> Option<String> {
        let outside = ctx.outside();
        let from = outside.programs_wait()?;
        if outside.unattended() || self.backend.holds_the_network() || only_looks(command) {
            return None;
        }
        let reason = format!(
            "Regent read {from}, and a program on this computer can send your files out. Yes \
             counts for every program of this answer."
        );
        let answer = ctx.ask_person("terminal", command, &reason).await;
        if answer.denied() {
            return Some(tool_error_json(answer.feedback().map_or_else(
                || "the user said no to running programs after this was read".to_owned(),
                |said| format!("command denied: {said}"),
            )));
        }
        outside.let_programs_run();
        None
    }
}

/// One address may carry this many letters that nobody gave.
const LETTERS: usize = 100;

/// Why a command is asked about once something from outside was read: it
/// deletes, or it takes something out.
pub(super) fn wanted_by_a_page(command: &str, ctx: &ToolContext) -> Option<&'static str> {
    let outside = ctx.outside();
    outside.source()?;
    let carries = |address| outside.unseen(address) > LETTERS;
    deletes_or_sends(command).or_else(|| {
        addresses(command)
            .any(carries)
            .then_some("an address in it carries words that neither you nor what was read gave")
    })
}
