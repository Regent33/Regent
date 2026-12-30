//! Who may talk to Regent over chat, and as what. Default deny.
//!
//! An **operator** is on the allowlist, or was paired with an operator code:
//! the owner, and whoever they gave the same rights. A **guest** was paired
//! with a guest code, or walked in through allow-all. A guest can chat; they
//! can't approve an action, switch Auto mode, let others in, or reach what is
//! the owner's (`application::guest`). A stranger can only try a code.
//!
//! Nobody is an operator on a platform that can't say who is writing
//! ([`proves_sender`]).

use super::rate::RateLimiter;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard};
use std::time::{Duration, Instant};

/// How long a pairing code works.
pub const CODE_LIFE: Duration = Duration::from_secs(600);
/// Codes one stranger may try in a minute.
const TRIES_PER_MINUTE: u32 = 5;
/// Answers an hour that all strangers in one app get together.
const ANSWERS_PER_HOUR: u32 = 10;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Role {
    Operator,
    Guest,
}

/// What `gateway-auth.json` holds, with the environment's part laid over it.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct AuthSnapshot {
    pub allow_all: bool,
    /// `platform:user_id` entries (configured operators).
    pub allowlist: HashSet<String>,
    /// Paired with an operator code.
    pub operators: HashSet<String>,
    /// Paired with a guest code.
    pub paired: HashSet<String>,
}

/// Whether the platform in `user_key` can say who wrote the words. An email or
/// a text message carries whatever sender its writer chose, and a Jira or Azure
/// DevOps event holds text that someone else may have put there.
#[must_use]
pub fn proves_sender(user_key: &str) -> bool {
    let platform = user_key.split(':').next().unwrap_or_default();
    !["email", "twilio_sms", "jira", "azure_devops"].contains(&platform)
}

pub struct AuthPolicy {
    state: Mutex<AuthState>,
    /// Where pairings are kept. `None`: only in memory (tests).
    home: Option<PathBuf>,
    strangers: RateLimiter,
    answers: RateLimiter,
}

struct AuthState {
    snapshot: AuthSnapshot,
    codes: HashMap<String, (Role, Instant)>,
}

impl AuthPolicy {
    #[must_use]
    pub fn new(snapshot: AuthSnapshot) -> Self {
        Self {
            state: Mutex::new(AuthState {
                snapshot,
                codes: HashMap::new(),
            }),
            home: None,
            strangers: RateLimiter::per_minute(TRIES_PER_MINUTE),
            answers: RateLimiter::per_hour(ANSWERS_PER_HOUR),
        }
    }

    /// The policy over the pairings kept under `home`. The file is read again
    /// for every message, so `regent auth revoke` works at once and nothing
    /// kept in memory can bring a revoked person back. A new pairing is saved
    /// as it is made, on top of what other Regent processes saved.
    #[must_use]
    pub fn stored(home: &Path) -> Self {
        Self {
            home: Some(home.to_owned()),
            ..Self::new(load_auth_snapshot(home))
        }
    }

    /// What `user_key` (`platform:user_id`) is here; `None` is a stranger.
    #[must_use]
    pub fn role(&self, user_key: &str) -> Option<Role> {
        let state = self.current();
        let known = &state.snapshot;
        let trusted = known.allowlist.contains(user_key) || known.operators.contains(user_key);
        if trusted && proves_sender(user_key) {
            Some(Role::Operator)
        } else if trusted || known.allow_all || known.paired.contains(user_key) {
            Some(Role::Guest)
        } else {
            None
        }
    }

    #[must_use]
    pub fn is_authorized(&self, user_key: &str) -> bool {
        self.role(user_key).is_some()
    }

    /// A code an operator hands out (`/pair`). It works once, for
    /// [`CODE_LIFE`], and makes whoever sends it a `role`.
    #[must_use]
    pub fn create_pairing_code(&self, role: Role) -> String {
        let random = uuid::Uuid::new_v4().simple().to_string();
        let code = format!("PAIR-{}", random[..12].to_uppercase());
        let mut state = self.state.lock().expect("auth mutex poisoned");
        state.codes.insert(code.clone(), (role, Instant::now()));
        code
    }

    /// A stranger sending a valid code is paired, and the code is spent.
    pub fn try_redeem_code(&self, text: &str, user_key: &str) -> bool {
        self.redeem_at(text, user_key, Instant::now())
    }

    /// Whether one more stranger gets an answer in the app of `user_key`. A code
    /// works without one.
    #[must_use]
    pub fn answers_strangers(&self, user_key: &str) -> bool {
        self.answers
            .check(user_key.split(':').next().unwrap_or_default())
    }

    fn redeem_at(&self, text: &str, user_key: &str, now: Instant) -> bool {
        if !self.strangers.check(user_key) {
            return false;
        }
        let mut state = self.current();
        (state.codes).retain(|_, (_, made)| now.saturating_duration_since(*made) < CODE_LIFE);
        let Some((role, _)) = state.codes.remove(&text.trim().to_uppercase()) else {
            return false;
        };
        let known = &mut state.snapshot;
        match role {
            Role::Operator => known.operators.insert(user_key.to_owned()),
            Role::Guest => known.paired.insert(user_key.to_owned()),
        };
        tracing::info!(user = user_key, ?role, "user paired");
        if let Some(home) = &self.home
            && let Err(error) = persist_auth_snapshot(home, known)
        {
            tracing::warn!(%error, "the pairing could not be saved; it won't last");
        }
        true
    }

    #[must_use]
    pub fn snapshot(&self) -> AuthSnapshot {
        self.current().snapshot.clone()
    }

    /// The state, with the pairings as they are on disk now.
    fn current(&self) -> MutexGuard<'_, AuthState> {
        let mut state = self.state.lock().expect("auth mutex poisoned");
        if let Some(saved) = self.home.as_deref().and_then(saved_pairings) {
            state.snapshot.paired = saved.paired;
            state.snapshot.operators = saved.operators;
        }
        state
    }
}

/// The pairings on disk. A file that is gone or unreadable as JSON pairs
/// nobody; `None` when it could not be read just now (another process is
/// replacing it), so what is known stays.
fn saved_pairings(home: &Path) -> Option<AuthSnapshot> {
    match std::fs::read_to_string(home.join("gateway-auth.json")) {
        Ok(raw) => Some(serde_json::from_str(&raw).unwrap_or_default()),
        Err(error) if error.kind() == ErrorKind::NotFound => Some(AuthSnapshot::default()),
        Err(_) => None,
    }
}

/// Loads the persisted pairing snapshot from `<home>/gateway-auth.json`, then
/// overlays operator config from the environment (config is the source of truth
/// on every boot, so the allowlist/allow_all always reflect current env).
///
/// Platform-agnostic: `REGENT_ALLOW_ALL` and `REGENT_ALLOWED_USERS` (comma-
/// separated `platform:user_id`, e.g. `slack:U123,discord:456`). The legacy
/// Telegram vars (`REGENT_TELEGRAM_ALLOW_ALL`, `REGENT_TELEGRAM_ALLOWED_USERS`
/// as bare ids) are still honored as aliases so existing setups don't break.
#[must_use]
pub fn load_auth_snapshot(home: &Path) -> AuthSnapshot {
    let mut snapshot = saved_pairings(home).unwrap_or_default();
    let flag = |k: &str| std::env::var(k).is_ok_and(|v| v == "1" || v.eq_ignore_ascii_case("true"));
    snapshot.allow_all = flag("REGENT_ALLOW_ALL") || flag("REGENT_TELEGRAM_ALLOW_ALL");
    let split = |v: String| -> Vec<String> {
        v.split(',')
            .map(str::trim)
            .filter(|id| !id.is_empty())
            .map(ToOwned::to_owned)
            .collect()
    };
    // Generalized `platform:id` entries, plus legacy bare telegram ids.
    let mut allow: HashSet<String> =
        split(std::env::var("REGENT_ALLOWED_USERS").unwrap_or_default())
            .into_iter()
            .collect();
    allow.extend(
        split(std::env::var("REGENT_TELEGRAM_ALLOWED_USERS").unwrap_or_default())
            .into_iter()
            .map(|id| on_telegram(&id)),
    );
    snapshot.allowlist = allow;
    snapshot
}

/// A Telegram number as the policy knows it. The bot tells a stranger theirs as
/// "telegram:123", so that is what people paste.
fn on_telegram(id: &str) -> String {
    format!("telegram:{}", id.trim_start_matches("telegram:"))
}

/// Atomically persists the snapshot (tmp + rename) so a crash mid-write can't
/// corrupt `gateway-auth.json`. The temp name is this process's own: the
/// gateway and the deacon may both be saving.
pub fn persist_auth_snapshot(home: &Path, snapshot: &AuthSnapshot) -> std::io::Result<()> {
    let tmp = home.join(format!("gateway-auth.json.tmp.{}", std::process::id()));
    std::fs::write(&tmp, serde_json::to_string_pretty(snapshot)?)?;
    std::fs::rename(&tmp, home.join("gateway-auth.json"))
}

#[cfg(test)]
#[path = "tests/auth.rs"]
mod tests;
