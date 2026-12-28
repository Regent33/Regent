//! Who a call can listen with: this computer, or a hosted
//! speech-to-text on the owner's key (more accurate, and the same key slots
//! and switching as the voices). The whole utterance goes in one request, so
//! a turn is never transcribed in pieces. API shapes checked against each
//! provider's docs on 2026-10-19.

use super::{CARTESIA_VERSION, valid_id};
use serde_json::Value;

/// The local listener, and the default.
pub const WHISPER: &str = "whisper";

/// One speech-to-text a call can use.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CallListener {
    pub id: &'static str,
    pub label: &'static str,
    /// Env var holding the key; `None` = runs on this computer.
    pub key_var: Option<&'static str>,
    /// Models offered, the first being the default.
    pub models: &'static [&'static str],
}

pub const CALL_LISTENERS: &[CallListener] = &[
    CallListener {
        id: WHISPER,
        label: "On this computer",
        key_var: None,
        // "auto" hears English with Parakeet where it can, the rest with
        // Whisper; "whisper" never uses or downloads Parakeet.
        models: &["auto", "whisper"],
    },
    CallListener {
        // Over gRPC, not HTTP (`riva_listen`); English only.
        id: "nvidia",
        label: "NVIDIA Parakeet (English)",
        key_var: Some("NVIDIA_API_KEY"),
        models: &["parakeet-tdt-0.6b-v2"],
    },
    CallListener {
        id: "groq",
        label: "Groq Whisper",
        key_var: Some("GROQ_API_KEY"),
        models: &["whisper-large-v3-turbo", "whisper-large-v3"],
    },
    CallListener {
        id: "openai",
        label: "OpenAI",
        key_var: Some("OPENAI_API_KEY"),
        // The other three end on 2027-02-26.
        models: &[
            "gpt-transcribe",
            "gpt-4o-transcribe",
            "gpt-4o-mini-transcribe",
            "whisper-1",
        ],
    },
    CallListener {
        id: "deepgram",
        label: "Deepgram Nova",
        key_var: Some("DEEPGRAM_API_KEY"),
        models: &["nova-3", "nova-2"],
    },
    CallListener {
        id: "elevenlabs",
        label: "ElevenLabs Scribe",
        key_var: Some("ELEVENLABS_API_KEY"),
        models: &["scribe_v2", "scribe_v1"],
    },
    CallListener {
        id: "cartesia",
        label: "Cartesia Ink",
        key_var: Some("CARTESIA_API_KEY"),
        models: &["ink-whisper"],
    },
    CallListener {
        id: "fish",
        label: "Fish Audio",
        key_var: Some("FISH_API_KEY"),
        models: &["transcribe-1-pro", "transcribe-1"],
    },
];

#[must_use]
pub fn call_listener(id: &str) -> Option<&'static CallListener> {
    let id = id.trim().to_ascii_lowercase();
    CALL_LISTENERS.iter().find(|p| p.id == id)
}

/// The hosted listener ids, for messages.
#[must_use]
pub fn hosted_listener_ids() -> String {
    let ids: Vec<&str> = CALL_LISTENERS
        .iter()
        .filter(|p| p.key_var.is_some())
        .map(|p| p.id)
        .collect();
    ids.join(", ")
}

/// How the WAV travels.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ListenBody {
    /// The WAV itself, `content-type: audio/wav`.
    Raw,
    /// A multipart form: the WAV under `file_field`, then these fields.
    Form {
        file_field: &'static str,
        fields: Vec<(&'static str, String)>,
    },
}

/// One transcription request, ready to send with the WAV.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ListenRequest {
    pub url: String,
    pub headers: Vec<(&'static str, String)>,
    pub body: ListenBody,
}

/// A language hint safe in a URL and a form: two or three letters, maybe a
/// region (`en`, `fil`, `en-US`). Anything else, or "auto", means detect.
fn language(hint: Option<&str>) -> Option<&str> {
    let hint = hint?.trim();
    let (lang, region) = hint.split_once('-').unwrap_or((hint, "US"));
    let ok = (2..=3).contains(&lang.len())
        && lang.chars().all(|c| c.is_ascii_alphabetic())
        && region.len() == 2
        && region.chars().all(|c| c.is_ascii_alphabetic());
    ok.then_some(hint)
}

/// Transcribe one utterance (a 16-bit mono WAV) with `model`.
pub fn listen_request(
    provider: &str,
    key: &str,
    model: &str,
    hint: Option<&str>,
) -> Result<ListenRequest, String> {
    if !valid_id(model) {
        return Err(format!("\"{model}\" isn't a model id"));
    }
    let lang = language(hint);
    // ISO 639-1 for the form fields that take only the language.
    let short = lang.map(|l| l.split('-').next().unwrap_or(l).to_ascii_lowercase());
    let bearer = vec![("authorization", format!("Bearer {key}"))];
    let form = |file_field, mut fields: Vec<(&'static str, String)>, lang_field| {
        if let Some(l) = &short {
            fields.push((lang_field, l.clone()));
        }
        ListenBody::Form { file_field, fields }
    };
    let (url, headers, body) = match provider {
        "groq" | "openai" => {
            let host = if provider == "groq" {
                "https://api.groq.com/openai/v1"
            } else {
                "https://api.openai.com/v1"
            };
            // `gpt-transcribe` always answers in JSON and takes a list of languages.
            let newer = model == "gpt-transcribe";
            let mut fields = vec![("model", model.to_owned())];
            if !newer {
                fields.push(("response_format", "json".to_owned()));
            }
            let lang_field = if newer { "languages[]" } else { "language" };
            (
                format!("{host}/audio/transcriptions"),
                bearer,
                form("file", fields, lang_field),
            )
        }
        "deepgram" => {
            let lang = short
                .as_deref()
                .map_or("detect_language=true".to_owned(), |l| {
                    format!("language={l}")
                });
            (
                format!(
                    "https://api.deepgram.com/v1/listen?model={model}&smart_format=true&{lang}"
                ),
                vec![
                    ("authorization", format!("Token {key}")),
                    ("content-type", "audio/wav".to_owned()),
                ],
                ListenBody::Raw,
            )
        }
        "elevenlabs" => {
            let fields = vec![
                ("model_id", model.to_owned()),
                ("tag_audio_events", "false".to_owned()),
            ];
            let headers = vec![("xi-api-key", key.to_owned())];
            (
                "https://api.elevenlabs.io/v1/speech-to-text".to_owned(),
                headers,
                form("file", fields, "language_code"),
            )
        }
        "cartesia" => {
            let mut headers = bearer;
            headers.push(("cartesia-version", CARTESIA_VERSION.to_owned()));
            let fields = vec![("model", model.to_owned())];
            (
                "https://api.cartesia.ai/stt".to_owned(),
                headers,
                form("file", fields, "language"),
            )
        }
        "fish" => {
            // Fish picks the model by header.
            let mut headers = bearer;
            headers.push(("model", model.to_owned()));
            let fields = vec![("ignore_timestamps", "true".to_owned())];
            (
                "https://api.fish.audio/v1/asr".to_owned(),
                headers,
                form("audio", fields, "language"),
            )
        }
        other => return Err(format!("{other} isn't a hosted call listener")),
    };
    Ok(ListenRequest { url, headers, body })
}

/// The transcript in a reply: Deepgram's first alternative, everyone else's
/// `text`.
#[must_use]
pub fn parse_transcript(provider: &str, body: &Value) -> Option<String> {
    let text = if provider == "deepgram" {
        body.pointer("/results/channels/0/alternatives/0/transcript")
    } else {
        body.get("text")
    };
    text.and_then(Value::as_str).map(|t| t.trim().to_owned())
}

#[cfg(test)]
#[path = "tests/listen.rs"]
mod tests;
