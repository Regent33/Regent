//! Speech provider resolution + the `voice.*` payload builders, mirroring
//! `provider_factory.rs`. The default backend is the OpenAI-compatible remote
//! adapter (OpenAI / Groq / **DashScope-Qwen**). Butler's native local call
//! server is Whisper + Kokoro; these compatibility builders serve the other
//! voice surfaces. These are pure functions (config + env) so the dispatcher handlers
//! stay thin and testable; the live ASR/TTS builders that need an
//! `HttpExecutor` arrive with the reqwest wiring.

use crate::domain::config::{SpeechConfig, WeightFile};
use regent_kernel::{AsrProvider, TtsProvider};
use regent_speech::call_voices::kokoro_speaker;
use regent_speech::{HttpExecutor, ModelFile, ModelKind, ModelSpec, catalog};
use serde_json::{Value, json};
use std::sync::Arc;

pub use regent_speech::factory::{needs_key, resolve_base, resolve_key};

/// True when a provider is configured enough to use: a known base URL, and a key
/// if it needs one. `local` is available as soon as it's configured (reachability
/// of the localhost server is proven by `voice.test`, not here).
#[must_use]
pub fn provider_available(provider: &str, base_override: &str) -> bool {
    resolve_base(provider, base_override).is_some()
        && (!needs_key(provider) || !resolve_key(provider).is_empty())
}

/// Build the configured ASR provider, or an error naming what to fix.
pub fn make_asr<E: HttpExecutor + ?Sized + 'static>(
    cfg: &SpeechConfig,
    exec: Arc<E>,
) -> Result<Arc<dyn AsrProvider>, String> {
    let asr = &cfg.asr;
    regent_speech::factory::build_asr(&asr.provider, &asr.base_url, &asr.model, exec)
}

/// Build the configured TTS provider, or an error naming what to fix.
pub fn make_tts<E: HttpExecutor + ?Sized + 'static>(
    cfg: &SpeechConfig,
    exec: Arc<E>,
) -> Result<Arc<dyn TtsProvider>, String> {
    let tts = &cfg.tts;
    regent_speech::factory::build_tts(&tts.provider, &tts.base_url, &tts.model, exec)
}

/// The `voice.status` payload — pure given resolved availability, except for
/// `whisper_size`: `REGENT_WHISPER_SIZE` lives in `.env`, not `SpeechConfig`
/// (see `voice_set_ops::voice_set`), and `upsert_env_var` hot-applies it to
/// this process, so reading it here reflects a `voice.set` immediately —
/// matching `resolve_key`'s direct `std::env::var` use elsewhere in this file.
/// Defaults to `"small"`, mirroring `regent-voice-server`'s own fallback, so
/// the picker always shows the size actually in effect.
#[must_use]
pub fn voice_status(cfg: &SpeechConfig, asr_available: bool, tts_available: bool) -> Value {
    json!({
        "enabled": cfg.enabled,
        "models_dir": cfg.models_dir,
        "asr": { "provider": cfg.asr.provider, "model": cfg.asr.model, "available": asr_available },
        "tts": { "provider": cfg.tts.provider, "model": cfg.tts.model, "available": tts_available },
        "vision": { "provider": cfg.vision.provider, "model": cfg.vision.model },
        "call": { "fast_model": cfg.call.fast_model },
        "whisper_size": std::env::var("REGENT_WHISPER_SIZE").unwrap_or_else(|_| "small".into()),
        // Empty = auto-detect language (the picker maps "" → "Auto").
        "whisper_lang": std::env::var("REGENT_WHISPER_LANG").unwrap_or_default(),
        // Local call TTS voice + rate — same .env-backed pattern as
        // whisper_size; what is in effect when none was picked.
        "kokoro_speaker": kokoro_speaker(std::env::var("REGENT_KOKORO_SPEAKER").ok().as_deref())
            .to_string(),
        "kokoro_speed": std::env::var("REGENT_KOKORO_SPEED").unwrap_or_else(|_| "1".into()),
    })
}

/// The `voice.models` payload: the configured providers/models, the ids that
/// can serve each kind, and (additive) the full catalog so a picker can show
/// labels, blurbs, key vars and defaults without hardcoding a second copy of
/// the table. Every listed id resolves — the lists are derived from the same
/// catalog the factory dispatches on.
#[must_use]
pub fn voice_models(cfg: &SpeechConfig) -> Value {
    let catalog: Vec<Value> = catalog::SPEECH_PROVIDERS
        .iter()
        .map(|p| {
            json!({
                "id": p.id,
                "label": p.label,
                "blurb": p.blurb,
                "base_url": p.base_url,
                "key_var": p.key_var,
                "asr_model": p.asr_model,
                "tts_model": p.tts_model,
                "hosted": p.hosted,
            })
        })
        .collect();
    json!({
        "asr": {
            "configured": { "provider": cfg.asr.provider, "model": cfg.asr.model },
            "builtins": catalog::asr_ids(),
        },
        "tts": {
            "configured": { "provider": cfg.tts.provider, "model": cfg.tts.model },
            "builtins": catalog::tts_ids(),
        },
        "catalog": catalog,
    })
}

/// Build the model-download specs for the configured local weights — one spec
/// per kind that has `weights` set. Empty when nothing is configured to download
/// (a hosted provider, or a localhost server you run yourself). The spec id is
/// the configured model name, so files cache under `<models_dir>/<kind>/<model>`.
#[must_use]
pub fn weight_specs(cfg: &SpeechConfig) -> Vec<ModelSpec> {
    let mut specs = Vec::new();
    if !cfg.asr.weights.is_empty() {
        specs.push(ModelSpec {
            kind: ModelKind::Asr,
            id: cfg.asr.model.clone(),
            files: cfg.asr.weights.iter().map(to_model_file).collect(),
        });
    }
    if !cfg.tts.weights.is_empty() {
        specs.push(ModelSpec {
            kind: ModelKind::Tts,
            id: cfg.tts.model.clone(),
            files: cfg.tts.weights.iter().map(to_model_file).collect(),
        });
    }
    specs
}

fn to_model_file(w: &WeightFile) -> ModelFile {
    ModelFile {
        name: w.name.clone(),
        url: w.url.clone(),
        sha256: w.sha256.clone(),
    }
}

#[cfg(test)]
#[path = "speech_factory_tests.rs"]
mod tests;
