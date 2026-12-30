//! Whether a call speaks with a woman's or a man's voice: the App draws the
//! face that goes with it, and a face picked there gets a voice like it.

use super::fetch::{dotenv_value, hosted_with_key, voice_gender, voices};
use crate::application::dispatcher::Dispatcher;
use crate::domain::entities::{RpcRequest, err_response, ok_response};
use regent_speech::call_voices::{Gender, kokoro_gender, kokoro_like, like, named_gender};
use regent_speech::live;
use serde_json::json;

/// The hosted voice whose provider has to be asked: its id and the voice.
type Unknown = (String, String);

/// The gender as far as the settings (`get`) tell. A hosted voice without a
/// key (`has_key`) doesn't speak: the one standing in is like Kokoro's.
fn known(
    get: impl Fn(&str) -> Option<String>,
    has_key: impl Fn(&str) -> bool,
) -> Result<Gender, Unknown> {
    let set = |name: &str| get(name).filter(|v| !v.trim().is_empty());
    let live = live::parse(&set(live::SETTING).unwrap_or_default());
    let wished = set(live::LIKE);
    if let Some(choice) = live.ok().flatten()
        && let Some(gender) = choice.model.gender(wished.as_deref())
    {
        return Ok(gender);
    }
    let hosted = set("REGENT_CALL_TTS").filter(|id| has_key(id));
    let Some((id, voice)) = hosted.zip(set("REGENT_CALL_TTS_VOICE")) else {
        return Ok(kokoro_gender(set("REGENT_KOKORO_SPEAKER").as_deref()));
    };
    named_gender(&id, &voice).ok_or((id, voice))
}

/// Whether it is Ruth who speaks on a call: a woman's voice, as far as the
/// settings tell, else the character that was picked last.
pub fn ruth_speaks() -> bool {
    let is = known(dotenv_value, |id| hosted_with_key(id, None).is_ok());
    match is {
        Ok(gender) => gender == Gender::Female,
        Err(_) => dotenv_value(live::LIKE).as_deref() == Some(Gender::Female.word()),
    }
}

/// The settings that make a call speak like `wanted`: of the live model, the
/// hosted voice or Kokoro, whichever speaks now. The other two follow, so the
/// one that stands in for it is no stranger.
async fn writes_for(wanted: Gender) -> Result<Vec<(&'static str, String)>, String> {
    let speaker = dotenv_value("REGENT_KOKORO_SPEAKER");
    let mut writes = vec![(live::LIKE, wanted.word().to_owned())];
    if kokoro_gender(speaker.as_deref()) != wanted {
        writes.push(("REGENT_KOKORO_SPEAKER", kokoro_like(wanted).to_string()));
    }
    let Some(id) = dotenv_value("REGENT_CALL_TTS") else {
        return Ok(writes);
    };
    let Ok((provider, _, key)) = hosted_with_key(&id, None) else {
        return Ok(writes); // Kokoro, or a voice without a key: Kokoro speaks.
    };
    let now = dotenv_value("REGENT_CALL_TTS_VOICE").unwrap_or_default();
    let is = match named_gender(&id, &now) {
        None if !now.is_empty() => voice_gender(&id, &now).await,
        known => known,
    };
    if is == Some(wanted) {
        return Ok(writes);
    }
    let voice = match provider.stock_voices {
        Some(stock) => stock[wanted.index()].to_owned(),
        None => like(&id, &voices(provider, &key).await?, wanted).ok_or_else(|| {
            format!(
                "{} doesn't say which of its voices is one like that: pick one under Voice",
                provider.label
            )
        })?,
    };
    writes.push(("REGENT_CALL_TTS_VOICE", voice));
    Ok(writes)
}

impl Dispatcher {
    /// `voice.gender_set {gender: "female" | "male"}`: the character was picked,
    /// so the call speaks with a voice like it from its next sentence.
    pub(in crate::application::dispatcher) fn voice_gender_set(&self, req: RpcRequest) {
        let wanted = match req.params["gender"].as_str() {
            Some("female") => Gender::Female,
            Some("male") => Gender::Male,
            _ => {
                return self.send(err_response(
                    req.id,
                    -32602,
                    "gender must be female or male",
                ));
            }
        };
        let out_tx = self.out_tx.clone();
        tokio::spawn(async move {
            let saved = writes_for(wanted).await.and_then(|writes| {
                (writes.iter())
                    .try_for_each(|(var, value)| regent_tools::upsert_env_var(var, value))
            });
            let reply = match saved {
                Ok(()) => ok_response(req.id, json!({"gender": wanted.word()})),
                Err(why) => err_response(req.id, -32000, why),
            };
            if let Ok(line) = serde_json::to_string(&reply) {
                out_tx.send(line).ok();
            }
        });
    }

    /// `voice.gender`: `{gender: "female" | "male"}` of the voice a call
    /// speaks with. Asking a provider is free, but takes a moment.
    // ponytail: asked anew each time a call opens; keep the answers if that
    // ever shows.
    pub(in crate::application::dispatcher) fn voice_gender(&self, req: RpcRequest) {
        let out_tx = self.out_tx.clone();
        tokio::spawn(async move {
            let gender = match known(dotenv_value, |id| hosted_with_key(id, None).is_ok()) {
                Ok(gender) => gender,
                Err((id, voice)) => voice_gender(&id, &voice).await.unwrap_or_else(|| {
                    kokoro_gender(dotenv_value("REGENT_KOKORO_SPEAKER").as_deref())
                }),
            };
            let reply = ok_response(req.id, json!({"gender": gender.word()}));
            if let Ok(line) = serde_json::to_string(&reply) {
                out_tx.send(line).ok();
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn with(pairs: &[(&str, &str)], has_key: bool) -> Result<Gender, Unknown> {
        let get = |name: &str| {
            let (_, value) = pairs.iter().find(|(n, _)| *n == name)?;
            Some((*value).to_owned())
        };
        known(get, |_| has_key)
    }

    #[test]
    fn the_voice_that_really_speaks_decides() {
        assert_eq!(with(&[], false), Ok(Gender::Male), "Michael, the default");
        let bella = ("REGENT_KOKORO_SPEAKER", "1");
        assert_eq!(with(&[bella], false), Ok(Gender::Female));
        let george = ("REGENT_KOKORO_SPEAKER", "9");
        assert_eq!(with(&[george], false), Ok(Gender::Male));
        let nova = [
            george,
            ("REGENT_CALL_TTS", "openai"),
            ("REGENT_CALL_TTS_VOICE", "nova"),
        ];
        assert_eq!(with(&nova, true), Ok(Gender::Female));
        assert_eq!(
            with(&nova, false),
            Ok(Gender::Male),
            "no key: one like George"
        );
        let unpicked = [
            george,
            ("REGENT_CALL_TTS", "openai"),
            ("REGENT_CALL_TTS_VOICE", ""),
        ];
        assert_eq!(with(&unpicked, true), Ok(Gender::Male));
    }

    #[test]
    fn a_live_model_speaks_with_its_own_voice() {
        let gemini = live::select("gemini-live-1", 1, "").unwrap();
        let live = [(live::SETTING, gemini.as_str())];
        assert_eq!(with(&live, false), Ok(Gender::Male));
        let qwen = live::select("qwen3.5-omni-flash-realtime", 1, "").unwrap();
        let live = [
            (live::SETTING, qwen.as_str()),
            ("REGENT_KOKORO_SPEAKER", "1"),
        ];
        assert_eq!(with(&live, false), Ok(Gender::Male));
        assert_eq!(with(&[(live::SETTING, "off")], false), Ok(Gender::Male));
        let hers = [(live::SETTING, gemini.as_str()), (live::LIKE, "female")];
        assert_eq!(with(&hers, false), Ok(Gender::Female), "as picked");
    }

    #[test]
    fn only_a_voice_nobody_here_knows_is_asked_about() {
        let own = [
            ("REGENT_CALL_TTS", "cartesia"),
            ("REGENT_CALL_TTS_VOICE", "abc"),
        ];
        assert_eq!(with(&own, true), Err(("cartesia".into(), "abc".into())));
    }
}
