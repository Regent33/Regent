//! What a session is told about its folder: what it learned about the project
//! there before, and where it is.

use super::super::SessionManager;
use super::tool_ctx;
use crate::domain::ledger::{Ledger, Segment};
use std::path::Path;

impl SessionManager {
    /// The project's own notes, and which folder the session works in as the last
    /// words of its instructions. Whose computer it is not has no business
    /// knowing its folders. Behind all that other projects' chats have too: in
    /// front of it, no provider could keep any of that ready.
    pub(in super::super) fn tell_the_folder(
        &self,
        ledger: &mut Ledger,
        key: Option<&str>,
        workspace: Option<&Path>,
    ) {
        if key.is_some() {
            return;
        }
        let folder = tool_ctx::resolve_cwd(&self.cwd, workspace);
        let project = regent_tools::infra::project::name_of(&folder);
        let notes = self.graph.render_project_notes(&project);
        let notes = notes.unwrap_or_else(|error| {
            tracing::warn!(%error, "a session starts without its project's notes");
            String::new()
        });
        if !notes.is_empty() {
            ledger.push(Segment::tier1("project_notes", format!("\n\n{notes}")));
        }
        let line = super::super::prompt_lines::folder_line(&folder);
        ledger.push(Segment::tier0("folder_line", line));
    }
}
