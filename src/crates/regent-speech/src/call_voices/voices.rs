//! The voices to pick from: read from a provider's list reply, or a fixed
//! list for providers that have no list endpoint.

use super::valid_id;
use serde_json::{Value, json};

/// One voice to pick from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VoiceInfo {
    pub id: String,
    pub name: String,
    /// Accent, gender and kind, as the provider labels them.
    pub detail: String,
}

impl VoiceInfo {
    #[must_use]
    pub fn to_json(&self) -> Value {
        json!({"id": self.id, "name": self.name, "detail": self.detail})
    }
}

/// OpenAI's built-in voices (no list endpoint); the last four aren't on the
/// `tts-1` models. Checked 2026-10-19.
const OPENAI_VOICES: &[&str] = &[
    "marin", "cedar", "alloy", "ash", "coral", "echo", "fable", "nova", "onyx", "sage", "shimmer",
    "ballad", "verse",
];

/// A provider's voices that come from no request.
#[must_use]
pub fn fixed_voices(provider: &str) -> Vec<VoiceInfo> {
    if provider != "openai" {
        return Vec::new();
    }
    OPENAI_VOICES
        .iter()
        .map(|id| VoiceInfo {
            id: (*id).to_owned(),
            name: format!("{}{}", id[..1].to_ascii_uppercase(), &id[1..]),
            detail: match *id {
                "marin" | "cedar" => "best quality · gpt-4o-mini-tts".to_owned(),
                "ballad" | "verse" => "gpt-4o-mini-tts".to_owned(),
                _ => String::new(),
            },
        })
        .collect()
}

fn text(v: Option<&Value>, k: &str) -> String {
    v.and_then(|v| v.get(k))
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim()
        .to_owned()
}

/// A list of strings, joined: Fish's and Deepgram's `languages`.
fn joined(v: &Value, k: &str) -> String {
    let all = v.get(k).and_then(Value::as_array).into_iter().flatten();
    all.filter_map(Value::as_str).collect::<Vec<_>>().join("/")
}

/// Voices from a list reply: ElevenLabs' `voices[]`, Cartesia's `data[]`,
/// Fish's `items[]`, Deepgram's `tts[]`. Ids that couldn't be used safely
/// are left out.
#[must_use]
pub fn parse_voices(provider: &str, body: &Value) -> Vec<VoiceInfo> {
    let list = match provider {
        "elevenlabs" => "voices",
        "fish" => "items",
        "deepgram" => "tts",
        _ => "data",
    };
    let voices = body
        .get(list)
        .and_then(Value::as_array)
        .into_iter()
        .flatten();
    voices
        .filter_map(|v| {
            let (id, name, parts) = match provider {
                "elevenlabs" => {
                    let labels = v.get("labels");
                    // ElevenLabs calls its default voices that, and takes them away.
                    let kind = match text(Some(v), "category") {
                        kind if kind == "premade" => "until 31 Dec".to_owned(),
                        kind => kind,
                    };
                    let mut accent = text(labels, "accent");
                    if let Some(first) = accent.get_mut(..1) {
                        first.make_ascii_uppercase();
                    }
                    let parts = [accent, text(labels, "gender"), kind];
                    (text(Some(v), "voice_id"), text(Some(v), "name"), parts)
                }
                "fish" => {
                    let about: String = text(Some(v), "description").chars().take(60).collect();
                    let parts = [joined(v, "languages"), text(Some(v), "visibility"), about];
                    (text(Some(v), "_id"), text(Some(v), "title"), parts)
                }
                "deepgram" => {
                    let meta = v.get("metadata");
                    let parts = [
                        text(meta, "accent"),
                        text(meta, "age"),
                        joined(v, "languages"),
                    ];
                    (
                        text(Some(v), "canonical_name"),
                        text(Some(v), "name"),
                        parts,
                    )
                }
                _ => {
                    let about: String = text(Some(v), "description").chars().take(60).collect();
                    let parts = [text(Some(v), "gender"), text(Some(v), "language"), about];
                    (text(Some(v), "id"), text(Some(v), "name"), parts)
                }
            };
            if !valid_id(&id) {
                return None;
            }
            let detail: Vec<String> = parts.into_iter().filter(|p| !p.is_empty()).collect();
            Some(VoiceInfo {
                name,
                id,
                detail: detail.join(" · "),
            })
        })
        .collect()
}
