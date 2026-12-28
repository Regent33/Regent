//! What crosses the wire to and from a webhook platform. Split from
//! `contracts.rs` (file-size rule).

/// The raw HTTP request context handed to `WebhookAdapter::verify_request`.
/// `url` is the full request URL the platform called (scheme://host/path?query),
/// needed by schemes (Twilio) that fold it into the signature; body-only
/// schemes ignore it.
pub struct WebhookRequest<'a> {
    pub url: &'a str,
    pub body: &'a [u8],
    pub signature: Option<&'a str>,
    pub timestamp: Option<&'a str>,
    /// The platform's signing nonce (Feishu's `X-Lark-Request-Nonce`, WeCom's
    /// `nonce` query param). `None` for schemes that don't use one.
    pub nonce: Option<&'a str>,
}

/// How a reply request authenticates. Most platforms use a bearer token;
/// Twilio and Azure DevOps use HTTP Basic.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SendAuth {
    None,
    Bearer(String),
    Basic { username: String, password: String },
}

/// A reply request's body and its wire encoding. JSON for most platforms;
/// form-urlencoded for Twilio's REST API.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SendBody {
    Json(serde_json::Value),
    Form(Vec<(String, String)>),
}

/// A platform-agnostic description of the HTTP call that delivers a reply —
/// built purely (testable), executed by a thin shared sender.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SendRequest {
    pub url: String,
    pub auth: SendAuth,
    pub body: SendBody,
}

/// The synchronous HTTP reply body for a `WebhookAdapter::sync_reply` platform,
/// with its wire encoding: JSON for Teams/Google Chat, XML (TwiML) for Twilio
/// Voice. The route renders it with the matching `Content-Type`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SyncReply {
    Json(serde_json::Value),
    Xml(String),
}
