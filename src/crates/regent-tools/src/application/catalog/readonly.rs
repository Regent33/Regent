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
