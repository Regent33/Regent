//! Speech provider resolution and construction, from a provider id plus the
//! configured base URL / model. Pure (env + catalog), so the deacon and the
//! gateway build the same ASR/TTS from `speech:` in config.yaml.

use crate::{HttpExecutor, OpenAiCompatAsr, OpenAiCompatTts, catalog};
use regent_kernel::{AsrProvider, TtsProvider};
use std::sync::Arc;

/// Resolve the OpenAI-compatible base URL for a provider, honoring an explicit
/// `override_url`. Known ids come from [`regent_speech::catalog`]; `None` ⇒ an
/// unknown id with no override, which the live builder rejects with a message
/// naming the fix.
///
/// The override is checked FIRST and short-circuits the table on purpose: it is
/// how an unlisted host, a moved self-hosted port, or Azure's per-deployment URL
/// reaches the adapter without waiting for a release.
#[must_use]
pub fn resolve_base(provider: &str, override_url: &str) -> Option<String> {
    let trimmed = override_url.trim();
    if !trimmed.is_empty() {
        return Some(trimmed.to_owned());
    }
    // An empty catalog base means "no fixed host" (Azure/RunPod/custom) — treat
    // it as unresolved so the caller's error tells the user to set base_url.
    catalog::find(provider)
        .filter(|p| !p.base_url.is_empty())
        .map(|p| p.base_url.to_owned())
}

/// Whether a provider needs an API key — true for hosted APIs, false for a
/// server you run yourself. Unknown ids are assumed to need one (they are
/// reached via `base_url`, and a hosted endpoint is the safer assumption than
/// silently sending an unauthenticated request).
#[must_use]
pub fn needs_key(provider: &str) -> bool {
    catalog::find(provider).is_none_or(|p| p.key_var.is_some())
}

/// Resolve a provider's API key from the environment: the catalog's own var
/// for it and nothing else, so no key reaches a host it was not issued for. An
/// unlisted provider is reached through `base_url`, which makes it a custom
/// endpoint: it reads `REGENT_SPEECH_API_KEY`, exactly like `custom`. Keys are
/// loaded into the process env at boot.
#[must_use]
pub fn resolve_key(provider: &str) -> String {
    let var = match catalog::find(provider) {
        Some(p) => p.key_var,
        None => Some("REGENT_SPEECH_API_KEY"),
    };
    var.and_then(|var| std::env::var(var).ok())
        .filter(|v| !v.trim().is_empty())
        .unwrap_or_default()
}

/// The configured model for a kind, falling back to the catalog's default when
/// the config leaves it empty — so switching provider without also editing the
/// model id lands on something that actually exists on that endpoint.
pub fn model_for(configured: &str, provider: &str, kind: ModelKindHint) -> String {
    let configured = configured.trim();
    if !configured.is_empty() {
        return configured.to_owned();
    }
    catalog::find(provider)
        .and_then(|p| match kind {
            ModelKindHint::Asr => p.asr_model,
            ModelKindHint::Tts => p.tts_model,
        })
        .unwrap_or_default()
        .to_owned()
}

#[derive(Clone, Copy)]
pub enum ModelKindHint {
    Asr,
    Tts,
}

/// Build the ASR provider for `provider` (+ optional `base_url` / `model`
/// overrides from config), or an error naming what to fix.
pub fn build_asr<E: HttpExecutor + ?Sized + 'static>(
    provider: &str,
    base_url: &str,
    model: &str,
    exec: Arc<E>,
) -> Result<Arc<dyn AsrProvider>, String> {
    let provider = provider.trim().to_lowercase();
    let Some(base) = resolve_base(&provider, base_url) else {
        return Err(unsupported(&provider, "asr", &catalog::asr_ids()));
    };
    // A known provider that only does TTS is a config mistake worth naming —
    // building the adapter would just 404 at call time.
    if let Some(p) = catalog::find(&provider)
        && p.asr_model.is_none()
        && base_url.trim().is_empty()
    {
        return Err(wrong_kind(&provider, "speech-to-text", &catalog::asr_ids()));
    }
    Ok(Arc::new(OpenAiCompatAsr::new(
        provider.clone(),
        base,
        resolve_key(&provider),
        model_for(model, &provider, ModelKindHint::Asr),
        exec,
    )))
}

/// Build the TTS provider for `provider`, or an error naming what to fix.
pub fn build_tts<E: HttpExecutor + ?Sized + 'static>(
    provider: &str,
    base_url: &str,
    model: &str,
    exec: Arc<E>,
) -> Result<Arc<dyn TtsProvider>, String> {
    let provider = provider.trim().to_lowercase();
    let Some(base) = resolve_base(&provider, base_url) else {
        return Err(unsupported(&provider, "tts", &catalog::tts_ids()));
    };
    if let Some(p) = catalog::find(&provider)
        && p.tts_model.is_none()
        && base_url.trim().is_empty()
    {
        return Err(wrong_kind(&provider, "text-to-speech", &catalog::tts_ids()));
    }
    Ok(Arc::new(OpenAiCompatTts::new(
        provider.clone(),
        base,
        resolve_key(&provider),
        model_for(model, &provider, ModelKindHint::Tts),
        exec,
    )))
}

fn unsupported(provider: &str, kind: &str, known: &[&str]) -> String {
    format!(
        "{kind} provider '{provider}' is not known — pick one of: {} \
         (`regent voice setup`), or set `speech.{kind}.base_url` to any \
         OpenAI-compatible endpoint",
        known.join(", ")
    )
}

fn wrong_kind(provider: &str, kind: &str, known: &[&str]) -> String {
    format!(
        "provider '{provider}' does not do {kind} — pick one of: {} \
         (or set a base_url if your deployment does)",
        known.join(", ")
    )
}
