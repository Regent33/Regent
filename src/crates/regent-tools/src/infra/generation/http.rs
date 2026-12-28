//! One provider, reached with its own key. The key goes to that provider's
//! host and nowhere else, and never into an error or the log.

mod files;

use super::route::Route;
use super::settings::Provider;
use crate::infra::net::{read_capped, with_causes};
use reqwest::{Client, RequestBuilder, Response, Url, redirect::Policy};
use serde_json::Value;
use std::net::SocketAddr;
use std::time::Duration;

/// The slowest image models take about two minutes to answer.
const TIMEOUT: Duration = Duration::from_secs(180);
/// The owner's own computer loads the model first, and may answer only once a clip is made.
const OFFLINE_TIMEOUT: Duration = Duration::from_secs(3600);
/// Room for a 50 MB picture written as text; no other answer comes close.
const ANSWER_CAP: usize = 70 * 1024 * 1024;

#[derive(Clone)]
pub(super) struct Api {
    pub(super) provider: Provider,
    base: String,
    key: String,
    /// For the provider's own host.
    client: Client,
}

/// Why a request came back with nothing. No `status`: it never got through.
#[derive(Debug)]
pub(super) struct Refused {
    pub(super) status: Option<u16>,
    pub(super) text: String,
}

impl Refused {
    /// Worth asking again: a dropped line, a busy provider.
    pub(super) fn passing(&self) -> bool {
        self.status.is_none_or(|s| s == 429 || s >= 500)
    }
}

impl From<Refused> for String {
    fn from(refused: Refused) -> Self {
        refused.text
    }
}

/// Where a finished file is.
#[derive(Debug, PartialEq)]
pub(super) struct Found {
    pub(super) url: String,
    /// Needs the key: only for an address on the provider's own host.
    pub(super) signed: bool,
}

impl Api {
    pub(super) fn new(route: &Route) -> Result<Self, String> {
        Url::parse(&route.base).map_err(|_| format!("{} isn't a web address", route.base))?;
        Ok(Self {
            provider: route.provider,
            base: route.base.clone(),
            key: route.key.clone(),
            client: client(None)?,
        })
    }

    pub(super) fn url(&self, path: &str) -> String {
        format!("{}{path}", self.base)
    }

    fn signed(&self, request: RequestBuilder) -> RequestBuilder {
        match self.provider {
            _ if self.key.is_empty() => request,
            Provider::Higgsfield => request.header("Authorization", format!("Key {}", self.key)),
            _ => request.bearer_auth(&self.key),
        }
    }

    pub(super) async fn get(&self, path: &str) -> Result<Value, Refused> {
        let request = self.client.get(self.url(path));
        self.answer(self.signed(request)).await
    }

    /// A list anyone may read: sent without the key.
    pub(super) async fn get_public(&self, path: &str) -> Result<Value, Refused> {
        self.answer(self.client.get(self.url(path))).await
    }

    pub(super) async fn post(&self, path: &str, body: &Value) -> Result<Value, Refused> {
        let request = self.client.post(self.url(path)).json(body);
        self.answer(self.signed(request)).await
    }

    /// Starts a paid job. The provider starts one job per `Idempotency-Key`,
    /// so a request whose answer got lost is safe to send once more.
    pub(super) async fn start(&self, path: &str, body: &Value) -> Result<Value, Refused> {
        let once = uuid::Uuid::new_v4().to_string();
        let send = || {
            let request = self.client.post(self.url(path)).json(body);
            self.answer(self.signed(request.header("Idempotency-Key", &once)))
        };
        match send().await {
            Err(lost) if lost.status.is_none() => send().await,
            done => done,
        }
    }

    async fn answer(&self, request: RequestBuilder) -> Result<Value, Refused> {
        self.read(self.send(request).await?).await
    }

    async fn send(&self, request: RequestBuilder) -> Result<Response, Refused> {
        let offline = self.provider.is_offline();
        let patience = if offline { OFFLINE_TIMEOUT } else { TIMEOUT };
        let sent = request.timeout(patience).send().await;
        sent.map_err(|e| match offline && e.is_connect() {
            true => Refused {
                status: None,
                text: format!(
                    "it isn't running at {}. Ask the user to start it, and don't use a paid one \
                     instead",
                    self.base
                ),
            },
            false => lost(with_causes(&e)),
        })
    }

    async fn read(&self, resp: Response) -> Result<Value, Refused> {
        let status = resp.status();
        let bytes = read_capped(resp, ANSWER_CAP).await.map_err(lost)?;
        let mut text = String::from_utf8_lossy(&bytes).into_owned();
        // Some providers repeat a wrong key in the error. Neither half of it
        // goes any further.
        for part in self.key.split(':').filter(|part| part.len() >= 8) {
            text = text.replace(part, "[key]");
        }
        let body: Value = serde_json::from_str(&text).unwrap_or(Value::Null);
        // Some providers send an error with a 200.
        if status.is_success() && body.is_object() && body["error"]["message"].is_null() {
            return Ok(body);
        }
        Err(Refused {
            status: Some(status.as_u16()),
            text: format!("HTTP {}: {}", status.as_u16(), said(&body)),
        })
    }
}

fn lost(why: String) -> Refused {
    Refused {
        status: None,
        text: format!("the provider couldn't be reached: {why}"),
    }
}

/// Follows no redirect by itself: a request may carry the key and the prompt.
/// `only` keeps a host at the address that was checked.
fn client(only: Option<(&str, SocketAddr)>) -> Result<Client, String> {
    let mut client = Client::builder()
        .connect_timeout(Duration::from_secs(30))
        .redirect(Policy::none());
    if let Some((host, at)) = only {
        client = client.resolve(host, at);
    }
    client.build().map_err(|e| e.to_string())
}

/// The reason in an error body, in each provider's way of writing one.
pub(super) fn said(body: &Value) -> String {
    // ComfyUI: what is wrong with the first step it can't run.
    let steps = body["node_errors"].as_object();
    let step = steps.and_then(|steps| steps.values().next());
    let reason = [
        step.map_or(&Value::Null, |step| &step["errors"][0]["details"]),
        &body["error"]["message"],
        &body["error"],
        &body["detail"]["message"],
        &body["detail"],
    ]
    .into_iter()
    .find(|v| !v.is_null());
    let text = match reason {
        Some(Value::String(text)) => text.clone(),
        Some(other) => other.to_string(),
        None => "no reason given".to_owned(),
    };
    text.chars().take(300).collect()
}
