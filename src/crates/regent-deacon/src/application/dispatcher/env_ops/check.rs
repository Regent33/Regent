//! `env.check {name}`: whether a saved key works, and what is left of the limit
//! it was given. "Out of credit" and "this key has reached its own limit" are
//! put right in two different places, and Regent called both the first
//! (2026-12-26). It costs nothing. Only OpenRouter has such a question.

use super::super::Dispatcher;
use super::env_catalog::numbered_base;
use crate::domain::entities::{RpcRequest, err_response, ok_response};
use serde_json::{Value, json};
use std::time::Duration;

const ASKABLE: &str = "OPENROUTER_API_KEY";
const WHERE: &str = "https://openrouter.ai/api/v1/key";

/// Whether `name` is a key that can be asked about.
pub(super) fn askable(name: &str) -> bool {
    numbered_base(name).unwrap_or(name) == ASKABLE
}

/// `works` with what is left (dollars; no numbers: no limit of its own),
/// `used_up`, or `refused`.
fn told(status: u16, body: &Value) -> Result<Value, String> {
    match status {
        200 => {
            let data = &body["data"];
            let (limit, left) = (data["limit"].as_f64(), data["limit_remaining"].as_f64());
            let state = if left.is_some_and(|left| left <= 0.0) {
                "used_up"
            } else {
                "works"
            };
            Ok(json!({"state": state, "limit": limit, "left": left}))
        }
        401 | 403 => Ok(json!({"state": "refused"})),
        other => Err(format!("OpenRouter answered HTTP {other}")),
    }
}

async fn ask(url: &str, key: &str) -> Result<Value, String> {
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(10))
        .build()
        .map_err(|e| e.to_string())?;
    let reply = client.get(url).bearer_auth(key).send().await;
    let reply = reply.map_err(|_| "OpenRouter could not be reached".to_owned())?;
    let status = reply.status().as_u16();
    told(status, &reply.json().await.unwrap_or_default())
}

impl Dispatcher {
    pub(in super::super) fn env_check(&self, req: RpcRequest) {
        let name = req.params["name"]
            .as_str()
            .unwrap_or_default()
            .trim()
            .to_uppercase();
        let key = std::env::var(&name).unwrap_or_default();
        if !askable(&name) || key.trim().is_empty() {
            return self.send(err_response(req.id, -32602, "this key can't be checked"));
        }
        let out = self.out_tx.clone();
        tokio::spawn(async move {
            let answer = match ask(WHERE, key.trim()).await {
                Ok(answer) => ok_response(req.id, answer),
                Err(why) => err_response(req.id, -32000, why),
            };
            if let Ok(line) = serde_json::to_string(&answer) {
                out.send(line).ok();
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_used_up_limit_is_not_a_bad_key_and_no_limit_is_said_so() {
        let state = |status, data: Value| told(status, &json!({ "data": data })).unwrap();
        let some = state(
            200,
            json!({"limit": 5.0, "limit_remaining": 2.1, "usage": 2.9}),
        );
        assert_eq!(some, json!({"state": "works", "limit": 5.0, "left": 2.1}));
        let none = state(200, json!({"limit": null, "limit_remaining": null}));
        assert_eq!(none, json!({"state": "works", "limit": null, "left": null}));
        let used = state(200, json!({"limit": 5.0, "limit_remaining": 0.0}));
        assert_eq!(used["state"], "used_up");
        assert_eq!(state(401, Value::Null)["state"], "refused");
        assert!(told(500, &Value::Null).is_err());
        assert!(askable("OPENROUTER_API_KEY_2") && !askable("GROQ_API_KEY"));
    }
}
