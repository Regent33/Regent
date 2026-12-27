//! The only way state reaches Jev.
//!
//! [`SafeState`] has private fields and one constructor, [`StateBuilder::build`],
//! so nothing can hand the wire a raw `serde_json::Value`. Every text field is
//! cleaned the same way before it counts: invisible and control characters out
//! (hidden-text injections), home paths shortened to `~`, then
//! `regent_kernel::redact_secrets` (known key shapes, credential positions,
//! and this process's own key values), then cut to the field's character cap.
//! Redaction runs BEFORE the cut, so a key sliced in half can't survive as an
//! unrecognizable fragment. Third-party text must sit under an `untrusted_*`
//! key, so a question can name it as data rather than as the user speaking.

use regent_kernel::{is_invisible_or_control, redact_secrets};
use serde_json::{Map, Value};
use sha2::{Digest, Sha256};

pub const UNTRUSTED_PREFIX: &str = "untrusted_";

#[derive(Debug, Clone, PartialEq)]
pub struct SafeState {
    json: Value,
    bytes: usize,
    fields: Vec<&'static str>,
    sha256: String,
}

impl SafeState {
    #[must_use]
    pub fn json(&self) -> &Value {
        &self.json
    }

    /// Serialized size — what is actually sent.
    #[must_use]
    pub fn bytes(&self) -> usize {
        self.bytes
    }

    /// Field names only: the ledger's egress record, never the content.
    #[must_use]
    pub fn fields(&self) -> &[&'static str] {
        &self.fields
    }

    /// Hex SHA-256 of the serialized state: the cache key and the ledger's
    /// content-free fingerprint.
    #[must_use]
    pub fn sha256(&self) -> &str {
        &self.sha256
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StateError {
    /// Third-party text offered under a key that doesn't say so.
    NotUntrustedKey(&'static str),
    /// Trusted text offered under an `untrusted_*` key.
    MisleadingKey(&'static str),
    Duplicate(&'static str),
    TooLarge {
        bytes: usize,
        cap: usize,
    },
}

pub struct StateBuilder {
    cap: usize,
    fields: Map<String, Value>,
    names: Vec<&'static str>,
    error: Option<StateError>,
}

impl StateBuilder {
    #[must_use]
    pub fn new(cap_bytes: usize) -> Self {
        Self {
            cap: cap_bytes,
            fields: Map::new(),
            names: Vec::new(),
            error: None,
        }
    }

    /// The owner's own words (their message, their question).
    #[must_use]
    pub fn text(self, field: &'static str, value: &str, max_chars: usize) -> Self {
        if field.starts_with(UNTRUSTED_PREFIX) {
            return self.fail(StateError::MisleadingKey(field));
        }
        self.put(field, Value::String(clean(value, max_chars)))
    }

    /// Text someone else wrote: a group message, a web page, screen text.
    #[must_use]
    pub fn untrusted(self, field: &'static str, value: &str, max_chars: usize) -> Self {
        if !field.starts_with(UNTRUSTED_PREFIX) {
            return self.fail(StateError::NotUntrustedKey(field));
        }
        self.put(field, Value::String(clean(value, max_chars)))
    }

    /// A boolean code already knows: no text, nothing to redact.
    #[must_use]
    pub fn flag(self, field: &'static str, value: bool) -> Self {
        self.put(field, Value::Bool(value))
    }

    /// The cleaned state, or the first problem — which falls back, never sends.
    pub fn build(self) -> Result<SafeState, StateError> {
        if let Some(error) = self.error {
            return Err(error);
        }
        let json = Value::Object(self.fields);
        let raw = serde_json::to_vec(&json).unwrap_or_default();
        if raw.len() > self.cap {
            return Err(StateError::TooLarge {
                bytes: raw.len(),
                cap: self.cap,
            });
        }
        Ok(SafeState {
            bytes: raw.len(),
            sha256: hex::encode(Sha256::digest(&raw)),
            json,
            fields: self.names,
        })
    }

    fn put(mut self, field: &'static str, value: Value) -> Self {
        if self.fields.contains_key(field) {
            return self.fail(StateError::Duplicate(field));
        }
        self.fields.insert(field.to_owned(), value);
        self.names.push(field);
        self
    }

    fn fail(mut self, error: StateError) -> Self {
        self.error.get_or_insert(error);
        self
    }
}

fn clean(value: &str, max_chars: usize) -> String {
    let visible: String = value
        .chars()
        .filter(|c| !is_invisible_or_control(*c))
        .collect();
    redact_secrets(&shorten_home(&visible))
        .chars()
        .take(max_chars)
        .collect()
}

/// `C:\Users\ana\notes.txt` → `~\notes.txt`: the account name is not the
/// question's business.
fn shorten_home(text: &str) -> String {
    let home = std::env::var("USERPROFILE")
        .or_else(|_| std::env::var("HOME"))
        .unwrap_or_default();
    shorten_home_in(text, &home)
}

/// Pure core of [`shorten_home`]. Either separator style and any ASCII case
/// (Windows paths are case-insensitive: `c:\users\ana` is the same folder),
/// and only where the home path ENDS at a boundary, so `C:\Users\ana` never
/// eats the front of `C:\Users\anabel`.
pub(crate) fn shorten_home_in(text: &str, home: &str) -> String {
    let home = home.trim_end_matches(['/', '\\']);
    // "/" or "C:\" as home would turn every path into noise.
    if home.len() < 4 {
        return text.to_owned();
    }
    // Byte-for-byte the same lengths as the originals (ASCII-only changes),
    // so an index into `hay` is an index into `text`.
    let norm = |s: &str| s.replace('\\', "/").to_ascii_lowercase();
    let (hay, needle) = (norm(text), norm(home));
    let mut out = String::with_capacity(text.len());
    let (mut copied, mut from) = (0, 0);
    while let Some(pos) = hay[from..].find(&needle) {
        let start = from + pos;
        let end = start + needle.len();
        let boundary = hay[end..]
            .chars()
            .next()
            .is_none_or(|c| !(c.is_alphanumeric() || matches!(c, '_' | '-' | '.')));
        if boundary {
            out.push_str(&text[copied..start]);
            out.push('~');
            copied = end;
            from = end;
        } else {
            from = start + hay[start..].chars().next().map_or(1, char::len_utf8);
        }
    }
    out.push_str(&text[copied..]);
    out
}

#[cfg(test)]
#[path = "tests/safe_state.rs"]
mod tests;
