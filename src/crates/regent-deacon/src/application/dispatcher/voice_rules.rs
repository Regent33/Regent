//! What `voice.set` accepts for the local speech engines. Split from
//! `voice_set_ops.rs` (file-size rule): both values end up in `.env` and in a
//! download path, so they are checked at the trust boundary.

/// A whisper size becomes a download URL segment + a directory name, so it
/// must stay a plain release-name token (e.g. `small`, `medium.en`, `large-v3`).
pub(super) fn valid_whisper_size(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 32
        && s.chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_'))
}

/// A whisper language pin is an ISO 639-1 code (`en`, `zh`, `ja`) fed straight
/// to sherpa's recognizer, or empty for auto-detect. Guard the trust boundary:
/// accept only empty or 2–3 ascii letters so a hand-edited call can't inject
/// arbitrary text into `.env`.
pub(super) fn valid_whisper_lang(s: &str) -> bool {
    s.is_empty() || ((2..=3).contains(&s.len()) && s.chars().all(|c| c.is_ascii_lowercase()))
}

#[cfg(test)]
#[path = "tests/voice_rules.rs"]
mod tests;
