//! How a request reaches a platform's own servers, and what their answer means.
//! Half of them say no with a cheerful 200, so every send goes through here:
//! a message that didn't arrive must never look like one that did.

use crate::domain::contracts::{SendAuth, SendBody, SendRequest};
use crate::domain::errors::GatewayError;
use reqwest::{RequestBuilder, Response, StatusCode};
use serde_json::Value;
use std::sync::OnceLock;
use std::time::Duration;

/// The longest Regent waits when a platform says "not so fast".
const LONGEST_WAIT: Duration = Duration::from_secs(30);
const TRIES: u32 = 3;

static STAND_IN: OnceLock<String> = OnceLock::new();

/// Tests only: every platform's address becomes `<base>/<host>/<path>`, so one
/// pretend server on this computer can play them all. Lasts for the process.
#[doc(hidden)]
pub fn use_stand_in(base: &str) {
    let _ = STAND_IN.set(base.trim_end_matches('/').to_owned());
}

/// Where to send what is meant for `url`.
pub(crate) fn at(url: &str) -> String {
    match (STAND_IN.get(), url.split_once("://")) {
        (Some(base), Some((_, rest))) if !url.starts_with(base) => format!("{base}/{rest}"),
        _ => url.to_owned(),
    }
}

/// Delivers a reply.
pub async fn deliver(client: &reqwest::Client, request: &SendRequest) -> Result<(), GatewayError> {
    let url = at(&request.url);
    let build = || {
        let builder = match &request.body {
            SendBody::Json(value) => client.post(&url).json(value),
            SendBody::Form(pairs) => client.post(&url).form(pairs),
        };
        match &request.auth {
            SendAuth::None => builder,
            SendAuth::Bearer(token) => builder.bearer_auth(token),
            SendAuth::Basic { username, password } => builder.basic_auth(username, Some(password)),
        }
    };
    send(build).await.map(drop)
}

/// Sends what `build` makes, again when the platform asks for patience or
/// can't be reached. Nothing that may have arrived is sent twice.
pub(crate) async fn send(build: impl Fn() -> RequestBuilder) -> Result<Value, GatewayError> {
    let mut tried = 1;
    loop {
        let wait = match build().send().await {
            Ok(response) => {
                let answer = Answer::of(response).await?;
                match answer.wait() {
                    Some(wait) if tried < TRIES => wait,
                    _ => return answer.accepted(),
                }
            }
            Err(error) if error.is_connect() && tried < TRIES => Duration::from_secs(1),
            Err(error) => return Err(error.into()),
        };
        tried += 1;
        tokio::time::sleep(wait.min(LONGEST_WAIT)).await;
    }
}

/// The body of an answer that says yes, or what it says instead.
pub(crate) async fn accepted(response: Response) -> Result<Value, GatewayError> {
    Answer::of(response).await?.accepted()
}

struct Answer {
    status: StatusCode,
    /// `Retry-After`, as it came.
    after: Option<f64>,
    text: String,
    body: Value,
}

impl Answer {
    async fn of(response: Response) -> Result<Self, GatewayError> {
        let status = response.status();
        let after = response.headers().get("retry-after");
        let after = after.and_then(|v| v.to_str().ok()?.trim().parse().ok());
        let text = response.text().await?;
        let body = serde_json::from_str(&text).unwrap_or(Value::Null);
        Ok(Self {
            status,
            after,
            text,
            body,
        })
    }

    /// How long the platform wants Regent to wait, when it does. Telegram and
    /// Discord say it in the body.
    fn wait(&self) -> Option<Duration> {
        if !matches!(self.status.as_u16(), 429 | 503) {
            return None;
        }
        let said = |path| self.body.pointer(path).and_then(Value::as_f64);
        let seconds = self
            .after
            .or_else(|| said("/parameters/retry_after"))
            .or_else(|| said("/retry_after"));
        Some(Duration::from_secs_f64(
            seconds.unwrap_or(1.0).clamp(0.0, 3600.0),
        ))
    }

    fn accepted(self) -> Result<Value, GatewayError> {
        let said = refusal(&self.body);
        if self.status.is_success() && said.is_none() {
            return Ok(self.body);
        }
        let said = said.unwrap_or_else(|| self.text.chars().take(200).collect());
        // A wrong key: some say 401, some say it in words behind a 200.
        let key = [
            "invalid_auth",
            "not_authed",
            "token_revoked",
            "credential",
            "access_token",
        ];
        let refused =
            matches!(self.status.as_u16(), 401 | 403) || key.iter().any(|word| said.contains(word));
        let error = format!("{} ({})", said.trim(), self.status.as_u16());
        Err(if refused {
            GatewayError::Refused(error)
        } else {
            GatewayError::Transport(error)
        })
    }
}

/// Why the platform said no, when it did. Slack answers `ok: false`, WeChat and
/// WeCom an `errcode`, Feishu a `code`, Meta an `error` with a message.
fn refusal(body: &Value) -> Option<String> {
    let word = |name: &str| body.get(name).and_then(Value::as_str).map(str::to_owned);
    let failed = |name: &str| {
        body.get(name)
            .and_then(Value::as_i64)
            .is_some_and(|n| n != 0)
    };
    if let Some(why) = body.pointer("/error/message").and_then(Value::as_str) {
        return Some(why.to_owned());
    }
    if body.get("ok") == Some(&Value::Bool(false)) {
        let why = word("error").or_else(|| word("description"));
        return Some(why.unwrap_or_else(|| "no reason given".to_owned()));
    }
    if failed("errcode") {
        return Some(word("errmsg").unwrap_or_else(|| "no reason given".to_owned()));
    }
    failed("code").then(|| word("msg").or_else(|| word("message")))?
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_no_is_heard_even_behind_a_200() {
        let no = [
            (
                json!({"ok": false, "error": "channel_not_found"}),
                "channel_not_found",
            ),
            (
                json!({"errcode": 40001, "errmsg": "invalid credential"}),
                "invalid credential",
            ),
            (
                json!({"code": 99_991_663, "msg": "token expired"}),
                "token expired",
            ),
            (
                json!({"error": {"message": "Bad signature", "code": 190}}),
                "Bad signature",
            ),
        ];
        for (body, why) in no {
            assert_eq!(refusal(&body).as_deref(), Some(why));
        }
        for yes in [
            json!({"ok": true}),
            json!({"errcode": 0, "errmsg": "ok"}),
            json!({"code": 0, "msg": "success"}),
            json!({"sid": "SM1", "error_code": null}),
            Value::Null,
        ] {
            assert_eq!(refusal(&yes), None, "{yes}");
        }
    }
}
