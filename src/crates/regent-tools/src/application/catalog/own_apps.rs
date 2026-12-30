//! Whose words a tool brings back, where its group alone doesn't tell.

use super::ToolCatalog;
use crate::application::provenance::origin::OWN_APP;
use serde_json::Value;

impl ToolCatalog {
    /// The group a call counts as for ADR-051. An app of the owner's on this
    /// computer shows their own work, so it isn't "a connector" there, and
    /// neither are the descriptions of its tools.
    pub(super) fn group(&self, name: &str, args: &Value) -> Option<&str> {
        let own = |name: &str, args: &Value| {
            let tool = self.tools.get(name);
            tool.is_some_and(|tool| tool.executor.shows_own_work(args))
        };
        let mut loaded = (args["names"].as_array().into_iter().flatten())
            .filter_map(Value::as_str)
            .filter(|name| name.contains("__"))
            .peekable();
        let own = match name {
            "load_tools" => loaded.peek().is_some() && loaded.all(|name| own(name, &Value::Null)),
            _ => own(name, args),
        };
        let group = self.tools.get(name)?.definition.toolset.as_str();
        Some(if own { OWN_APP } else { group })
    }
}

#[cfg(test)]
#[path = "../tests/own_apps.rs"]
mod tests;
