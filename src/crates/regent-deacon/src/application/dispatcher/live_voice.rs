//! Explicit owner consent to send completed microphone turns to one provider.
use super::{
    Dispatcher,
    call_voice_ops::{dotenv_value, keys_json},
};
use crate::domain::entities::{RpcRequest, ok_response};
use regent_speech::{
    call_voices::slot_var,
    live::{self, MODELS, SETTING},
};
use serde_json::{Value, json};

fn setting(p: &Value, has: impl Fn(&str) -> bool) -> Result<Vec<(&'static str, String)>, String> {
    let id = p
        .get("model")
        .and_then(Value::as_str)
        .ok_or("Choose a live model or off.")?;
    if id == "off" {
        return Ok(vec![(SETTING, "off".into())]);
    }
    let local = MODELS.iter().any(|m| m.id == id && m.is_local());
    if !local && p.get("consent") != Some(&Value::Bool(true)) {
        return Err("Confirm cloud microphone use and provider charges.".into());
    }
    let slot = match p.get("slot") {
        None => 1,
        Some(v) => v
            .as_u64()
            .and_then(|n| u8::try_from(n).ok())
            .ok_or("Invalid key slot.")?,
    };
    let ws = p
        .get("workspace")
        .map_or(Some(""), Value::as_str)
        .ok_or("Invalid workspace ID.")?;
    let saved = live::select(id, slot, ws)?;
    let choice = live::parse(&saved)?.ok_or("Choose a model.")?;
    if !local && !has(&choice.key_name()) {
        return Err(format!("Save {} in API Keys first.", choice.key_name()));
    }
    Ok(vec![(SETTING, saved)])
}

impl Dispatcher {
    pub(super) fn live_voice(&self, req: RpcRequest) {
        if req.method == "voice.live_set" {
            let writes = setting(&req.params, |key| regent_tools::env_var_status(key).0);
            return self.save_choice(
                req.id,
                writes,
                "Saved. Reopen Butler or Everywhere to use this choice.",
            );
        }
        let active = live::parse(&dotenv_value(SETTING).unwrap_or_default());
        let invalid = active.is_err();
        let active = active.ok().flatten();
        let current = active.as_ref().map(|c| c.model.id).unwrap_or("off");
        let slot = active.as_ref().map_or(1, |c| c.slot);
        let keys: std::collections::BTreeMap<_, _> =
            ["OPENAI_API_KEY", "GEMINI_API_KEY", "DASHSCOPE_API_KEY"]
                .into_iter()
                .map(|name| (name, keys_json(Some(name))))
                .collect();
        let rows: Vec<_> = MODELS
            .iter()
            .map(|m| {
                json!({
                    "id":m.id,"label":m.label,"provider":m.provider(),"key_var":m.key(),
                    "workspace":m.workspace(),"local":m.is_local(),
                    "keys":keys.get(m.key()).cloned().unwrap_or_default(),
                    "input_hz":if matches!(m.wire, live::Wire::Live|live::Wire::Realtime){24000}else{16000},"output_hz":24000
                })
            })
            .collect();
        let ready = active.as_ref().is_some_and(|c| {
            c.model.is_local() || regent_tools::env_var_status(&slot_var(c.model.key(), slot)).0
        });
        self.send(ok_response(
            req.id,
            json!({"model":current,"slot":slot,"invalid":invalid,
            "workspace":active.as_ref().map(|c|&c.workspace),"ready":ready,"models":rows}),
        ));
    }
}

#[test]
fn live_voice_requires_consent_and_an_existing_exact_key_slot() {
    let mut p = json!({"model":"gemini-live-1","slot":2});
    assert!(setting(&p, |_| true).is_err());
    p["consent"] = json!(true);
    assert!(setting(&p, |k| k == "GEMINI_API_KEY").is_err());
    assert_eq!(
        setting(&p, |k| k == "GEMINI_API_KEY_2").unwrap(),
        [(SETTING, "gemini-live-1|2|".into())]
    );
    assert!(setting(&json!({"model":"off"}), |_| false).is_ok());
    assert!(setting(&json!({"model":"bogus","consent":true}), |_| true).is_err());
}

/// Nothing leaves the computer and nothing is paid, so there is no key to save
/// and nothing to agree to.
#[test]
fn a_live_voice_on_this_computer_needs_only_its_address() {
    let at = "ws://127.0.0.1:8080/v1/realtime?model=my-voice";
    let set = |at: &str| setting(&json!({"model": "local", "workspace": at}), |_| false);
    assert_eq!(set(at).unwrap(), [(SETTING, format!("local|1|{at}"))]);
    assert!(set("ws://evil.example:80/").is_err());
    assert!(set("").is_err());
}
