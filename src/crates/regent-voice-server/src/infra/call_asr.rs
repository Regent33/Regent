//! The call's listening: the hosted speech-to-text picked in Settings →
//! Voice (`REGENT_CALL_ASR`, with `_MODEL`, `_KEY` and `_KEY_SWITCH`), else
//! Whisper on this computer. Read from `.env` on every turn, so a change
//! hears the next one. The whole utterance goes in one request. When the
//! chosen one can't hear a turn, every other hosted one with a key stands in,
//! then Whisper, the last resort; Whisper chosen, it hears first and the
//! hosted ones stand in for it. The log says why, never with the key. Butler
//! and Regent anywhere both listen through here.

use super::engines::AsrEngine;
use super::hosted as link;
use super::key_ring::{Failure, KeyRing, Keys, Lookup, all_keys, keys, set};
use super::riva_link::RivaLink;
use super::spawn::live_env;
use regent_speech::call_voices::{
    CALL_LISTENERS, CallListener, ListenBody, another_key_may_help, call_listener, listen_request,
    parse_transcript, refusal, riva_listen,
};
use reqwest::blocking::multipart::{Form, Part};
use std::sync::Arc;
use std::time::Duration;

/// A hosted transcription taking longer than this is heard locally instead.
const HOSTED_TIMEOUT: Duration = Duration::from_secs(30);

pub struct CallAsr {
    local: Option<Arc<dyn AsrEngine>>,
    env: Lookup,
    ring: KeyRing,
    /// NVIDIA's gRPC connection, kept between turns.
    riva: RivaLink,
}

struct Hosted {
    provider: &'static CallListener,
    keys: Keys,
    model: String,
}

impl CallAsr {
    #[must_use]
    pub fn new(local: Option<Arc<dyn AsrEngine>>) -> Self {
        Self::with_env(local, Box::new(live_env))
    }

    fn with_env(local: Option<Arc<dyn AsrEngine>>, env: Lookup) -> Self {
        Self {
            local,
            env,
            ring: KeyRing::new("asr"),
            riva: RivaLink::default(),
        }
    }
}

/// The hosted listener picked, if any. `Err`: picked but no key yet.
fn hosted(env: &Lookup) -> Result<Option<Hosted>, String> {
    let id = env("REGENT_CALL_ASR").unwrap_or_default();
    let Some(provider) = call_listener(&id).filter(|p| p.key_var.is_some()) else {
        return Ok(None);
    };
    let base = provider.key_var.unwrap_or_default();
    let keys = keys(env, base, "REGENT_CALL_ASR")
        .ok_or_else(|| format!("no {} key yet ({base})", provider.label))?;
    let model = set(env("REGENT_CALL_ASR_MODEL")).unwrap_or_else(|| provider.models[0].to_owned());
    Ok(Some(Hosted {
        provider,
        keys,
        model,
    }))
}

/// Who may hear a turn, in order: (Whisper first?, the hosted ones, why the
/// chosen hosted one can't hear, if it can't).
fn plan(env: &Lookup) -> (bool, Vec<Hosted>, Option<String>) {
    let (chosen, unusable) = match hosted(env) {
        Ok(h) => (h, None),
        Err(why) => (None, Some(why)),
    };
    let picked =
        call_listener(&env("REGENT_CALL_ASR").unwrap_or_default()).filter(|p| p.key_var.is_some());
    let stand_ins = CALL_LISTENERS
        .iter()
        .filter(|p| Some(p.id) != picked.map(|c| c.id))
        .filter_map(|provider| {
            Some(Hosted {
                provider,
                keys: all_keys(env, provider.key_var?)?,
                model: provider.models[0].to_owned(),
            })
        });
    (
        picked.is_none(),
        chosen.into_iter().chain(stand_ins).collect(),
        unusable,
    )
}

/// One utterance to a hosted listener; its transcript, empty when it heard
/// nothing.
pub fn listen(
    provider: &CallListener,
    key: &str,
    model: &str,
    hint: Option<&str>,
    wav: &[u8],
) -> Result<String, Failure> {
    let label = provider.label;
    let req = listen_request(provider.id, key, model, hint).map_err(Failure::other)?;
    let mut call = link::post(provider.id, &req.url)?.timeout(HOSTED_TIMEOUT);
    for (name, value) in &req.headers {
        call = call.header(*name, value);
    }
    call = match req.body {
        ListenBody::Raw => call.body(wav.to_vec()),
        ListenBody::Form { file_field, fields } => {
            let file = Part::bytes(wav.to_vec())
                .file_name("turn.wav")
                .mime_str("audio/wav")
                .map_err(|e| Failure::other(e.to_string()))?;
            let form = fields
                .into_iter()
                .fold(Form::new(), |form, (name, value)| form.text(name, value));
            call.multipart(form.part(file_field, file))
        }
    };
    let reply = call
        .send()
        .map_err(|e| Failure::other(format!("{label} didn't answer ({})", e.without_url())))?;
    let status = reply.status().as_u16();
    let bytes = reply
        .bytes()
        .map_err(|e| Failure::other(format!("{label}: {}", e.without_url())))?;
    link::finished(provider.id);
    if !(200..300).contains(&status) {
        return Err(Failure {
            why: refusal(label, status, &String::from_utf8_lossy(&bytes), key),
            next_key: another_key_may_help(status),
        });
    }
    let body = serde_json::from_slice(&bytes).unwrap_or_default();
    parse_transcript(provider.id, &body)
        .ok_or_else(|| Failure::other(format!("{label} sent no transcript")))
}

mod realtime;

impl AsrEngine for CallAsr {
    fn transcribe(&self, audio: &[u8], language: Option<&str>) -> Result<String, String> {
        self.recognize(audio, language, false, &mut || None)
    }

    fn transcribe_call(
        &self,
        audio: &[u8],
        language: Option<&str>,
        prepared: &mut dyn FnMut() -> Option<String>,
    ) -> Result<String, String> {
        self.recognize(audio, language, true, prepared)
    }

    fn local_preview(&self) -> Option<(Arc<dyn AsrEngine>, Option<String>)> {
        let selected = (self.env)("REGENT_CALL_ASR").unwrap_or_default();
        if call_listener(&selected)
            .is_some_and(|provider| provider.key_var.is_some() && provider.id != "nvidia")
        {
            return None;
        }
        Some((self.local.clone()?, (self.env)("REGENT_WHISPER_LANG")))
    }

    fn on_this_computer(&self) -> Option<Arc<dyn AsrEngine>> {
        self.local.clone()
    }

    fn warm(&self) {
        match hosted(&self.env) {
            Ok(Some(h)) if h.provider.id == "nvidia" => self.riva.warm(),
            Ok(Some(h)) => link::warm(h.provider.id),
            _ => {}
        }
    }

    fn unload(&self) {
        self.local.iter().for_each(|local| local.unload());
    }

    /// Beside a hosted listener too: it hears ahead (`turn::early`).
    fn wake(&self) {
        self.local.iter().for_each(|local| local.wake());
    }

    fn hosted_active(&self) -> bool {
        hosted(&self.env).is_ok_and(|h| h.is_some())
    }
}

#[cfg(test)]
#[path = "tests/call_asr.rs"]
mod tests;
