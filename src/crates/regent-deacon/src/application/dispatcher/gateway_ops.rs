//! `gateway.status` and `gateway.set`: the program that answers in the
//! messaging apps, switched on and off from the App and the terminal alike.

use crate::application::dispatcher::Dispatcher;
use crate::domain::entities::{RpcRequest, err_response, ok_response};
use crate::infra::gateway_process::{self, Status, logon};
use serde_json::{Value, json};
use std::path::{Path, PathBuf};

/// `on` starts or stops it now; `at_login` says whether it starts when the
/// owner signs in to the computer. Either may be left out. `launcher` is for
/// the terminal to say how it is started (`logon::set`).
fn change(
    home: &Path,
    on: Option<bool>,
    at_login: Option<bool>,
    launcher: Option<&str>,
) -> Result<Status, String> {
    if let Some(at_login) = at_login {
        logon::set(home, at_login, launcher)?;
    }
    Ok(match on {
        Some(true) => gateway_process::start(home),
        Some(false) => gateway_process::stop(home)?,
        None => gateway_process::status(home),
    })
}

impl Dispatcher {
    /// Which model the chat apps run on, beside how the gateway is doing:
    /// `model` is their own (`gateway.model`, null when it is the App's) and
    /// `answers_with` the one they get.
    fn gateway_body(&self, status: &Status) -> Value {
        let mut body = serde_json::to_value(status).unwrap_or_default();
        let own = self.config_snapshot().and_then(|c| c.gateway.model);
        body["model"] = json!(own.filter(|m| !m.trim().is_empty()));
        body["answers_with"] = json!(self.sessions.model_for(Some("")));
        body
    }

    fn gateway_home(&self) -> PathBuf {
        match &self.follow {
            Some(follow) => follow.home().to_owned(),
            None => crate::application::http_serve::regent_home(),
        }
    }

    /// Runs `work` where it may wait, for the system or for the gateway.
    async fn gateway_answer(
        &self,
        req: RpcRequest,
        work: impl FnOnce(&Path) -> Result<Status, String> + Send + 'static,
    ) {
        let home = self.gateway_home();
        let done = tokio::task::spawn_blocking(move || work(&home)).await;
        self.send(match done.unwrap_or_else(|e| Err(e.to_string())) {
            Ok(status) => ok_response(req.id, self.gateway_body(&status)),
            Err(why) => err_response(req.id, -32000, why),
        });
    }

    pub(in crate::application::dispatcher) async fn gateway_status(&self, req: RpcRequest) {
        self.gateway_answer(req, |home| Ok(gateway_process::status(home)))
            .await;
    }

    pub(in crate::application::dispatcher) async fn gateway_set(&self, req: RpcRequest) {
        let said = |name: &str| {
            req.params
                .get(name)
                .map(|v| v.as_bool().ok_or(name.to_owned()))
        };
        let (on, at_login) = match (said("on").transpose(), said("at_login").transpose()) {
            (Ok(on), Ok(at_login)) => (on, at_login),
            (Err(name), _) | (_, Err(name)) => {
                let why = format!("{name} must be true or false");
                return self.send(err_response(req.id, -32602, why));
            }
        };
        let launcher = req.params.get("launcher").and_then(Value::as_str);
        let launcher = launcher.map(str::to_owned);
        self.gateway_answer(req, move |home| {
            change(home, on, at_login, launcher.as_deref())
        })
        .await;
    }
}
