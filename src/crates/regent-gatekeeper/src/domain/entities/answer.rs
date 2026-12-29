//! What Jev answered, and what a decision came to.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// One typed answer. Probabilities, confidence and `noul` are validated to be
/// finite and within 0..=1 before one of these is built.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum Answer {
    Choice {
        choice: String,
        probabilities: BTreeMap<String, f64>,
        confidence: f64,
    },
    /// `probabilities` keys are level indices as strings ("0", "1", …).
    Score {
        score: f64,
        probabilities: BTreeMap<String, f64>,
        confidence: f64,
    },
    /// Noul answers carry no confidence: the probability is the answer.
    Noul { noul: f64 },
}

/// Which route answered.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum BackendId {
    OpenRouter,
    TypeSafe,
    /// A model on this computer.
    Local,
}

impl BackendId {
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::OpenRouter => "openrouter",
            Self::TypeSafe => "typesafe",
            Self::Local => "local",
        }
    }
}

/// What the decision was for. Each decision adds its variant.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DecisionKind {
    /// The owner's canned connection test.
    Test,
    /// How a turn should start (plan §4.1): model tier, tools, prefetch.
    TurnSetup,
}

impl DecisionKind {
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Test => "test",
            Self::TurnSetup => "turn_setup",
        }
    }

    /// How long the same question set over the same state may reuse an
    /// answer. A connection test must always hit the network.
    #[must_use]
    pub fn cache_ttl(self) -> std::time::Duration {
        match self {
            Self::Test => std::time::Duration::ZERO,
            // The same words and flags get the same answer; a repeated
            // message within minutes need not be billed twice.
            Self::TurnSetup => std::time::Duration::from_secs(600),
        }
    }
}

/// A successful call: every question answered, and what it cost.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Decision {
    pub answers: BTreeMap<String, Answer>,
    pub model_requested: String,
    pub model_answered: String,
    pub backend: BackendId,
    pub latency_ms: u32,
    pub input_tokens: u32,
    pub cost_usd: f64,
}

/// Why a decision fell back to today's behavior. Never means "allow".
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum FallbackReason {
    /// Mode off, or the `REGENT_GATEKEEPER=off` kill switch.
    Off,
    /// A mode other than off, but no recorded consent.
    Consent,
    /// Today's spend reached the daily cap.
    Budget,
    /// Regent's own requests-per-minute limit.
    RateLimit,
    /// Every backend with a key has its breaker open.
    Breaker,
    /// No backend has a key set (or no backend is configured).
    NoKey,
    /// The backend said 429/529: slow down.
    Busy,
    Timeout,
    /// Answered, but after the deadline an acting decision has: shadow waits
    /// longer to learn Jev's real speed and answers, and books it as this.
    Late,
    Cancelled,
    /// The answers contradict each other (plan §7): today's behavior.
    Contradiction,
    /// Anything else: bad key, bad response, transport error, bad state.
    Error,
}

impl FallbackReason {
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Off => "off",
            Self::Consent => "consent",
            Self::Budget => "budget",
            Self::RateLimit => "rate_limit",
            Self::Breaker => "breaker",
            Self::NoKey => "no_key",
            Self::Busy => "busy",
            Self::Timeout => "timeout",
            Self::Late => "late",
            Self::Cancelled => "cancelled",
            Self::Contradiction => "contradiction",
            Self::Error => "error",
        }
    }
}

/// The only two things a decision can come to.
#[derive(Debug, Clone, PartialEq)]
pub enum Outcome {
    Decided(Decision),
    Fallback(FallbackReason),
}
