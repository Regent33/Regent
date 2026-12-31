//! Streamable HTTP. No redirects, ambient proxy credentials or unbounded body reads.
use super::wire::{REPLY, parse};
use reqwest::{Client, header::HeaderValue};
use serde_json::Value;
use std::time::Duration;

pub(super) struct Http {
    client: Client,
    endpoint: String,
    auth: Option<HeaderValue>,
    session: Option<HeaderValue>,
    pub version: String,
}

impl Http {
    pub fn new(url: &str, auth: Option<HeaderValue>) -> Result<Self, String> {
        let client = Client::builder()
            .redirect(reqwest::redirect::Policy::none())
            .no_proxy()
            // Some turn away a program that doesn't say what it is.
            .user_agent(concat!("regent/", env!("CARGO_PKG_VERSION")))
            .timeout(Duration::from_secs(240))
            .build()
            .map_err(|_| "Could not start the HTTP client.")?;
        Ok(Self {
            client,
            endpoint: url.into(),
            auth,
            session: None,
            version: String::new(),
        })
    }
    fn request(&self, method: reqwest::Method) -> reqwest::RequestBuilder {
        let mut r = self
            .client
            .request(method, &self.endpoint)
            .header("accept", "application/json, text/event-stream");
        if let Some(value) = &self.auth {
            r = r.header(reqwest::header::AUTHORIZATION, value);
        }
        if let Some(id) = &self.session {
            r = r.header("mcp-session-id", id);
        }
        if !self.version.is_empty() {
            r = r.header("mcp-protocol-version", &self.version);
        }
        r
    }
    pub async fn close(&self) {
        if self.session.is_some() {
            let _ = self
                .request(reqwest::Method::DELETE)
                .timeout(Duration::from_secs(2))
                .send()
                .await;
        }
    }
    pub async fn send(&mut self, req: &Value, id: Option<u32>) -> Result<Value, String> {
        let mut response = self
            .request(reqwest::Method::POST)
            .json(req)
            .send()
            .await
            .map_err(|error| match error.is_timeout() {
                true => "The connector took too long to answer.",
                false => "Can't reach it. Check its address and your connection.",
            })?;
        if response.status() == 401 || response.status() == 403 {
            return Err(if self.auth.is_some() {
                "The server rejected access. Sign in again or review the granted permissions."
            } else {
                "The server requires authorization. No credential was sent."
            }
            .into());
        }
        if !response.status().is_success() {
            return Err(format!(
                "The connector returned HTTP {}.",
                response.status().as_u16()
            ));
        }
        if self.version.is_empty()
            && let Some(value) = response.headers().get("mcp-session-id")
        {
            if value.as_bytes().len() > 1024 {
                return Err("Invalid MCP session ID.".into());
            }
            let mut token = value.clone();
            token.set_sensitive(true);
            self.session = Some(token);
        }
        let Some(id) = id else { return Ok(Value::Null) };
        let kind = response
            .headers()
            .get("content-type")
            .and_then(|v| v.to_str().ok())
            .unwrap_or("")
            .split(';')
            .next()
            .unwrap_or("")
            .trim()
            .to_ascii_lowercase();
        let sse = kind == "text/event-stream";
        if !sse && kind != "application/json" {
            return Err("Expected JSON or an MCP event stream.".into());
        }
        let mut body = Vec::new();
        let mut line = 0;
        let mut event = Vec::new();
        while let Some(chunk) = response
            .chunk()
            .await
            .map_err(|_| "MCP response interrupted.")?
        {
            if body.len() + chunk.len() > REPLY {
                return Err("MCP reply exceeds 8 MiB.".into());
            }
            let from = body.len();
            body.extend_from_slice(&chunk);
            if !sse {
                continue;
            }
            for end in from..body.len() {
                if body[end] != b'\n' {
                    continue;
                }
                let raw = body[line..end]
                    .strip_suffix(b"\r")
                    .unwrap_or(&body[line..end]);
                line = end + 1;
                if let Some(data) = raw.strip_prefix(b"data:") {
                    if !event.is_empty() {
                        event.push(b'\n');
                    }
                    event.extend_from_slice(data.strip_prefix(b" ").unwrap_or(data));
                } else if raw.is_empty() && !event.is_empty() {
                    if let Some(v) = parse(&event, id)? {
                        return Ok(v);
                    }
                    event.clear();
                }
            }
        }
        parse(if sse { &event } else { &body }, id)?
            .ok_or_else(|| "The connector sent no reply.".into())
    }
}
