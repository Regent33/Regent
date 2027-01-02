//! `commands.list`: what both programs offer after a `/`.

use super::Dispatcher;
use super::model_ops::commands_list;
use crate::domain::entities::{RpcRequest, ok_response};
use regent_kernel::SessionId;
use serde_json::json;

impl Dispatcher {
    /// What can be typed after a `/`. With a session, its project's own commands
    /// come along; one that is called like a built-in stays out of the way.
    pub(super) async fn commands_list(&self, req: RpcRequest) {
        let mut all = commands_list();
        let session = req.params["session_id"]
            .as_str()
            .map(SessionId::from_string);
        if let (Some(session), Some(rows)) = (session, all.as_array_mut()) {
            for one in self.sessions.project_commands(&session).await {
                if !rows.iter().any(|row| row["name"] == one.name.as_str()) {
                    rows.push(json!({
                        "name": one.name, "description": one.about,
                        "executable": true, "project": true,
                    }));
                }
            }
        }
        self.send(ok_response(req.id, all));
    }
}
