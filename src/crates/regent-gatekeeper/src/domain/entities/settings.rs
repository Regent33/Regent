//! The owner's switches for the Gatekeeper layer, as the decision path reads
//! them. The deacon maps its `gatekeeper:` config section onto these.

use serde::{Deserialize, Serialize};

/// The ceiling for every decision: off sends nothing; shadow asks and logs but
/// never acts; on may act where a decision has passed its go-live gate.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Mode {
    #[default]
    Off,
    Shadow,
    On,
}

impl Mode {
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Off => "off",
            Self::Shadow => "shadow",
            Self::On => "on",
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Settings {
    pub mode: Mode,
    /// Set only by the App/CLI notice flow. Shadow sends data too, so it needs
    /// this as much as on does.
    pub consent: bool,
    pub daily_budget_usd: f64,
    pub rate_limit_per_min: u32,
    /// Debug only: store the raw (already redacted) state in the local ledger.
    pub keep_state_locally: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            mode: Mode::Off,
            consent: false,
            daily_budget_usd: 0.50,
            rate_limit_per_min: 300,
            keep_state_locally: false,
        }
    }
}
