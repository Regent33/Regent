//! Twilio **Voice** adapter — a speech IVR over the same webhook shape as SMS.
//! Twilio POSTs `application/x-www-form-urlencoded` call events signed with
//! `X-Twilio-Signature` (URL + params; see [`super::twilio`]). The reply is
//! **TwiML** (XML) returned synchronously: we `<Say>` the agent's text and then
//! `<Gather input="speech">` to capture the caller's next utterance — Twilio's
//! built-in speech recognition transcribes it and POSTs `SpeechResult` back to
//! the same URL, so the whole call is one session keyed by `CallSid`. No
//! external STT/TTS service is needed.

use crate::domain::contracts::{
    SendAuth, SendBody, SendRequest, SyncReply, WebhookAdapter, WebhookRequest,
};
use crate::domain::entities::{MessageEvent, OutboundMessage};
use crate::domain::errors::GatewayError;

pub struct TwilioVoiceAdapter {
    auth_token: String,
    /// Spoken on the initial call, before any speech is captured.
    greeting: String,
}

impl TwilioVoiceAdapter {
    #[must_use]
    pub fn new(auth_token: impl Into<String>, greeting: impl Into<String>) -> Self {
        Self {
            auth_token: auth_token.into(),
            greeting: greeting.into(),
        }
    }
}

/// Escapes the five XML entities so an agent reply is safe inside `<Say>`.
fn xml_escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}

/// What the question's time (in milliseconds) stands behind in the address.
const ASKED_AT: &str = "?asked=";

/// `<Say>` the text, then `<Gather>` the caller's next speech, which comes back
/// to this address with the time in it (`marks`).
fn twiml(say: &str) -> String {
    let now = chrono::Utc::now().timestamp_millis();
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?><Response><Say>{}</Say>\
         <Gather input=\"speech\" speechTimeout=\"auto\" \
         action=\"twilio_voice{ASKED_AT}{now}\"/></Response>",
        xml_escape(say)
    )
}

impl WebhookAdapter for TwilioVoiceAdapter {
    fn platform(&self) -> &str {
        "twilio_voice"
    }

    /// Twilio signs the URL + params, not the body alone — deny the body-only
    /// path (the route uses `verify_request`).
    fn verify(&self, _body: &[u8], _signature: Option<&str>, _timestamp: Option<&str>) -> bool {
        false
    }

    fn verify_request(&self, request: &WebhookRequest<'_>) -> bool {
        super::twilio::verify_signature(&self.auth_token, request)
    }

    fn parse_webhook(&self, body: &[u8]) -> Result<Vec<MessageEvent>, GatewayError> {
        let mut call_sid = None;
        let mut speech = None;
        for (key, value) in form_urlencoded::parse(body) {
            match key.as_ref() {
                "CallSid" => call_sid = Some(value.into_owned()),
                "SpeechResult" => speech = Some(value.into_owned()),
                _ => {}
            }
        }
        // No transcription yet (initial call / non-speech callback): the route
        // falls back to `sync_idle_response` (the greeting + a `<Gather>`).
        let (Some(call_sid), Some(text)) = (call_sid, speech) else {
            return Ok(Vec::new());
        };
        if text.trim().is_empty() {
            return Ok(Vec::new());
        }
        Ok(vec![MessageEvent {
            platform: "twilio_voice".to_owned(),
            chat_id: call_sid.clone(),
            user_id: call_sid,
            text,
            private: true,
        }])
    }

    fn send_request(&self, _message: &OutboundMessage) -> SendRequest {
        // Voice replies synchronously as TwiML (see `sync_reply`); the route
        // never calls this for this adapter.
        SendRequest {
            url: String::new(),
            auth: SendAuth::None,
            body: SendBody::Json(serde_json::Value::Null),
        }
    }

    /// Nothing Twilio sends has a time in it, and somebody may say "yes" twice
    /// in a call. The address each answer goes to is signed, so the time of the
    /// question is in there.
    fn marks(&self, request: &WebhookRequest<'_>) -> Vec<String> {
        vec![super::twilio::signed_text(request)]
    }

    fn written_at(&self, request: &WebhookRequest<'_>) -> Option<u64> {
        let (_, asked) = request.url.rsplit_once(ASKED_AT)?;
        Some(asked.parse::<u64>().ok()? / 1000)
    }

    /// Regent's answer is spoken first, and then somebody thinks about it.
    fn tries_for(&self) -> u64 {
        60 * 60
    }

    fn signature_header(&self) -> Option<&str> {
        Some("x-twilio-signature")
    }

    fn sync_reply(&self) -> bool {
        true
    }

    fn sync_response(&self, reply: &str) -> SyncReply {
        SyncReply::Xml(twiml(reply))
    }

    fn sync_idle_response(&self) -> Option<SyncReply> {
        Some(SyncReply::Xml(twiml(&self.greeting)))
    }
}

#[cfg(test)]
#[path = "twilio_voice_tests.rs"]
mod tests;
