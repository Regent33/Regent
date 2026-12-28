//! The HTTP requests a hosted voice is spoken and listed with. NVIDIA speaks
//! gRPC instead (`riva`).

use super::{CALL_SAMPLE_RATE, CARTESIA_VERSION, valid_id};
use serde_json::{Value, json};

/// One HTTP request to a hosted voice, ready to send.
#[derive(Debug, Clone, PartialEq)]
pub struct HostedRequest {
    pub method: &'static str,
    pub url: String,
    pub headers: Vec<(&'static str, String)>,
    pub body: Option<Value>,
}

fn auth(provider: &str, key: &str) -> Vec<(&'static str, String)> {
    match provider {
        "elevenlabs" => vec![("xi-api-key", key.to_owned())],
        "cartesia" => vec![
            ("authorization", format!("Bearer {key}")),
            ("cartesia-version", CARTESIA_VERSION.to_owned()),
        ],
        "deepgram" => vec![("authorization", format!("Token {key}"))],
        _ => vec![("authorization", format!("Bearer {key}"))],
    }
}

/// Speak `text` with `voice` on `model`; raw 16-bit PCM at
/// [`CALL_SAMPLE_RATE`] comes back.
pub fn speak_request(
    provider: &str,
    key: &str,
    voice: &str,
    model: &str,
    text: &str,
) -> Result<HostedRequest, String> {
    if !valid_id(voice) {
        return Err(format!("\"{voice}\" isn't a voice id"));
    }
    if !valid_id(model) {
        return Err(format!("\"{model}\" isn't a model id"));
    }
    let mut headers = auth(provider, key);
    headers.push(("content-type", "application/json".to_owned()));
    let rate = CALL_SAMPLE_RATE;
    let (url, body) = match provider {
        "elevenlabs" => (
            format!("https://api.elevenlabs.io/v1/text-to-speech/{voice}?output_format=pcm_{rate}"),
            json!({"text": text, "model_id": model}),
        ),
        "cartesia" => (
            "https://api.cartesia.ai/tts/bytes".to_owned(),
            json!({
                "model_id": model,
                "transcript": text,
                "voice": {"id": voice},
                "output_format": {"container": "raw", "encoding": "pcm_s16le", "sample_rate": rate},
            }),
        ),
        "fish" => {
            // Fish picks the model by header.
            headers.push(("model", model.to_owned()));
            (
                "https://api.fish.audio/v1/tts".to_owned(),
                json!({"text": text, "reference_id": voice, "format": "pcm",
                       "sample_rate": rate, "latency": "balanced"}),
            )
        }
        // The Aura voice is the model; `container=none` drops the WAV header.
        "deepgram" => (
            format!(
                "https://api.deepgram.com/v1/speak?model={voice}&encoding=linear16&sample_rate={rate}&container=none"
            ),
            json!({"text": text}),
        ),
        // OpenAI's `pcm` is always 24 kHz 16-bit mono, no header.
        "openai" => (
            "https://api.openai.com/v1/audio/speech".to_owned(),
            json!({"model": model, "input": text, "voice": voice, "response_format": "pcm"}),
        ),
        other => {
            return Err(format!(
                "{other} isn't a hosted call voice spoken over HTTP"
            ));
        }
    };
    Ok(HostedRequest {
        method: "POST",
        url,
        headers,
        body: Some(body),
    })
}

/// One voice's own details (its gender among them), where the provider has
/// such a request: Cartesia and ElevenLabs. Free: no credit is spent.
#[must_use]
pub fn voice_info_request(provider: &str, key: &str, voice: &str) -> Option<HostedRequest> {
    if !valid_id(voice) {
        return None;
    }
    let url = match provider {
        "cartesia" => format!("https://api.cartesia.ai/voices/{voice}"),
        "elevenlabs" => format!("https://api.elevenlabs.io/v1/voices/{voice}"),
        _ => return None,
    };
    Some(HostedRequest {
        method: "GET",
        url,
        headers: auth(provider, key),
        body: None,
    })
}

/// The requests that list a provider's voices, up to 100 each. Fish lists
/// the account's own voices, then its most used public ones. None for a
/// fixed list ([`super::fixed_voices`]).
pub fn list_requests(provider: &str, key: &str) -> Result<Vec<HostedRequest>, String> {
    let urls: &[&str] = match provider {
        "elevenlabs" => &["https://api.elevenlabs.io/v2/voices?page_size=100"],
        "cartesia" => &["https://api.cartesia.ai/voices?limit=100"],
        "fish" => &[
            "https://api.fish.audio/model?self=true&page_size=100",
            "https://api.fish.audio/model?page_size=50&sort_by=score",
        ],
        "deepgram" => &["https://api.deepgram.com/v1/models"],
        "openai" => &[],
        other => return Err(format!("{other} has no voice list over HTTP")),
    };
    Ok(urls
        .iter()
        .map(|url| HostedRequest {
            method: "GET",
            url: (*url).to_owned(),
            headers: auth(provider, key),
            body: None,
        })
        .collect())
}

/// [`speak_request`] for a call, which plays the sound while it is still being
/// made. Fish, Deepgram and OpenAI send any reply that way. Cartesia sends
/// events with the sound in them, the others the raw samples.
pub fn stream_request(
    provider: &str,
    key: &str,
    voice: &str,
    model: &str,
    text: &str,
) -> Result<HostedRequest, String> {
    let mut req = speak_request(provider, key, voice, model, text)?;
    match provider {
        "elevenlabs" => {
            let whole = format!("/{voice}?");
            req.url = req.url.replacen(&whole, &format!("/{voice}/stream?"), 1);
        }
        "cartesia" => {
            req.url = "https://api.cartesia.ai/tts/sse".into();
            req.headers.push(("accept", "text/event-stream".into()));
            if let Some(body) = req.body.as_mut() {
                body["voice"] = json!(voice);
            }
        }
        _ => {}
    }
    Ok(req)
}

/// A provider's own host, to open a connection to it before it is needed. No
/// key goes along. `None`: not spoken with over HTTP.
#[must_use]
pub fn home(provider: &str) -> Option<&'static str> {
    Some(match provider {
        "elevenlabs" => "https://api.elevenlabs.io/",
        "cartesia" => "https://api.cartesia.ai/",
        "fish" => "https://api.fish.audio/",
        "deepgram" => "https://api.deepgram.com/",
        "openai" => "https://api.openai.com/",
        "groq" => "https://api.groq.com/",
        _ => return None,
    })
}
