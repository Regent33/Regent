//! A key the owner types never reaches a model. It is taken out of the message
//! first, and the model gets a number for it, the beginning of its hash. With
//! that number `manage_keys` and `connectors.add` find the key again. It lies in
//! this program's memory alone, for half an hour, and in no chat and no log.

use sha2::{Digest, Sha256};
use std::sync::{Mutex, OnceLock, PoisonError};
use std::time::{Duration, Instant};

const FOR: Duration = Duration::from_secs(30 * 60);
const MOST: usize = 20;

struct Kept {
    number: String,
    key: String,
    since: Instant,
}

static KEPT: Mutex<Vec<Kept>> = Mutex::new(Vec::new());

/// `text` as a model may read it.
#[must_use]
pub fn keep_keys_back(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut done = 0;
    for at in regent_kernel::keys_in(text) {
        out.push_str(&text[done..at.start]);
        let key = &text[at.clone()];
        out.push_str(&format!(
            "[key {}: Regent kept it from you. To save it, give this number to manage_keys as the \
             value, or to connectors.add as the key]",
            keep(key)
        ));
        done = at.end;
    }
    out.push_str(&text[done..]);
    out
}

fn keep(key: &str) -> String {
    let number = number(key);
    // Whatever a tool or a log says from now on, the key isn't in it.
    regent_kernel::hide_token(key);
    let mut kept = KEPT.lock().unwrap_or_else(PoisonError::into_inner);
    kept.retain(|one| one.number != number && one.since.elapsed() < FOR);
    if kept.len() >= MOST {
        kept.remove(0);
    }
    kept.push(Kept {
        number: number.clone(),
        key: key.to_owned(),
        since: Instant::now(),
    });
    number
}

/// Salted anew with each start: a short password can't be guessed from it.
fn number(key: &str) -> String {
    static SALT: OnceLock<uuid::Uuid> = OnceLock::new();
    let salt = SALT.get_or_init(uuid::Uuid::new_v4);
    let mut hash = Sha256::new();
    hash.update(salt.as_bytes());
    hash.update(key.as_bytes());
    let hash = hash.finalize();
    hash.iter()
        .take(4)
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

/// What a model gave for a key.
#[derive(Debug, PartialEq)]
pub enum Given {
    /// By its number: the owner typed it themselves.
    Kept(String),
    /// A number nobody has any more: Regent was started anew, or it is too old.
    Gone,
    /// Something else, which may be a key that wasn't recognised.
    Plain,
}

#[must_use]
pub fn given_key(value: &str) -> Given {
    let hex = |word: &&str| word.len() == 8 && word.bytes().all(|b| b.is_ascii_hexdigit());
    let value = value.trim();
    let named = value.trim_start_matches('[').starts_with("key ");
    let mut words = value.split(|c: char| !c.is_ascii_alphanumeric());
    let number = match named {
        true => words.find(hex),
        false => Some(value).filter(hex),
    };
    let Some(number) = number else {
        return Given::Plain;
    };
    let kept = KEPT.lock().unwrap_or_else(PoisonError::into_inner);
    kept.iter()
        .find(|one| one.number.eq_ignore_ascii_case(number) && one.since.elapsed() < FOR)
        .map_or(Given::Gone, |one| Given::Kept(one.key.clone()))
}

/// What a card may show of it: enough to know it by, nothing to use.
#[must_use]
pub fn known_by(key: &str) -> String {
    let start: String = key.chars().take(4).collect();
    format!("begins with {start}, {} characters", key.chars().count())
}

pub const GONE: &str = "That key is no longer held: it is kept for half an hour, and not over a \
    restart. Ask them to paste it once more.";

#[cfg(test)]
#[path = "tests/kept_back.rs"]
mod tests;
