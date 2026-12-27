//! `gatekeeper.decisions`: each decision's own switch, under the section's
//! `mode` (the ceiling). Only decisions that exist are listed (plan §11).

use regent_gatekeeper::Mode;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct GatekeeperDecisions {
    pub turn_setup: TurnSetupDecision,
    pub superpowers: SuperpowersDecision,
}

/// Part B: whether Jev's yes to "is this a build request?" brings the
/// `using-superpowers` skill into the turn. The first decision allowed to act.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct SuperpowersDecision {
    /// off | shadow | on. Shadow records the answer and delivers nothing.
    pub mode: Mode,
}

impl Default for SuperpowersDecision {
    fn default() -> Self {
        Self { mode: Mode::Shadow }
    }
}

/// The lower of the section (the ceiling) and one decision's own switch.
fn lower(section: Mode, decision: Mode) -> Mode {
    match (section, decision) {
        (Mode::Off, _) | (_, Mode::Off) => Mode::Off,
        (Mode::Shadow, _) | (_, Mode::Shadow) => Mode::Shadow,
        (Mode::On, Mode::On) => Mode::On,
    }
}

/// Turn setup (plan §4.1): one question set as a turn starts.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct TurnSetupDecision {
    /// off | shadow | on. `on` loads the tools Jev says the turn needs before
    /// the model asks for them; the section's own `mode` is the ceiling.
    pub mode: Mode,
    pub deadline_ms: u32,
    /// Voice calls too: Butler and Regent anywhere. Off by default, because
    /// what is said there then goes to Jev.
    pub calls: bool,
}

impl Default for TurnSetupDecision {
    fn default() -> Self {
        Self {
            mode: Mode::On,
            deadline_ms: 450,
            calls: false,
        }
    }
}

impl GatekeeperDecisions {
    /// Defaults are not written, so a build without decisions can still read
    /// a config this one saved.
    #[must_use]
    pub fn is_default(&self) -> bool {
        *self == Self::default()
    }

    pub fn validate(&self) -> Result<(), String> {
        let t = &self.turn_setup;
        if !(100..=5000).contains(&t.deadline_ms) {
            return Err("gatekeeper.decisions.turn_setup.deadline_ms: 100 to 5000".to_owned());
        }
        Ok(())
    }

    /// The turn-setup mode in effect: the lower of the section and the decision.
    #[must_use]
    pub fn turn_setup_mode(&self, section: Mode) -> Mode {
        lower(section, self.turn_setup.mode)
    }

    /// The superpowers mode in effect, under the same ceiling.
    #[must_use]
    pub fn superpowers_mode(&self, section: Mode) -> Mode {
        lower(section, self.superpowers.mode)
    }
}
