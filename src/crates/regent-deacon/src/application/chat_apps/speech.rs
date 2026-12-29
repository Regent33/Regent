//! Voice notes: what hears them and what speaks the answer.

use super::var;
use crate::application::speech_factory::{make_asr, make_tts};
use crate::domain::config::DeaconConfig;
use crate::infra::speech_http::ReqwestExecutor;
use regent_kernel::{AsrProvider, TtsProvider};
use regent_speech::{OpenAiCompatAsr, OpenAiCompatTts};
use std::sync::Arc;

type Voice = (Arc<dyn AsrProvider>, Arc<dyn TtsProvider>);

/// `speech` in config.yaml when it is on, or a server of the owner's own at
/// `REGENT_SPEECH_BASE_URL`. `None`: a voice note is answered with how to turn
/// voice on.
pub(super) fn of(config: &DeaconConfig) -> Option<Voice> {
    let exec = Arc::new(ReqwestExecutor::new());
    if let Some(base) = var("REGENT_SPEECH_BASE_URL") {
        let or = |name: &str, usual: &str| var(name).unwrap_or_else(|| usual.to_owned());
        let key = or("REGENT_SPEECH_API_KEY", "");
        let name = or("REGENT_SPEECH_PROVIDER", "speech");
        let hears = or("REGENT_SPEECH_ASR_MODEL", "qwen3-asr-1.7b");
        let speaks = or("REGENT_SPEECH_TTS_MODEL", "qwen3-tts-1.7b");
        let (exec2, name2) = (Arc::clone(&exec), name.clone());
        let asr = OpenAiCompatAsr::new(name, base.clone(), key.clone(), hears, exec);
        let tts = OpenAiCompatTts::new(name2, base, key, speaks, exec2);
        return Some((Arc::new(asr), Arc::new(tts)));
    }
    let speech = &config.speech;
    if !speech.enabled {
        return None;
    }
    let built = make_asr(speech, Arc::clone(&exec)).and_then(|a| Ok((a, make_tts(speech, exec)?)));
    built
        .map_err(|error| tracing::warn!(error, "voice not enabled"))
        .ok()
}
