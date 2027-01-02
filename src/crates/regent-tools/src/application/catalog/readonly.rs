//! Tools code may run on its own, ahead of a turn (Gatekeeper plan §4.2):
//! only reads, from one compiled-in list. Regent anywhere uses it to read
//! the screen while the key is held; Gatekeeper's prefetch reuses it.
//! Split from `catalog.rs` (file-size rule).

use super::*;

/// The read-only allowlist. Anything else, or any other `computer_use`
/// action, is refused without running.
const READ_ONLY: &[&str] = &[
    "current_time",
    "memory_search",
    "session_search",
    "web_fetch",
    "read_file",
    "glob",
];
const READ_ONLY_SCREEN: &[&str] = &["list_windows", "list_tabs", "screenshot", "look"];

/// They change a file and say no more than that they did.
const CHANGE_FILES: &[&str] = &["write_file", "file_edit", "apply_patch"];
/// They make a film, and nobody has seen it then.
const MAKE_FILMS: &[&str] = &[
    "create_project",
    "export_project",
    "render_video",
    "edit_video",
];
/// An export that is no film shows what was looked at before it.
const STILLS: &[&str] = &["html", "pdf", "png", "poster"];
/// They show how the work came out. A command does by what it prints.
const SHOW: &[&str] = &[
    "read_file",
    "read_document",
    "search_files",
    "terminal",
    "vision_analyze",
    "video_analyze",
    "review_3d",
    "try_page",
    "computer_use",
    "control_app",
    "web_fetch",
    "code_task",
];

/// What a step was to the work.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    /// It changed something, and nobody has seen the result yet.
    Changed,
    Looked,
    /// Notes, cards, a search: neither.
    Beside,
}

/// Is `name(args)` a call code may make without the model asking?
#[must_use]
pub fn is_read_only(name: &str, args: &Value) -> bool {
    if name == "computer_use" {
        // `then` carries more steps, and those may click and type.
        let alone = args.get("then").is_none_or(Value::is_null);
        let action = args.get("action").and_then(Value::as_str);
        return alone && action.is_some_and(|a| READ_ONLY_SCREEN.contains(&a));
    }
    READ_ONLY.contains(&name)
}

impl ToolCatalog {
    // ponytail: any look counts, also at another file. Compare what was looked at
    // with what was changed once a job gets away with that.
    /// What `name(args)` was to the work. Text for people needs no second look:
    /// nothing runs in it.
    #[must_use]
    pub fn step(&self, name: &str, args: &Value) -> Step {
        let connector = (self.tools.get(name)).filter(|_| name.contains("__"));
        if let Some(tool) = connector {
            return match tool.executor.only_looks() {
                true => Step::Looked,
                false => Step::Changed,
            };
        }
        let path = args["path"].as_str().unwrap_or_default().to_lowercase();
        match name {
            _ if CHANGE_FILES.contains(&name) => {
                match path.ends_with(".md") || path.ends_with(".txt") {
                    true => Step::Beside,
                    false => Step::Changed,
                }
            }
            _ if MAKE_FILMS.contains(&name) => {
                match STILLS.contains(&args["format"].as_str().unwrap_or_default()) {
                    true => Step::Beside,
                    false => Step::Changed,
                }
            }
            "review_3d" if args["render"].is_string() => Step::Changed,
            _ if SHOW.contains(&name) => Step::Looked,
            _ => Step::Beside,
        }
    }

    /// Runs one allowlisted read with every rule `dispatch` applies
    /// (permissions, hooks, secret masking, truncation, injection screening),
    /// but never activates a deferred tool: that would reset the prompt cache.
    /// `None`: refused, nothing ran.
    pub async fn run_read_only(
        &self,
        name: &str,
        args: &Value,
        ctx: &ToolContext,
    ) -> Option<String> {
        if !is_read_only(name, args) {
            return None;
        }
        Some(
            self.dispatch_with(name, &args.to_string(), ctx, false)
                .await,
        )
    }
}

#[cfg(test)]
#[path = "tests/readonly.rs"]
mod tests;
