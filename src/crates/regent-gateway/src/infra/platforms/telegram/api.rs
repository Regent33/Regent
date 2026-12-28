//! Calls to Telegram's servers, or to a Bot API server of the owner's own.

use super::TelegramAdapter;
use super::wire::Me;
use crate::domain::errors::GatewayError;
use crate::infra::send::{at, send};
use serde_json::{Value, json};
use std::time::Duration;

pub(super) const PUBLIC: &str = "https://api.telegram.org";
pub(super) const LONG_POLL_SECS: u64 = 30;

impl TelegramAdapter {
    pub(super) fn url(&self, method: &str) -> String {
        at(&format!("{}/bot{}/{method}", self.base, self.token))
    }

    pub(super) fn file_url(&self, path: &str) -> String {
        at(&format!("{}/file/bot{}/{path}", self.base, self.token))
    }

    pub(super) async fn call(&self, method: &str, payload: Value) -> Result<Value, GatewayError> {
        let url = self.url(method);
        // Longer than a quiet long poll takes: a connection that died while the
        // computer slept is noticed, and the next poll opens a new one.
        let patience = Duration::from_secs(LONG_POLL_SECS + 15);
        let said = send(|| self.client.post(&url).timeout(patience).json(&payload)).await;
        said.map_err(|error| match error {
            // A token that was never one is a 404 here, not a 401.
            GatewayError::Transport(why) if why.ends_with("(404)") => GatewayError::Refused(why),
            other => other,
        })
    }

    /// Who the bot is: proof that the token works, and the name it answers to
    /// in a group.
    pub async fn hello(&self) -> Result<String, GatewayError> {
        if let Some(me) = self.me.get() {
            return Ok(me.name.clone());
        }
        let said = self.call("getMe", json!({})).await?;
        let id = said.pointer("/result/id").and_then(Value::as_i64);
        let name = said.pointer("/result/username").and_then(Value::as_str);
        let me = Me {
            id: id.unwrap_or_default(),
            name: name.unwrap_or_default().to_owned(),
        };
        Ok(self.me.get_or_init(|| me).name.clone())
    }
}
