//! The deacon talking to a hosted voice: a key from any slot, the voice list,
//! one test sentence. Keys only go to their provider's fixed host. Split from
//! `call_voice_ops.rs` (file-size rule).

use regent_speech::call_voices::{
    CallVoiceProvider, Gender, HostedRequest, KEY_SLOTS, VoiceInfo, call_voice, fixed_voices,
    hosted_ids, list_requests, parse_gender, parse_slot, parse_voices, pcm16le, refusal, riva,
    slot_var, speak_request, voice_info_request,
};
use serde_json::Value;
use std::time::Duration;

const TIMEOUT: Duration = Duration::from_secs(20);

/// A setting's current value in `$REGENT_HOME/.env` (what the voice server
/// reads), not this process's possibly older copy.
pub(in crate::application::dispatcher) fn dotenv_value(key: &str) -> Option<String> {
    let home = std::env::var("REGENT_HOME").ok()?;
    let text = std::fs::read_to_string(std::path::Path::new(&home).join(".env")).ok()?;
    let prefix = format!("{key}=");
    let value = text.lines().find_map(|line| {
        let value = line.trim().strip_prefix(&prefix)?;
        Some(value.trim().trim_matches('"'))
    })?;
    let opened = regent_kernel::key_lock::open(key, value).ok()?;
    Some(opened.into_owned())
}

/// A hosted provider, the slot used and its key, or why not. `slot`: the one
/// asked for; else the chosen one when it holds a key; else the first that
/// does.
pub(super) fn hosted_with_key(
    id: &str,
    slot: Option<u8>,
) -> Result<(&'static CallVoiceProvider, u8, String), String> {
    let provider = call_voice(id)
        .filter(|p| p.key_var.is_some())
        .ok_or_else(|| format!("\"{id}\" isn't a hosted call voice ({})", hosted_ids()))?;
    let base = provider.key_var.unwrap_or_default();
    let (slot, key) = key_for(provider.label, base, "REGENT_CALL_TTS", slot)?;
    Ok((provider, slot, key))
}

/// The slot used and its key from `base`'s slots: `slot` when asked for;
/// else the one `<prefix>_KEY` chooses when it holds a key; else the first
/// that does.
pub(in crate::application::dispatcher) fn key_for(
    label: &str,
    base: &str,
    prefix: &str,
    slot: Option<u8>,
) -> Result<(u8, String), String> {
    // A key saved since this deacon started counts.
    let _ = regent_tools::reload_credentials_from_dotenv();
    let key_in = |s: u8| {
        std::env::var(slot_var(base, s))
            .ok()
            .filter(|k| !k.trim().is_empty())
    };
    if let Some(s) = slot {
        let key = key_in(s).ok_or_else(|| format!("no {label} key in slot {s}"))?;
        return Ok((s, key));
    }
    let chosen = dotenv_value(&format!("{prefix}_KEY"))
        .as_deref()
        .and_then(parse_slot)
        .unwrap_or(1);
    std::iter::once(chosen)
        .chain(1..=KEY_SLOTS)
        .find_map(|s| key_in(s).map(|k| (s, k)))
        .ok_or_else(|| format!("no {label} key yet: add {base} in API Keys"))
}

/// Sends `req`; the body bytes, or the provider's refusal in words.
async fn send(req: HostedRequest, label: &str, key: &str) -> Result<Vec<u8>, String> {
    let client = reqwest::Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .timeout(TIMEOUT)
        .build()
        .map_err(|e| e.to_string())?;
    let mut call = if req.method == "GET" {
        client.get(&req.url)
    } else {
        client.post(&req.url)
    };
    for (name, value) in &req.headers {
        call = call.header(*name, value);
    }
    if let Some(body) = &req.body {
        call = call.json(body);
    }
    let reply = call
        .send()
        .await
        .map_err(|e| format!("{label} didn't answer ({})", e.without_url()))?;
    let status = reply.status();
    let bytes = reply
        .bytes()
        .await
        .map_err(|e| e.without_url().to_string())?;
    if status.is_success() {
        Ok(bytes.to_vec())
    } else {
        let body = String::from_utf8_lossy(&bytes);
        Err(refusal(label, status.as_u16(), &body, key))
    }
}

/// The provider's voices: its fixed list, then every list it answers with.
pub(super) async fn voices(p: &CallVoiceProvider, key: &str) -> Result<Vec<VoiceInfo>, String> {
    if p.id == "nvidia" {
        return riva::voices(&riva::channel()?, key)
            .await
            .map_err(|(why, _)| why);
    }
    let mut out = fixed_voices(p.id);
    for req in list_requests(p.id, key)? {
        let bytes = send(req, p.label, key).await?;
        let body: Value = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
        for v in parse_voices(p.id, &body) {
            if !out.iter().any(|o| o.id == v.id) {
                out.push(v);
            }
        }
    }
    Ok(out)
}

/// What the provider says of one voice's gender. `None` when it doesn't.
pub(super) async fn voice_gender(id: &str, voice: &str) -> Option<Gender> {
    let (provider, _, key) = hosted_with_key(id, None).ok()?;
    let req = voice_info_request(provider.id, &key, voice)?;
    let bytes = send(req, provider.label, &key).await.ok()?;
    parse_gender(provider.id, &serde_json::from_slice(&bytes).ok()?)
}

/// One sentence through the hosted voice; how many audio bytes came back.
pub(super) async fn speak(
    p: &CallVoiceProvider,
    key: &str,
    voice: &str,
    model: &str,
    text: &str,
) -> Result<usize, String> {
    let bytes = if p.id == "nvidia" {
        let channel = riva::channel()?;
        let spoken = riva::speak(&channel, key, voice, text).await;
        spoken.map_err(|(why, _)| why)?
    } else {
        send(speak_request(p.id, key, voice, model, text)?, p.label, key).await?
    };
    if pcm16le(&bytes).is_empty() {
        return Err(format!("{} sent no audio", p.label));
    }
    Ok(bytes.len())
}
