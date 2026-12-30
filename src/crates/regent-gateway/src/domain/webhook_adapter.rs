//! What the engine asks of an app that posts its messages to Regent's own
//! address. Split from `contracts.rs` (file-size rule).

use crate::domain::entities::{MessageEvent, OutboundMessage};
use crate::domain::errors::GatewayError;
use crate::domain::wire::{SendRequest, SyncReply, WebhookRequest};
use async_trait::async_trait;
use std::path::Path;

/// A push (webhook) messaging platform — Messenger, LINE, WhatsApp, … — where
/// the platform POSTs events to our HTTP listener rather than us polling. The
/// parse/verify/build steps are **pure** (unit-testable without a token); only
/// the network send needs live credentials. `verify` guards against spoofed
/// webhooks (constant-time signature check) and runs before `parse_webhook`.
pub trait WebhookAdapter: Send + Sync {
    fn platform(&self) -> &str;

    /// Verifies the platform's signature over the raw request body. Returns
    /// false on a missing/invalid signature (deny-by-default). `timestamp` is
    /// the platform's signing timestamp header (e.g. Slack's
    /// `X-Slack-Request-Timestamp`), needed by schemes that sign
    /// `timestamp:body` with a replay window; adapters that sign only the body
    /// ignore it.
    fn verify(&self, body: &[u8], signature: Option<&str>, timestamp: Option<&str>) -> bool;

    /// Verifies using the full request context. The default delegates to
    /// [`WebhookAdapter::verify`] (body + signature header), which covers every
    /// body-signing scheme. Adapters whose signature also covers the request
    /// URL or form params (Twilio signs `url + sorted(params)`) override this.
    fn verify_request(&self, request: &WebhookRequest<'_>) -> bool {
        self.verify(request.body, request.signature, request.timestamp)
    }

    /// Parses a verified webhook body into normalized events.
    fn parse_webhook(&self, body: &[u8]) -> Result<Vec<MessageEvent>, GatewayError>;

    /// Builds the outbound HTTP request that delivers a reply.
    fn send_request(&self, message: &OutboundMessage) -> SendRequest;

    /// The platform's own `(chat_id, message_id)` for each message in a
    /// verified webhook body — what a later "react to that" has to name.
    ///
    /// They are also what a repeat is known by ([`WebhookAdapter::marks`]).
    // ponytail: last-inbound-only. Ceiling: reacting to an ARBITRARY older
    // message needs the id plumbed through the event, as replies and edits do.
    fn inbound_message_ids(&self, _body: &[u8]) -> Vec<(String, String)> {
        Vec::new()
    }

    /// What `request` is known by, so that a recorded one works only once. It
    /// has to come from what the app signs. None: there is nothing to know a
    /// repeat by.
    fn marks(&self, request: &WebhookRequest<'_>) -> Vec<String> {
        ids_or_text(&self.inbound_message_ids(request.body), request.body)
    }

    /// When `request` was written, in Unix seconds, if the app signs that.
    fn written_at(&self, _request: &WebhookRequest<'_>) -> Option<u64> {
        None
    }

    /// How many seconds the app goes on trying to deliver a message, for one
    /// that was written while this computer was off. An older one is a
    /// recording, and refused.
    fn tries_for(&self) -> u64 {
        60 * 60 * 24
    }

    /// Whether the proof covers the words and who wrote them. Without that
    /// everybody who writes there is a guest at most.
    fn proves_words(&self) -> bool {
        true
    }

    /// Request header carrying the signature `verify` checks (lower-case, e.g.
    /// `x-hub-signature-256`). `None` when the proof rides in the body
    /// (Mattermost) — the route then passes `None` as the signature.
    fn signature_header(&self) -> Option<&str>;

    /// Request header with the signing timestamp, for schemes that bind it.
    fn timestamp_header(&self) -> Option<&str> {
        None
    }

    /// Request header carrying the signing nonce (Feishu's). `None` for the rest.
    fn nonce_header(&self) -> Option<&str> {
        None
    }

    /// One-time endpoint-verification handshake on a **POST**, run **after**
    /// signature verification and **before** parsing. Platforms that prove
    /// ownership of the webhook URL by echoing a challenge in the POST body
    /// (Feishu/Slack `url_verification`) return the response body here;
    /// everything else returns `None` and proceeds to `parse_webhook`.
    fn handshake(&self, body: &[u8]) -> Option<SyncReply> {
        let _ = body;
        None
    }

    /// `GET`-based endpoint verification (WeChat/WeCom `echostr`): the platform
    /// signs the query string and expects the (possibly decrypted) challenge
    /// echoed back as `text/plain`. Returns `Some(body)` to echo on success,
    /// `None` to reject (`401`). `query` is the raw URL query string. The
    /// default rejects — most platforms don't verify over `GET`.
    fn verify_get(&self, query: &str) -> Option<String> {
        let _ = query;
        None
    }

    /// Most webhook platforms ack `200` and the reply is delivered out-of-band
    /// via [`WebhookAdapter::send_request`]. A few (Teams Outgoing Webhook,
    /// Google Chat, Twilio Voice) instead expect the reply **in the HTTP
    /// response body** — for those, return `true` so the route runs the turn
    /// inline and returns [`WebhookAdapter::sync_response`] rather than spawning
    /// a delivery.
    fn sync_reply(&self) -> bool {
        false
    }

    /// The longest message the platform takes, counted as it counts: a longer
    /// answer is sent in parts.
    fn max_text(&self) -> usize {
        4096
    }

    /// Whether the app shows markdown. Elsewhere an answer goes out as plain
    /// text, so nobody reads `**stars**`.
    fn markdown(&self) -> bool {
        false
    }

    /// Whether the platform reports Regent's own words back to it: a Trello
    /// comment comes in like anybody's, and answering it would never end.
    fn hears_itself(&self) -> bool {
        false
    }

    /// The HTTP response body carrying the reply for a [`sync_reply`] platform.
    /// Unused by the default (async, `send_request`) delivery path.
    ///
    /// [`sync_reply`]: WebhookAdapter::sync_reply
    fn sync_response(&self, reply: &str) -> SyncReply {
        SyncReply::Json(serde_json::json!({ "text": reply }))
    }

    /// Response when a [`sync_reply`] adapter parsed **no** user event (e.g.
    /// Twilio Voice's initial call, before any speech is captured). `None`
    /// (default) just acks `200`; Voice returns its greeting + a `<Gather>`.
    ///
    /// [`sync_reply`]: WebhookAdapter::sync_reply
    fn sync_idle_response(&self) -> Option<SyncReply> {
        None
    }
}

/// The ids of the messages in `body`, or its text where they have none.
pub(crate) fn ids_or_text(ids: &[(String, String)], body: &[u8]) -> Vec<String> {
    if ids.is_empty() {
        return vec![String::from_utf8_lossy(body).into_owned()];
    }
    ids.iter()
        .map(|(chat, id)| format!("{chat} {id}"))
        .collect()
}

/// File/media upload for a [`WebhookAdapter`]. Kept separate from the (pure,
/// sync) `WebhookAdapter` trait because uploads are inherently async,
/// multi-step (most platforms: upload media → send a message referencing it),
/// and need a live HTTP client. Only platforms with an upload/media API
/// implement it; the shared webhook executor injects its `reqwest::Client` so
/// adapters stay stateless (secrets only) and the request-building stays
/// unit-testable.
#[async_trait]
pub trait WebhookFileSender: Send + Sync {
    /// Uploads the local file at `path` to `chat_id` with an optional
    /// `caption`. `client` is the executor's shared HTTP client.
    async fn send_file(
        &self,
        client: &reqwest::Client,
        chat_id: &str,
        path: &Path,
        caption: &str,
    ) -> Result<(), GatewayError>;
}

/// Emoji reactions for a [`WebhookAdapter`], kept separate from the pure, sync
/// adapter trait for exactly the reasons [`WebhookFileSender`] is: the call is
/// async and needs a live client. It is also separate from `WebhookFileSender`
/// because the two are independently supported — Slack does both, LINE does
/// neither, and a platform should not have to fake one to offer the other.
///
/// `message_id` is `None` for "the message that started this turn"; the
/// implementation resolves it from the last inbound message seen in that chat.
#[async_trait]
pub trait WebhookReactor: Send + Sync {
    /// Puts `emoji` on a message in `chat_id`. `client` is the executor's
    /// shared HTTP client.
    async fn react(
        &self,
        client: &reqwest::Client,
        chat_id: &str,
        message_id: Option<&str>,
        emoji: &str,
    ) -> Result<(), GatewayError>;
}
