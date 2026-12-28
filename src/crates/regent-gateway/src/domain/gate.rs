//! The one gate every way in goes through (chat adapters, webhooks, Discord):
//! may this message run a turn, and as what?

use super::auth::{AuthPolicy, Role};
use super::rate::RateLimiter;
use std::time::{SystemTime, UNIX_EPOCH};

const TOO_FAST: &str = "⏳ You're sending messages too fast. Give me a moment.";

/// `Ok(role)`: go on. `Err(Some(reply))`: answer that and run nothing.
/// `Err(None)`: say nothing either. A stranger who keeps writing can't make
/// Regent send a message for each of theirs.
pub fn admit(
    auth: &AuthPolicy,
    rate: &RateLimiter,
    user_key: &str,
    text: &str,
) -> Result<Role, Option<String>> {
    let role = auth.role(user_key);
    if !rate.check(user_key) {
        return Err(role.map(|_| TOO_FAST.to_owned()));
    }
    if let Some(role) = role {
        return Ok(role);
    }
    // A stranger's one ability: sending a pairing code.
    Err(Some(if auth.try_redeem_code(text, user_key) {
        "✅ Paired! You can talk to Regent now.".to_owned()
    } else {
        format!(
            "Not authorized. Ask an operator for a pairing code and send it here. \
             (You are {user_key}.)"
        )
    }))
}

/// How old a signed request may be, in seconds.
const MAX_AGE: u64 = 60 * 5;

/// Whether a request signed at `timestamp` (Unix seconds) was sent just now,
/// so a recorded one can't be sent again later.
#[must_use]
pub fn sent_just_now(timestamp: &str) -> bool {
    sent_since(timestamp, MAX_AGE)
}

/// Whether `timestamp` (seconds since 1970) is at most `oldest` seconds away.
#[must_use]
pub fn sent_since(timestamp: &str, oldest: u64) -> bool {
    let now = SystemTime::now().duration_since(UNIX_EPOCH);
    let (Ok(now), Ok(sent)) = (now, timestamp.parse::<u64>()) else {
        return false;
    };
    now.as_secs().abs_diff(sent) <= oldest
}

/// What `/pair` answers an operator: a code for one person, a guest unless
/// they write `/pair operator`.
#[must_use]
pub fn pair(auth: &AuthPolicy, args: &str) -> String {
    let (role, whom) = match args {
        "operator" => (Role::Operator, "an operator, with all your rights here"),
        _ => (Role::Guest, "a guest"),
    };
    let code = auth.create_pairing_code(role);
    format!("Makes one person {whom}. Works once, for 10 minutes: {code}")
}

/// Said when a turn did its work but wrote nothing.
pub const NO_WORDS: &str =
    "I finished that, but didn't write a reply — ask me what I just did and I'll summarise it.";

/// Said when `/stop` ended the turn.
const STOPPED: &str = "Stopped.";

/// What a chat reads when a turn ends. Never nothing: a turn that failed says
/// why (out of credit, a wrong key).
#[must_use]
pub fn turn_reply(outcome: Result<String, impl std::fmt::Display>) -> String {
    match outcome {
        Ok(reply) if reply.trim().is_empty() => NO_WORDS.to_owned(),
        Ok(reply) => reply,
        Err(error) => match error.to_string().as_str() {
            // `/stop` did this: not a failure.
            "interrupted" | "core: interrupted" => STOPPED.to_owned(),
            error => format!("⚠ turn failed: {error}"),
        },
    }
}

/// What a guest reads when they try something only an operator may.
#[must_use]
pub fn operators_only(user_key: &str) -> String {
    format!(
        "Only an operator can do that, and you are a guest here. If this is your own Regent, \
         run this on its computer: regent auth operator {user_key}"
    )
}

#[cfg(test)]
#[path = "tests/gate.rs"]
mod tests;
