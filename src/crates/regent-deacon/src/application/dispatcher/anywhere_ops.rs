//! Regent anywhere's settings, shared by the App and the CLI through `.env`:
//! whether holding Ctrl + Alt talks to Regent (`REGENT_ANYWHERE`, on unless
//! turned off), whether the owner agreed to it the first time
//! (`REGENT_ANYWHERE_CONSENT`: `allowed`, `declined`, or not asked yet), and
//! whether saying "Hey Regent" opens it too (`REGENT_ANYWHERE_WAKE`, off
//! unless turned on: it keeps the microphone open).

use super::Dispatcher;
use super::call_voice_ops::dotenv_value;
use crate::domain::entities::{RpcRequest, ok_response};
use serde_json::{Value, json};

const ENABLED: &str = "REGENT_ANYWHERE";
const CONSENT: &str = "REGENT_ANYWHERE_CONSENT";
const WAKE: &str = "REGENT_ANYWHERE_WAKE";

/// The settings as stored: on unless `off`; consent only when answered;
/// "Hey Regent" only when `on`.
#[must_use]
pub(super) fn anywhere_status(
    enabled: Option<&str>,
    consent: Option<&str>,
    wake: Option<&str>,
) -> Value {
    let consent = consent.filter(|c| matches!(*c, "allowed" | "declined"));
    json!({
        "enabled": enabled.map(str::trim) != Some("off"),
        "consent": consent,
        "wake": wake.map(str::trim) == Some("on"),
    })
}

/// The `.env` writes a `voice.anywhere_set` asks for. Turning it on is the
/// owner agreeing (the switch says what it does); declining turns it off.
/// "Hey Regent" opens Regent anywhere, so turning it on turns that on too.
pub(super) fn anywhere_writes(params: &Value) -> Result<Vec<(&'static str, String)>, String> {
    let mut writes = Vec::new();
    let consent = match params.get("consent") {
        None => None,
        Some(Value::String(c)) if matches!(c.as_str(), "allowed" | "declined") => Some(c.as_str()),
        Some(_) => return Err("consent is allowed or declined".to_owned()),
    };
    let switch = |name: &str| match params.get(name) {
        None => Ok(None),
        Some(Value::Bool(on)) => Ok(Some(*on)),
        Some(_) => Err(format!("{name} is true or false")),
    };
    let wake = switch("wake")?;
    let enabled = match (switch("enabled")?, wake) {
        (Some(false), Some(true)) => {
            return Err("\"Hey Regent\" needs Regent anywhere on".to_owned());
        }
        (None, Some(true)) => Some(true),
        (enabled, _) => enabled,
    };
    match (enabled, consent) {
        (None, None) if wake.is_none() => {
            return Err("give enabled, consent or wake".to_owned());
        }
        (Some(true), Some("declined")) => {
            return Err("can't turn it on while declining it".to_owned());
        }
        _ => {}
    }
    if let Some(on) = enabled {
        writes.push((ENABLED, if on { "on" } else { "off" }.to_owned()));
    }
    match (enabled, consent) {
        (_, Some("declined")) => {
            writes.push((CONSENT, "declined".to_owned()));
            if enabled.is_none() {
                writes.push((ENABLED, "off".to_owned()));
            }
        }
        (Some(true), _) | (_, Some("allowed")) => writes.push((CONSENT, "allowed".to_owned())),
        _ => {}
    }
    if let Some(on) = wake {
        writes.push((WAKE, if on { "on" } else { "off" }.to_owned()));
    }
    Ok(writes)
}

impl Dispatcher {
    /// `voice.anywhere`: `{enabled, consent, wake}`.
    pub(super) fn anywhere_get(&self, req: RpcRequest) {
        let status = anywhere_status(
            dotenv_value(ENABLED).as_deref(),
            dotenv_value(CONSENT).as_deref(),
            dotenv_value(WAKE).as_deref(),
        );
        self.send(ok_response(req.id, status));
    }

    /// `voice.anywhere_set {enabled?, consent?, wake?}`: owner-only, since it decides
    /// whether Regent may hear and read the screen from any app.
    pub(super) fn anywhere_set(&self, req: RpcRequest) {
        let writes = anywhere_writes(&req.params);
        self.save_choice(
            req.id,
            writes,
            "saved; the App applies it now from Settings, or when it next starts",
        );
    }
}

#[cfg(test)]
#[path = "tests/anywhere_ops.rs"]
mod tests;
