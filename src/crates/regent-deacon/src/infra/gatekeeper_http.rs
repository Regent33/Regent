//! reqwest-backed [`JsonHttp`] for the Gatekeeper layer — the only place it
//! touches the network. `regent-gatekeeper` builds requests and parses replies
//! purely; this sends them.
//!
//! Three guards live here because only here is the URL real:
//! - the bearer key rides HTTPS, or plain HTTP to loopback only
//!   ([`key_safe_url`], shared with the speech executor);
//! - redirects are never followed, so a redirect can't carry the key elsewhere;
//! - the body is read in chunks and cut one byte past the parser's cap, so a
//!   hostile endpoint can't make the deacon buffer gigabytes.

use super::speech_http::key_safe_url;
use async_trait::async_trait;
use regent_gatekeeper::{HttpError, HttpReply, JsonHttp, MAX_RESPONSE_BYTES};
use serde_json::Value;
use std::time::Duration;

pub struct ReqwestJsonHttp {
    client: reqwest::Client,
}

impl ReqwestJsonHttp {
    #[allow(clippy::new_without_default)]
    #[must_use]
    pub fn new() -> Self {
        let client = reqwest::Client::builder()
            .redirect(reqwest::redirect::Policy::none())
            .resolve_to_addrs("localhost", &regent_kernel::this_computer::LOCALHOST)
            .build()
            .unwrap_or_else(|_| reqwest::Client::new());
        Self { client }
    }
}

#[async_trait]
impl JsonHttp for ReqwestJsonHttp {
    async fn post_json(
        &self,
        url: &str,
        bearer: &str,
        body: &Value,
        timeout: Duration,
    ) -> Result<HttpReply, HttpError> {
        if !key_safe_url(url) {
            return Err(HttpError::Transport(
                "refusing to send the Gatekeeper key over a URL that is not HTTPS or loopback"
                    .to_owned(),
            ));
        }
        let mut request = self.client.post(url).json(body).timeout(timeout);
        // A model on this computer takes no key.
        if !bearer.is_empty() {
            request = request.bearer_auth(bearer);
        }
        let mut response = request.send().await.map_err(classify)?;
        let status = response.status().as_u16();
        let retry_after_secs = response
            .headers()
            .get(reqwest::header::RETRY_AFTER)
            .and_then(|v| v.to_str().ok())
            .and_then(|v| v.trim().parse::<u64>().ok());
        let mut bytes = Vec::new();
        while let Some(chunk) = response.chunk().await.map_err(classify)? {
            bytes.extend_from_slice(&chunk);
            if bytes.len() > MAX_RESPONSE_BYTES {
                bytes.truncate(MAX_RESPONSE_BYTES + 1);
                break;
            }
        }
        Ok(HttpReply {
            status,
            retry_after_secs,
            body: bytes,
        })
    }
}

fn classify(e: reqwest::Error) -> HttpError {
    // reqwest's message can include the URL; never a header, but redact anyway.
    let why = regent_kernel::redact_secrets(&e.to_string());
    if e.is_timeout() {
        HttpError::Timeout
    } else if e.is_connect() {
        HttpError::Unreachable(why)
    } else {
        HttpError::Transport(why)
    }
}

#[cfg(test)]
#[path = "tests/gatekeeper_http.rs"]
mod tests;

#[cfg(test)]
#[path = "tests/gatekeeper_http_logs.rs"]
mod log_tests;
