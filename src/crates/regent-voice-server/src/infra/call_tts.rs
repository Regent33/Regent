//! The call's voice: the hosted one picked in Settings → Voice
//! (`REGENT_CALL_TTS`, with `_VOICE`, `_MODEL`, `_KEY` and `_KEY_SWITCH`),
//! else Kokoro on this computer. All read from `.env` on every sentence, like
//! Kokoro's speaker, so a change speaks on the next one. A provider holding
//! several keys tries the chosen one first, and on a key refused for being
//! bad, out of credit or limited, the next. When the chosen voice can't speak
//! at all, every other hosted voice with a key (and a voice every account
//! has) stands in, then Kokoro, the last resort. Kokoro chosen: it speaks
//! first and the hosted ones stand in for it. The log says why, never with a
//! key, and a provider that failed rests a while instead of costing every
//! sentence a failed request.

mod opening;
mod pcm;
mod send;
mod stream;

use super::engines::TtsEngine;
use super::key_ring::{KeyRing, Keys, Lookup, all_keys, keys, set};
use super::riva_link::RivaLink;
use super::spawn::live_env;
use regent_kernel::AudioBuffer;
use regent_speech::call_voices::{
    CALL_VOICES, CallVoiceProvider, Gender, call_voice, kokoro_gender,
};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

pub struct CallTts {
    local: Option<Arc<dyn TtsEngine>>,
    env: Lookup,
    ring: KeyRing,
    /// NVIDIA's gRPC connection, kept between sentences.
    riva: RivaLink,
    /// Each chosen voice's gender, once asked ("cartesia:<id>").
    genders: Mutex<HashMap<String, Option<Gender>>>,
}

struct Hosted {
    provider: &'static CallVoiceProvider,
    keys: Keys,
    voice: String,
    model: String,
}

/// Who may speak a sentence, in order (see the module comment).
struct Plan {
    /// Kokoro is the choice: it speaks first.
    local_first: bool,
    hosted: Vec<Hosted>,
    /// Why the chosen hosted voice can't speak, if it can't.
    unusable: Option<String>,
}

impl CallTts {
    #[must_use]
    pub fn new(local: Option<Arc<dyn TtsEngine>>) -> Self {
        Self::with_env(local, Box::new(live_env))
    }

    pub(super) fn with_env(local: Option<Arc<dyn TtsEngine>>, env: Lookup) -> Self {
        Self {
            local,
            env,
            ring: KeyRing::new("tts"),
            riva: RivaLink::default(),
            genders: Mutex::new(HashMap::new()),
        }
    }

    fn speak(&self, h: Hosted, text: &str) -> Result<AudioBuffer, String> {
        let (provider, voice, model) = (h.provider, &h.voice, &h.model);
        self.ring.run(provider.id, h.keys, |key| {
            send::speak(&self.riva, provider, key, voice, model, text)
        })
    }

    /// The chosen voice's gender: asked of its provider once per voice, else
    /// the Kokoro speaker's.
    fn gender(&self, chosen: Option<&Hosted>) -> Gender {
        let kokoro = || kokoro_gender((self.env)("REGENT_KOKORO_SPEAKER").as_deref());
        let Some(h) = chosen else { return kokoro() };
        let mut known = self.genders.lock().unwrap_or_else(|e| e.into_inner());
        let said = *known
            .entry(format!("{}:{}", h.provider.id, h.voice))
            .or_insert_with(|| {
                let key = h.keys.order.first().map_or("", |(_, k)| k.as_str());
                send::voice_gender(h.provider.id, key, &h.voice)
            });
        said.unwrap_or_else(kokoro)
    }
}

/// The chosen hosted voice, if one is picked. `Err`: picked but not usable yet.
fn hosted(env: &Lookup) -> Result<Option<Hosted>, String> {
    let id = env("REGENT_CALL_TTS").unwrap_or_default();
    let Some(provider) = call_voice(&id).filter(|p| p.key_var.is_some()) else {
        return Ok(None);
    };
    let base = provider.key_var.unwrap_or_default();
    let keys = keys(env, base, "REGENT_CALL_TTS")
        .ok_or_else(|| format!("no {} key yet ({base})", provider.label))?;
    // None picked yet: its stock voice, a man's or a woman's like the Kokoro
    // voice picked. NVIDIA chosen with no voice used to be passed over
    // entirely (owner, 2026-10-20: "Nvidia voice don't work").
    let speaker = env("REGENT_KOKORO_SPEAKER");
    let stock = || {
        let voices = provider.stock_voices?;
        Some(voices[kokoro_gender(speaker.as_deref()).index()].to_owned())
    };
    let voice = set(env("REGENT_CALL_TTS_VOICE"))
        .or_else(stock)
        .ok_or_else(|| format!("no {} voice picked", provider.label))?;
    let model = set(env("REGENT_CALL_TTS_MODEL")).unwrap_or_else(|| provider.models[0].to_owned());
    Ok(Some(Hosted {
        provider,
        keys,
        voice,
        model,
    }))
}

/// `gender`: the chosen voice's (from it when hosted, else from the Kokoro
/// speaker picked), so a stand-in sounds like it.
fn plan(env: &Lookup, gender: impl FnOnce(Option<&Hosted>) -> Gender) -> Plan {
    let (chosen, unusable) = match hosted(env) {
        Ok(h) => (h, None),
        Err(why) => (None, Some(why)),
    };
    let picked =
        call_voice(&env("REGENT_CALL_TTS").unwrap_or_default()).filter(|p| p.key_var.is_some());
    // Metadata can involve a network call. Only resolve it for a usable backup.
    let like = std::cell::LazyCell::new(|| gender(chosen.as_ref()).index());
    let stand_ins = CALL_VOICES
        .iter()
        .filter(|p| p.stands_in && Some(p.id) != picked.map(|c| c.id));
    let stand_ins = stand_ins.filter_map(|provider| {
        let voices = provider.stock_voices?;
        let keys = all_keys(env, provider.key_var?)?;
        Some(Hosted {
            provider,
            keys,
            voice: voices[*like].to_owned(),
            model: provider.models[0].to_owned(),
        })
    });
    let backups: Vec<_> = stand_ins.collect();
    Plan {
        local_first: picked.is_none(),
        hosted: chosen.into_iter().chain(backups).collect(),
        unusable,
    }
}

impl CallTts {
    fn synthesize_with<T>(
        &self,
        speak_local: impl Fn(&Arc<dyn TtsEngine>) -> Result<T, String>,
        mut speak: impl FnMut(Hosted) -> Result<T, String>,
    ) -> Result<T, String> {
        // A successful chosen voice needs no stand-in metadata. In particular,
        // Cartesia's voice-details request can take five seconds on its own.
        let mut attempted = None;
        let preferred = hosted(&self.env);
        if matches!(&preferred, Ok(None))
            && let Some(local) = &self.local
        {
            match speak_local(local) {
                Ok(audio) => return Ok(audio),
                Err(why) => self
                    .ring
                    .note(&format!("Kokoro: {why}; a hosted voice stands in")),
            }
        }
        if let Ok(Some(h)) = preferred
            && let Some(h) = self.ring.awake(vec![h], |h| h.provider.id, true).pop()
        {
            let id = h.provider.id;
            match speak(h) {
                Ok(audio) => {
                    self.ring.wake(id);
                    return Ok(audio);
                }
                Err(why) => {
                    attempted = Some(id);
                    self.ring.rest(id);
                    self.ring.note(&format!("{why}; trying the next voice"));
                }
            }
        }
        let plan = plan(&self.env, |chosen| self.gender(chosen));
        if let Some(why) = &plan.unusable {
            self.ring.note(&format!("{why}; another voice speaks"));
        }
        let kokoro_after = !plan.local_first && self.local.is_some();
        let chosen = plan
            .hosted
            .first()
            .map(|h| h.provider.id)
            .filter(|_| plan.unusable.is_none());
        for h in self
            .ring
            .awake(plan.hosted, |h| h.provider.id, kokoro_after)
        {
            let (id, label, voice) = (h.provider.id, h.provider.label, h.voice.clone());
            if Some(id) == attempted {
                continue;
            }
            match speak(h) {
                Ok(audio) => {
                    self.ring.wake(id);
                    if Some(id) != chosen || plan.local_first {
                        // Said once while it lasts: which voice is standing in.
                        self.ring.note(&format!(
                            "{label} is speaking ({voice}) in the chosen voice's place"
                        ));
                    }
                    return Ok(audio);
                }
                Err(why) => {
                    self.ring.rest(id);
                    self.ring.note(&format!("{why}; trying the next voice"));
                }
            }
        }
        let local =
            self.local.as_ref().filter(|_| !plan.local_first).ok_or(
                "no voice could speak: neither Kokoro nor a hosted voice (Settings → Voice)",
            )?;
        speak_local(local)
    }
}

#[cfg(test)]
#[path = "call_tts_tests.rs"]
mod tests;
