//! What a `voice.call_voice_set` / `voice.call_listen_set` writes to `.env`,
//! checked. Pure. Split from `call_voice_ops.rs` (file-size rule).

use regent_speech::call_voices::{
    KEY_SLOTS, call_voice, hosted_ids, kokoro_gender, parse_slot, valid_id,
};
use serde_json::Value;

/// A slot given as `2` or `"2"`.
pub(in crate::application::dispatcher) fn slot_param(v: &Value) -> Option<u8> {
    let text = v.as_u64().map(|n| n.to_string());
    text.as_deref().or_else(|| v.as_str()).and_then(parse_slot)
}

/// The `.env` names one call choice is saved under: the voice's or the
/// listening's.
pub(in crate::application::dispatcher) struct Vars {
    pub provider: &'static str,
    pub voice: Option<&'static str>,
    pub model: &'static str,
    pub key: &'static str,
    pub switch: &'static str,
}

const TTS_VARS: Vars = Vars {
    provider: "REGENT_CALL_TTS",
    voice: Some("REGENT_CALL_TTS_VOICE"),
    model: "REGENT_CALL_TTS_MODEL",
    key: "REGENT_CALL_TTS_KEY",
    switch: "REGENT_CALL_TTS_KEY_SWITCH",
};

/// The `.env` writes a `*_set` asks for, each checked. Another provider
/// clears the voice, model and key unless they are given too: they belong to
/// one provider. `known` turns a provider name into its id. Pure.
pub(in crate::application::dispatcher) fn choice_writes(
    params: &Value,
    vars: &Vars,
    known: impl Fn(&str) -> Result<&'static str, String>,
) -> Result<Vec<(&'static str, String)>, String> {
    let text = |key: &str| params.get(key).and_then(Value::as_str).map(str::trim);
    let provider = text("provider");
    let mut writes = Vec::new();
    if let Some(p) = provider {
        writes.push((vars.provider, known(p)?.to_owned()));
    }
    let fields = [("voice", vars.voice), ("model", Some(vars.model))];
    for (field, var) in fields.into_iter().filter_map(|(f, v)| Some((f, v?))) {
        match text(field) {
            Some(id) if !id.is_empty() && !valid_id(id) => {
                return Err(format!("\"{id}\" isn't a {field} id"));
            }
            Some(id) => writes.push((var, id.to_owned())),
            None if provider.is_some() => writes.push((var, String::new())),
            None => {}
        }
    }
    match params.get("key") {
        Some(v) => {
            let slot =
                slot_param(v).ok_or_else(|| format!("key is a slot from 1 to {KEY_SLOTS}"))?;
            writes.push((vars.key, slot.to_string()));
        }
        None if provider.is_some() => writes.push((vars.key, String::new())),
        None => {}
    }
    if let Some(v) = params.get("switch") {
        let on = match v {
            Value::Bool(b) => *b,
            Value::String(s) if matches!(s.trim(), "on" | "off") => s.trim() == "on",
            _ => return Err("switch is on or off".to_owned()),
        };
        let value = if on { "on" } else { "off" };
        writes.push((vars.switch, value.to_owned()));
    }
    if writes.is_empty() {
        let voice = if vars.voice.is_some() { "voice, " } else { "" };
        return Err(format!(
            "give at least one of: provider, {voice}model, key, switch"
        ));
    }
    Ok(writes)
}

/// What `voice.call_voice_set` writes. A provider chosen with no voice gets
/// its stock voice, a man's or a woman's like the Kokoro voice (`speaker`),
/// so it speaks and tests at once instead of waiting on a pick nobody saw
/// was missing (owner, 2026-10-20: "Nvidia voice don't work").
pub(in crate::application::dispatcher) fn call_voice_writes(
    params: &Value,
    speaker: Option<&str>,
) -> Result<Vec<(&'static str, String)>, String> {
    let mut writes = choice_writes(params, &TTS_VARS, |p| {
        call_voice(p)
            .map(|k| k.id)
            .ok_or_else(|| format!("\"{p}\" isn't a call voice (kokoro, {})", hosted_ids()))
    })?;
    let chosen = writes.iter().find(|(k, _)| *k == TTS_VARS.provider);
    if let Some(stock) = chosen.and_then(|(_, id)| call_voice(id)?.stock_voices) {
        let like = stock[kokoro_gender(speaker).index()];
        for (var, value) in &mut writes {
            if Some(*var) == TTS_VARS.voice && value.is_empty() {
                like.clone_into(value);
            }
        }
    }
    Ok(writes)
}
