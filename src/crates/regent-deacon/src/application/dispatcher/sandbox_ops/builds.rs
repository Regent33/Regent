//! The projects whose own builds and tests run outside the sandbox (ADR-059).
//! A card in a chat adds one; the owner takes it back here.

use super::super::Dispatcher;
use super::super::config_write::set_config_with;
use crate::domain::admin_policy::Caller;
use crate::domain::entities::{RpcRequest, err_response};
use serde_json::{Value, json};
use std::path::Path;

const KEY: &str = "sandbox.builds_outside";

/// Writes down the yes a person gave on the card, in Regent's `home`.
pub(crate) fn keep_build_folder(home: &Path, project: &Path) {
    let saved = set_config_with(home, Caller::Owner, |before| {
        let mut all = before.map(|c| c.sandbox.builds_outside.clone());
        let all = all.get_or_insert_default();
        if !all.iter().any(|known| known == project) {
            all.push(project.to_owned());
        }
        Ok(vec![(KEY.to_owned(), json!(all))])
    });
    if let Err(error) = saved {
        tracing::warn!(%error, "a project may build outside only until Regent restarts");
    }
}

impl Dispatcher {
    /// `sandbox.builds_off { folder }`: that project stays in the sandbox again.
    pub(in crate::application::dispatcher) async fn sandbox_builds_off(&self, req: RpcRequest) {
        let folder = req.params.get("folder").and_then(Value::as_str);
        let Some(folder) = folder.map(str::to_owned) else {
            return self.send(err_response(req.id, -32602, "missing folder"));
        };
        let plan = move |before: Option<&crate::domain::config::DeaconConfig>| {
            let all = before.map(|c| c.sandbox.builds_outside.clone());
            let mut all = all.unwrap_or_default();
            let had = all.len();
            all.retain(|known| !known.to_string_lossy().eq_ignore_ascii_case(&folder));
            if all.len() == had {
                return Err(format!("{folder} doesn't build outside the sandbox"));
            }
            Ok(vec![(KEY.to_owned(), json!(all))])
        };
        self.sandbox_write(req, plan).await;
    }
}
