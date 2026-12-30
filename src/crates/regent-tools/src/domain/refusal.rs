//! What a session is told about a path outside its folders.

use std::path::PathBuf;

/// The refusal names the folders that are open: a call sent the owner to open
/// one it could read all along (owner, 2026-12-30).
pub(super) fn outside_all(path: &str, roots: &[PathBuf]) -> String {
    let open: Vec<_> = roots.iter().map(|r| r.display().to_string()).collect();
    format!(
        "path '{path}' is outside this session's workspace, so it was not touched. You may use \
         these folders without asking: {}. If what they want can lie there, look there now, before \
         you say anything. Only for another place: open that folder for the session (Files → Open \
         Folder in the desktop app, or start the CLI inside it). Ask the user first — do not try \
         to reach it another way.",
        open.join(", ")
    )
}
