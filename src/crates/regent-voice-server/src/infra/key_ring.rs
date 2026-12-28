//! Which of a provider's keys a call uses, and moving to the next one when a
//! key is refused. Shared by the call's voice (`call_tts`) and its listening
//! (`call_asr`); each keeps its own ring, so a spent voice key never moves
//! the listening one.

use regent_speech::call_voices::{KEY_SLOTS, parse_slot, slot_var, switch_on, try_order};
use std::collections::HashMap;
use std::sync::Mutex;
use std::time::{Duration, Instant};

/// Where settings are read: `.env`, live (a map in tests).
pub type Lookup = Box<dyn Fn(&str) -> Option<String> + Send + Sync>;

/// A failed request: why, and whether another key could do better.
pub struct Failure {
    pub why: String,
    pub next_key: bool,
}

impl Failure {
    #[must_use]
    pub fn other(why: String) -> Self {
        Self {
            why,
            next_key: false,
        }
    }
}

/// A provider's keys in the order to try them: (slot, key).
pub struct Keys {
    pub chosen: u8,
    pub order: Vec<(u8, String)>,
}

pub fn set(v: Option<String>) -> Option<String> {
    v.map(|s| s.trim().to_owned()).filter(|s| !s.is_empty())
}

/// The keys saved in `base`'s slots, ordered by `<prefix>_KEY` (tried first)
/// and `<prefix>_KEY_SWITCH`. `None` when no slot holds a key.
pub fn keys(env: &Lookup, base: &str, prefix: &str) -> Option<Keys> {
    // ponytail: one .env read per slot per request; a small file, cache it if
    // requests ever queue on disk reads.
    let filled: Vec<(u8, String)> = (1..=KEY_SLOTS)
        .filter_map(|s| set(env(&slot_var(base, s))).map(|k| (s, k)))
        .collect();
    if filled.is_empty() {
        return None;
    }
    let chosen = env(&format!("{prefix}_KEY"))
        .as_deref()
        .and_then(parse_slot)
        .unwrap_or(1);
    let switch = switch_on(env(&format!("{prefix}_KEY_SWITCH")).as_deref());
    let slots: Vec<u8> = filled.iter().map(|(s, _)| *s).collect();
    let order = try_order(&slots, chosen, switch)
        .into_iter()
        .filter_map(|s| filled.iter().find(|(f, _)| *f == s).cloned())
        .collect();
    Some(Keys { chosen, order })
}

/// Every filled slot of `base`, lowest first: a provider standing in for the
/// chosen one has no slot choice of its own. `None` when none holds a key.
pub fn all_keys(env: &Lookup, base: &str) -> Option<Keys> {
    let order: Vec<(u8, String)> = (1..=KEY_SLOTS)
        .filter_map(|s| set(env(&slot_var(base, s))).map(|k| (s, k)))
        .collect();
    Some(Keys {
        chosen: order.first()?.0,
        order,
    })
}

/// How long a provider whose every key failed is passed over. A spent account
/// cost a failed request ahead of every sentence (Cartesia out of credit,
/// 2026-10-20); it is tried again after this.
const REST: Duration = Duration::from_secs(120);

pub struct KeyRing {
    tag: &'static str,
    /// Providers resting after failing, until when.
    resting: Mutex<HashMap<&'static str, Instant>>,
    /// The last failure logged, so a misconfigured provider says so once,
    /// not on every request.
    pub(crate) last_failure: Mutex<String>,
    /// The key that last worked after the chosen one failed: (provider,
    /// chosen slot, slot that worked). Tried first, so a spent key costs one
    /// failed request per call, not one per request. Forgotten when the
    /// choice changes.
    working: Mutex<Option<(&'static str, u8, u8)>>,
}

impl KeyRing {
    #[must_use]
    pub fn new(tag: &'static str) -> Self {
        Self {
            tag,
            resting: Mutex::new(HashMap::new()),
            last_failure: Mutex::new(String::new()),
            working: Mutex::new(None),
        }
    }

    /// `provider` failed with every key: pass it over for a while.
    pub fn rest(&self, provider: &'static str) {
        let mut resting = self.resting.lock().unwrap_or_else(|e| e.into_inner());
        resting.insert(provider, Instant::now() + REST);
    }

    /// `provider` answered: it goes back in line now.
    pub fn wake(&self, provider: &str) {
        let mut resting = self.resting.lock().unwrap_or_else(|e| e.into_inner());
        resting.remove(provider);
    }

    /// The providers to try now, in order. Resting ones are passed over,
    /// unless that would leave none to try and nothing after them (`more`).
    pub fn awake<T>(&self, all: Vec<T>, id: impl Fn(&T) -> &'static str, more: bool) -> Vec<T> {
        let now = Instant::now();
        let resting = self.resting.lock().unwrap_or_else(|e| e.into_inner());
        let is_up = |t: &T| resting.get(id(t)).is_none_or(|until| *until <= now);
        if more || all.iter().any(is_up) {
            all.into_iter().filter(|t| is_up(t)).collect()
        } else {
            all
        }
    }

    pub fn note(&self, why: &str) {
        let mut last = self.last_failure.lock().unwrap_or_else(|e| e.into_inner());
        if *last != why {
            eprintln!("[{}] {why}", self.tag);
            why.clone_into(&mut last);
        }
    }

    /// Runs `send` with each key in turn while the refusal is about the key.
    pub fn run<T>(
        &self,
        provider: &'static str,
        mut keys: Keys,
        mut send: impl FnMut(&str) -> Result<T, Failure>,
    ) -> Result<T, String> {
        let mut working = self.working.lock().unwrap_or_else(|e| e.into_inner());
        match *working {
            Some((p, chosen, slot)) if p == provider && chosen == keys.chosen => {
                if let Some(i) = keys.order.iter().position(|(s, _)| *s == slot) {
                    let key = keys.order.remove(i);
                    keys.order.insert(0, key);
                }
            }
            _ => *working = None,
        }
        drop(working);
        let mut last = String::new();
        for (n, (slot, key)) in keys.order.iter().enumerate() {
            match send(key) {
                Ok(done) => {
                    if n > 0 || *slot != keys.chosen {
                        let mut working = self.working.lock().unwrap_or_else(|e| e.into_inner());
                        *working = Some((provider, keys.chosen, *slot));
                    }
                    return Ok(done);
                }
                Err(f) => {
                    last = f.why;
                    if !f.next_key {
                        break;
                    }
                    if let Some((next, _)) = keys.order.get(n + 1) {
                        self.note(&format!("{last} (key {slot}); trying key {next}"));
                    }
                }
            }
        }
        Err(last)
    }
}
