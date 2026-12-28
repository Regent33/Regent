//! What comes back from a hosted voice: audio, or why it refused.

use serde_json::Value;

/// Why a hosted voice refused, in words, with its own short message. `key` is
/// masked out of that message in case a provider ever echoes it.
#[must_use]
pub fn refusal(label: &str, status: u16, body: &str, key: &str) -> String {
    let parsed: Option<Value> = serde_json::from_str(body).ok();
    let message = parsed
        .as_ref()
        .and_then(|v| {
            [
                v.pointer("/detail/message"),
                v.pointer("/error/message"),
                v.get("message"),
                v.get("err_msg"),
                v.get("error"),
                v.get("detail"),
            ]
            .into_iter()
            .flatten()
            .find_map(Value::as_str)
        })
        .unwrap_or("")
        .trim();
    let mut message: String = message.chars().take(160).collect();
    if !key.is_empty() {
        message = message.replace(key, "…");
    }
    let why = match status {
        401 | 403 => "refused the key",
        402 if message.contains("upgrade your subscription") => {
            "keeps this voice for its paid plans"
        }
        402 => "says the account is out of credit",
        404 => "doesn't know that voice",
        400 | 422 => "didn't accept the request",
        429 => "is limiting requests",
        500.. => "is having trouble",
        _ => "answered with an error",
    };
    if message.is_empty() {
        format!("{label} {why} (HTTP {status})")
    } else {
        format!("{label} {why} (HTTP {status}): {message}")
    }
}

/// The samples in a reply: raw PCM as is, or a WAV's `data` chunk, should a
/// provider wrap it after all.
#[must_use]
pub fn pcm_body(bytes: &[u8]) -> &[u8] {
    if !bytes.starts_with(b"RIFF") {
        return bytes;
    }
    bytes
        .windows(4)
        .position(|w| w == b"data")
        .and_then(|i| bytes.get(i + 8..))
        .unwrap_or(bytes)
}

/// Little-endian 16-bit samples from raw PCM bytes (an odd last byte is
/// dropped).
#[must_use]
pub fn pcm16le(bytes: &[u8]) -> Vec<i16> {
    pcm_body(bytes)
        .as_chunks::<2>()
        .0
        .iter()
        .map(|b| i16::from_le_bytes([b[0], b[1]]))
        .collect()
}
