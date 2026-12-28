//! How the call hears you: Whisper on this computer, or a hosted
//! speech-to-text on your own keys (`REGENT_CALL_ASR`, `_MODEL`, `_KEY`,
//! `_KEY_SWITCH`, read by the voice server on every turn). The same key slots
//! and switching as the call's voice. Keys are read here and only sent to
//! their provider's fixed host; replies carry only masked tails.

use super::Dispatcher;
use super::call_voice_ops::{Vars, choice_writes, key_for, keys_json, slot_param};
use crate::domain::entities::{RpcRequest, err_response, ok_response};
use regent_speech::call_voices::{
    CALL_LISTENERS, CallListener, ListenBody, WHISPER, call_listener, hosted_listener_ids,
    listen_request, parse_slot, parse_transcript, refusal, switch_on,
};
use serde_json::{Value, json};
use std::time::{Duration, Instant};

const ASR_VARS: Vars = Vars {
    provider: "REGENT_CALL_ASR",
    voice: None,
    model: "REGENT_CALL_ASR_MODEL",
    key: "REGENT_CALL_ASR_KEY",
    switch: "REGENT_CALL_ASR_KEY_SWITCH",
};

/// What `voice.call_listen_set` writes.
pub(super) fn call_listen_writes(params: &Value) -> Result<Vec<(&'static str, String)>, String> {
    choice_writes(params, &ASR_VARS, |p| {
        call_listener(p).map(|k| k.id).ok_or_else(|| {
            format!(
                "\"{p}\" isn't a call listener (whisper, {})",
                hosted_listener_ids()
            )
        })
    })
}

/// Half a second of 16 kHz silence: enough for every provider to accept the
/// key, too little to cost anything.
fn silent_wav() -> Vec<u8> {
    let quiet = regent_kernel::AudioBuffer::new(vec![0; 8_000], 16_000, 1);
    regent_speech::wav::encode(&quiet)
}

/// One utterance through a hosted listener; its transcript.
async fn listen(p: &CallListener, key: &str, model: &str, wav: Vec<u8>) -> Result<String, String> {
    if p.id == "nvidia" {
        // Over Riva's gRPC, like NVIDIA's voice.
        let channel = regent_speech::call_voices::riva::channel()?;
        return regent_speech::call_voices::riva_listen::recognize(&channel, key, &wav)
            .await
            .map_err(|(why, _)| why);
    }
    let req = listen_request(p.id, key, model, None)?;
    let client = reqwest::Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .timeout(Duration::from_secs(30))
        .build()
        .map_err(|e| e.to_string())?;
    let mut call = client.post(&req.url);
    for (name, value) in &req.headers {
        call = call.header(*name, value);
    }
    call = match req.body {
        ListenBody::Raw => call.body(wav),
        ListenBody::Form { file_field, fields } => {
            let file = reqwest::multipart::Part::bytes(wav)
                .file_name("test.wav")
                .mime_str("audio/wav")
                .map_err(|e| e.to_string())?;
            let form = fields
                .into_iter()
                .fold(reqwest::multipart::Form::new(), |f, (k, v)| f.text(k, v));
            call.multipart(form.part(file_field, file))
        }
    };
    let reply = call
        .send()
        .await
        .map_err(|e| format!("{} didn't answer ({})", p.label, e.without_url()))?;
    let status = reply.status();
    let bytes = reply
        .bytes()
        .await
        .map_err(|e| e.without_url().to_string())?;
    if !status.is_success() {
        let body = String::from_utf8_lossy(&bytes);
        return Err(refusal(p.label, status.as_u16(), &body, key));
    }
    let body: Value = serde_json::from_slice(&bytes).unwrap_or_default();
    parse_transcript(p.id, &body).ok_or_else(|| format!("{} sent no transcript", p.label))
}

impl Dispatcher {
    /// `voice.call_listen`: the choice, and each provider's keys (masked).
    pub(super) fn call_listen_get(&self, req: RpcRequest) {
        let dotenv = super::call_voice_ops::dotenv_value;
        let providers: Vec<Value> = CALL_LISTENERS
            .iter()
            .map(|p| {
                let keys = keys_json(p.key_var);
                let has_key = p.key_var.is_none() || !keys.is_empty();
                json!({"id": p.id, "label": p.label, "models": p.models,
                       "key_var": p.key_var, "has_key": has_key, "keys": keys})
            })
            .collect();
        let chosen = dotenv(ASR_VARS.provider).filter(|p| call_listener(p).is_some());
        let key = dotenv(ASR_VARS.key);
        let switch = dotenv(ASR_VARS.switch);
        self.send(ok_response(
            req.id,
            json!({
                "provider": chosen.unwrap_or_else(|| WHISPER.to_owned()),
                "model": dotenv(ASR_VARS.model).unwrap_or_default(),
                "key": key.as_deref().and_then(parse_slot).unwrap_or(1),
                "switch": switch_on(switch.as_deref()),
                "providers": providers,
            }),
        ));
    }

    /// `voice.call_listen_set {provider?, model?, key?, switch?}`: checked,
    /// written to `.env`, heard from the next turn.
    pub(super) fn call_listen_set(&self, req: RpcRequest) {
        let writes = call_listen_writes(&req.params);
        self.save_choice(
            req.id,
            writes,
            "saved; the call hears with it from your next turn",
        );
    }

    /// `voice.call_listen_test {provider?, model?, key?}`: half a second of
    /// silence through the hosted listener on one key; how long it took, or
    /// why it failed.
    pub(super) fn call_listen_test(&self, req: RpcRequest) {
        let dotenv = super::call_voice_ops::dotenv_value;
        let pick = |field: &str, var: &str| {
            let given = req.params.get(field).and_then(Value::as_str).map(str::trim);
            given
                .map(str::to_owned)
                .or_else(|| dotenv(var))
                .unwrap_or_default()
        };
        let id = pick("provider", ASR_VARS.provider);
        let Some(provider) = call_listener(&id).filter(|p| p.key_var.is_some()) else {
            let e = format!(
                "\"{id}\" isn't a hosted call listener ({})",
                hosted_listener_ids()
            );
            return self.send(err_response(req.id, -32000, e));
        };
        let slot = req.params.get("key").and_then(slot_param);
        let base = provider.key_var.unwrap_or_default();
        let (slot, key) = match key_for(provider.label, base, "REGENT_CALL_ASR", slot) {
            Ok(ok) => ok,
            Err(e) => return self.send(err_response(req.id, -32000, e)),
        };
        let model = Some(pick("model", ASR_VARS.model))
            .filter(|m| !m.is_empty())
            .unwrap_or_else(|| provider.models[0].to_owned());
        let out_tx = self.out_tx.clone();
        tokio::spawn(async move {
            let started = Instant::now();
            let reply = match listen(provider, &key, &model, silent_wav()).await {
                Ok(_) => ok_response(
                    req.id,
                    json!({"ok": true, "provider": provider.id, "model": model, "key": slot,
                           "ms": started.elapsed().as_millis()}),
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
#[path = "tests/call_listen_ops.rs"]
mod tests;
