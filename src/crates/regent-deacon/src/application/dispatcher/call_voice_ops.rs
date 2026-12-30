//! The call's voice (docs/plans/butler-call-voices.md): which one speaks
//! (Kokoro or a hosted voice), which of its keys, the voices to pick from,
//! and a test. The choice lives in `.env` (`REGENT_CALL_TTS`, `_VOICE`,
//! `_MODEL`, `_KEY`, `_KEY_SWITCH`), which the voice server re-reads on every
//! sentence. Keys are read here and only sent to their provider's fixed host;
//! no reply ever carries one, only its masked tail.

mod fetch;
mod gender;
mod writes;

use super::Dispatcher;
use crate::domain::entities::{RpcRequest, err_response, ok_response};
use fetch::hosted_with_key;
pub(super) use fetch::{dotenv_value, key_for};
pub use gender::ruth_speaks;
use regent_speech::call_voices::{
    CALL_VOICES, KEY_SLOTS, KOKORO, call_voice, parse_slot, slot_var, switch_on,
};
use serde_json::{Value, json};
use std::time::Instant;
pub(super) use writes::{Vars, call_voice_writes, choice_writes, slot_param};

fn param<'a>(req: &'a RpcRequest, key: &str) -> Option<&'a str> {
    req.params.get(key).and_then(Value::as_str).map(str::trim)
}

/// A provider's saved keys, masked: `[{slot, masked}]`.
pub(super) fn keys_json(key_var: Option<&str>) -> Vec<Value> {
    key_var.map_or_else(Vec::new, |base| {
        (1..=KEY_SLOTS)
            .filter_map(|s| {
                let (set, masked) = regent_tools::env_var_status(&slot_var(base, s));
                set.then(|| json!({"slot": s, "masked": masked}))
            })
            .collect()
    })
}

impl Dispatcher {
    /// `voice.call_voice`: the choice, and each provider's keys (masked).
    pub(super) fn call_voice_get(&self, req: RpcRequest) {
        let providers: Vec<Value> = CALL_VOICES
            .iter()
            .map(|p| {
                let keys = keys_json(p.key_var);
                let has_key = p.key_var.is_none() || !keys.is_empty();
                json!({"id": p.id, "label": p.label, "models": p.models,
                       "key_var": p.key_var, "has_key": has_key, "keys": keys, "ends": p.ends})
            })
            .collect();
        let chosen = dotenv_value("REGENT_CALL_TTS").filter(|p| call_voice(p).is_some());
        let key = dotenv_value("REGENT_CALL_TTS_KEY");
        let switch = dotenv_value("REGENT_CALL_TTS_KEY_SWITCH");
        self.send(ok_response(
            req.id,
            json!({
                "provider": chosen.unwrap_or_else(|| KOKORO.to_owned()),
                "voice": dotenv_value("REGENT_CALL_TTS_VOICE").unwrap_or_default(),
                "model": dotenv_value("REGENT_CALL_TTS_MODEL").unwrap_or_default(),
                "key": key.as_deref().and_then(parse_slot).unwrap_or(1),
                "switch": switch_on(switch.as_deref()),
                "providers": providers,
            }),
        ));
    }

    /// `voice.call_voice_set {provider?, voice?, model?, key?, switch?}`:
    /// checked, written to `.env`, spoken from the next sentence.
    pub(super) fn call_voice_set(&self, req: RpcRequest) {
        let speaker = dotenv_value("REGENT_KOKORO_SPEAKER");
        let writes = call_voice_writes(&req.params, speaker.as_deref());
        self.save_choice(
            req.id,
            writes,
            "saved; the call speaks with it from its next sentence",
        );
    }

    /// Writes a checked choice to `.env`; the reply lists what changed.
    pub(super) fn save_choice(
        &self,
        id: Option<Value>,
        writes: Result<Vec<(&'static str, String)>, String>,
        note: &str,
    ) {
        let writes = match writes {
            Ok(writes) => writes,
            Err(e) => return self.send(err_response(id, -32602, e)),
        };
        for (var, value) in &writes {
            if let Err(e) = regent_tools::upsert_env_var(var, value) {
                return self.send(err_response(id, -32000, e));
            }
        }
        let changed: Vec<String> = writes.iter().map(|(k, v)| format!("{k}={v}")).collect();
        self.send(ok_response(id, json!({"changed": changed, "note": note})));
    }

    /// `voice.voices {provider}`: the hosted provider's voices, fetched here
    /// so the key never reaches the App.
    pub(super) fn call_voices_list(&self, req: RpcRequest) {
        let id = param(&req, "provider").unwrap_or_default().to_owned();
        let (provider, _, key) = match hosted_with_key(&id, None) {
            Ok(ok) => ok,
            Err(e) => return self.send(err_response(req.id, -32000, e)),
        };
        let out_tx = self.out_tx.clone();
        tokio::spawn(async move {
            let reply = match fetch::voices(provider, &key).await {
                Ok(list) => {
                    let voices: Vec<Value> = list.iter().map(|v| v.to_json()).collect();
                    ok_response(req.id, json!({"provider": provider.id, "voices": voices}))
                }
                Err(e) => err_response(req.id, -32000, e),
            };
            if let Ok(line) = serde_json::to_string(&reply) {
                out_tx.send(line).ok();
            }
        });
    }

    /// `voice.call_voice_test {provider?, voice?, model?, key?}`: one short
    /// sentence through the hosted voice on one key (the saved choice unless
    /// given); how long it took and how much audio came back, or why it
    /// failed. Audio discarded.
    pub(super) fn call_voice_test(&self, req: RpcRequest) {
        let pick = |field: &str, var: &str| {
            param(&req, field)
                .map(str::to_owned)
                .or_else(|| dotenv_value(var))
                .unwrap_or_default()
        };
        let id = pick("provider", "REGENT_CALL_TTS");
        let voice = pick("voice", "REGENT_CALL_TTS_VOICE");
        let slot = req.params.get("key").and_then(slot_param);
        let (provider, slot, key) = match hosted_with_key(&id, slot) {
            Ok(ok) => ok,
            Err(e) => return self.send(err_response(req.id, -32000, e)),
        };
        let model = Some(pick("model", "REGENT_CALL_TTS_MODEL"))
            .filter(|m| !m.is_empty())
            .unwrap_or_else(|| provider.models[0].to_owned());
        let out_tx = self.out_tx.clone();
        tokio::spawn(async move {
            let started = Instant::now();
            let sentence = "Hello, this is your Regent voice.";
            let reply = match fetch::speak(provider, &key, &voice, &model, sentence).await {
                Ok(bytes) => ok_response(
                    req.id,
                    json!({"ok": true, "provider": provider.id, "model": model, "key": slot,
                           "ms": started.elapsed().as_millis(), "audio_bytes": bytes}),
                ),
                Err(e) => err_response(req.id, -32000, e),
            };
            if let Ok(line) = serde_json::to_string(&reply) {
                out_tx.send(line).ok();
            }
        });
    }
}

#[cfg(test)]
#[path = "tests/call_voice_ops.rs"]
mod tests;
