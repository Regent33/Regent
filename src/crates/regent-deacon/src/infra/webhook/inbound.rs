//! The inbound POST handler: pairing, gating, session routing, and the
//! sync-reply rendering. Split from `webhook.rs` (file-size rule).

use super::*;

pub(super) async fn handle(
    State(state): State<WebhookState>,
    Path(platform): Path<String>,
    uri: axum::http::Uri,
    headers: HeaderMap,
    body: Bytes,
) -> Response {
    let Some(adapter) = state.registry.get(&platform).cloned() else {
        return StatusCode::NOT_FOUND.into_response();
    };
    let header = |name: Option<&str>| -> Option<String> {
        name.and_then(|n| headers.get(n))
            .and_then(|v| v.to_str().ok())
            .map(ToOwned::to_owned)
    };
    let signature = header(adapter.signature_header());
    let timestamp = header(adapter.timestamp_header());
    let nonce = header(adapter.nonce_header());

    // Reconstruct the full public URL (HTTP/1.1 request targets are origin-form,
    // so scheme/host live in proxy headers). Only URL-signing schemes (Twilio)
    // read it; body-only adapters ignore it via the default `verify_request`.
    let scheme = header(Some("x-forwarded-proto")).unwrap_or_else(|| "https".to_owned());
    let host = header(Some("x-forwarded-host"))
        .or_else(|| header(Some("host")))
        .unwrap_or_default();
    let path_and_query = uri
        .path_and_query()
        .map_or_else(|| uri.path(), |pq| pq.as_str());
    let url = format!("{scheme}://{host}{path_and_query}");

    let request = WebhookRequest {
        url: &url,
        body: body.as_ref(),
        signature: signature.as_deref(),
        timestamp: timestamp.as_deref(),
        nonce: nonce.as_deref(),
    };
    if !adapter.verify_request(&request) {
        return StatusCode::UNAUTHORIZED.into_response();
    }
    let written = adapter.written_at(&request);
    if written.is_some_and(|at| !is_since(at, adapter.tries_for())) {
        tracing::warn!(
            platform,
            "an old message was refused: a recording, or this computer's clock is wrong"
        );
        return StatusCode::UNAUTHORIZED.into_response();
    }
    // Endpoint-verification handshake (Feishu/Slack url_verification, WeChat
    // echostr): authenticated above, answered here before any turn runs.
    if let Some(reply) = adapter.handshake(&body) {
        return render_sync(reply);
    }
    let events = match adapter.parse_webhook(&body) {
        Ok(events) => events,
        Err(error) => {
            tracing::warn!(%error, platform, "webhook parse failed");
            return StatusCode::BAD_REQUEST.into_response();
        }
    };

    // Nothing new in it: somebody sends a recorded one, or the platform itself
    // tries again (when an answer was slow; Slack reports a mention twice).
    if !events.is_empty() && !(state.seen).is_new(&platform, &adapter.marks(&request), written) {
        return StatusCode::OK.into_response();
    }
    // Remember what a later "react to that" means, from the SAME verified body
    // the events came from. Recorded before authorization on purpose: an
    // unauthorized sender never reaches a turn, so nothing can read this, and
    // ordering it here keeps one call site instead of one per early return.
    for (chat, id) in adapter.inbound_message_ids(&body) {
        super::last_inbound::remember(&platform, &chat, id);
    }

    // Sync-response platforms (Teams, Twilio Voice, …) expect the reply in the
    // HTTP response body: run the single turn inline and return it.
    if adapter.sync_reply() {
        let Some(event) = events.into_iter().next() else {
            // No user utterance yet (e.g. Voice's initial call): the adapter may
            // still owe a response (greeting + prompt), else just ack.
            return match adapter.sync_idle_response() {
                Some(reply) => render_sync(reply),
                None => StatusCode::OK.into_response(),
            };
        };
        return match answer(&state, &*adapter, &platform, event).await {
            Some(reply) => render_sync(adapter.sync_response(&one_message(&*adapter, &reply))),
            None => StatusCode::OK.into_response(),
        };
    }

    // Otherwise ack fast; run turns + deliver replies off the request path.
    tokio::spawn(async move {
        for event in events {
            let chat_id = event.chat_id.clone();
            if adapter.hears_itself()
                && super::last_inbound::is_own(&platform, &chat_id, &event.text)
            {
                continue;
            }
            let Some(text) = answer(&state, &*adapter, &platform, event).await else {
                continue;
            };
            // The error names no address: some carry their token in it.
            if let Err(error) = say(&state.client, &*adapter, &chat_id, &text).await {
                tracing::warn!(%error, platform, "the answer could not be delivered");
            }
        }
    });
    StatusCode::OK.into_response()
}

/// An answer that has to fit in one message. What is cut off is said to be.
fn one_message(adapter: &dyn WebhookAdapter, reply: &str) -> String {
    const MORE: &str = "\n\n(There is more. Ask me to go on.)";
    let mut parts = for_app(reply, adapter.markdown(), adapter.max_text() - MORE.len());
    let first = parts.swap_remove(0);
    if parts.is_empty() {
        first
    } else {
        first + MORE
    }
}

/// What to say to `event`: a command's answer, the turn's reply, or why there
/// was none. `None` says nothing.
async fn answer(
    state: &WebhookState,
    adapter: &dyn WebhookAdapter,
    platform: &str,
    event: MessageEvent,
) -> Option<String> {
    let user_key = format!("{platform}:{}", event.user_id);
    let role = match admit(&state.auth, &state.rate, &user_key, &event.text) {
        // Anybody could have written these words in the owner's name.
        Ok(_) if !adapter.proves_words() => Role::Guest,
        Ok(role) => role,
        Err(reply) => return reply,
    };
    // One continuous session per platform conversation, and per role in it.
    let key = conversation_for(role, format!("{platform}:{}", event.chat_id));
    // Before the queue: `/stop` has to get past the turn it stops.
    let service = state.service.as_ref();
    let here = (&*key, event.private);
    if let Some(reply) = command(service, &state.auth, role, &user_key, here, &event.text).await {
        return Some(reply);
    }
    // Bounds a burst of messages for ONE conversation — a live turn plus a
    // couple of queued follow-ups is fine; beyond that, a stated reply instead
    // of piling up another blocked task with no ceiling.
    let Some(_slot) = state.queue.try_enter(&key) else {
        return Some(QUEUE_FULL_MSG.to_owned());
    };
    let outcome = service.chat_keyed(&key, event.text).await;
    if let Err(error) = &outcome {
        tracing::warn!(%error, platform, "webhook turn failed");
    }
    Some(turn_reply(outcome.map(|chat| chat.reply)))
}

/// Renders a sync-reply body with the matching `Content-Type` (JSON for
/// Teams/Google Chat, `text/xml` TwiML for Twilio Voice).
pub(super) fn render_sync(reply: SyncReply) -> Response {
    match reply {
        SyncReply::Json(value) => (StatusCode::OK, Json(value)).into_response(),
        SyncReply::Xml(body) => (
            StatusCode::OK,
            [(axum::http::header::CONTENT_TYPE, "text/xml; charset=utf-8")],
            body,
        )
            .into_response(),
    }
}
