//! `screen.hidden` → `{supported, apps, open: [{name, hidden}]}`: the apps the
//! owner keeps from Regent and the ones open now, for the App and the CLI to
//! offer. Changed with `config.set tools.hidden_apps`. Owner-only: Regent is
//! not told which apps are hidden from it.

use super::Dispatcher;
use crate::domain::entities::{RpcRequest, ok_response};
use regent_tools::infra::screen::{CAN_HIDE_APPS, hidden_apps, open_apps};
use serde_json::json;

impl Dispatcher {
    pub(super) fn screen_hidden(&self, req: RpcRequest) {
        let open: Vec<_> = open_apps()
            .into_iter()
            .map(|(name, hidden)| json!({ "name": name, "hidden": hidden }))
            .collect();
        let result = json!({ "supported": CAN_HIDE_APPS, "apps": hidden_apps(), "open": open });
        self.send(ok_response(req.id, result));
    }
}
