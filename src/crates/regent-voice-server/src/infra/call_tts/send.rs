//! One sentence to a hosted voice: over HTTP, or NVIDIA's gRPC. Split from
//! `call_tts.rs` (file-size rule).

use crate::infra::hosted;
use crate::infra::key_ring::Failure;
use crate::infra::riva_link::RivaLink;
use regent_kernel::AudioBuffer;
use regent_speech::call_voices::{
    CALL_SAMPLE_RATE, CallVoiceProvider, Gender, another_key_may_help, parse_gender, pcm16le,
    refusal, riva, speak_request, voice_info_request,
};
use std::time::Duration;

/// A hosted sentence taking longer than this is spoken locally instead.
const HOSTED_TIMEOUT: Duration = Duration::from_secs(20);

pub(super) fn speak(
    link: &RivaLink,
    provider: &CallVoiceProvider,
    key: &str,
    voice: &str,
    model: &str,
    text: &str,
) -> Result<AudioBuffer, Failure> {
    let bytes = if provider.id == "nvidia" {
        speak_riva(link, key, voice, text)?
    } else {
        speak_http(provider, key, voice, model, text)?
    };
    let samples = pcm16le(&bytes);
    if samples.is_empty() {
        return Err(Failure::other(format!("{} sent no audio", provider.label)));
    }
    Ok(AudioBuffer::new(samples, CALL_SAMPLE_RATE, 1))
}

fn speak_http(
    provider: &CallVoiceProvider,
    key: &str,
    voice: &str,
    model: &str,
    text: &str,
) -> Result<Vec<u8>, Failure> {
    let label = provider.label;
    let req = speak_request(provider.id, key, voice, model, text).map_err(Failure::other)?;
    let bytes = post(provider, key, req)?
        .bytes()
        .map_err(|e| Failure::other(format!("{label}: {}", e.without_url())))?;
    hosted::finished(provider.id);
    Ok(bytes.to_vec())
}

pub(super) fn post(
    provider: &CallVoiceProvider,
    key: &str,
    req: regent_speech::call_voices::HostedRequest,
) -> Result<reqwest::blocking::Response, Failure> {
    let label = provider.label;
    let mut call = hosted::post(provider.id, &req.url)?.timeout(HOSTED_TIMEOUT);
    for (name, value) in &req.headers {
        call = call.header(*name, value);
    }
    let reply = call
        .json(&req.body)
        .send()
        .map_err(|e| Failure::other(format!("{label} didn't answer ({})", e.without_url())))?;
    let status = reply.status().as_u16();
    if (200..300).contains(&status) {
        return Ok(reply);
    }
    let bytes = reply
        .bytes()
        .map_err(|e| Failure::other(format!("{label}: {}", e.without_url())))?;
    Err(Failure {
        why: refusal(label, status, &String::from_utf8_lossy(&bytes), key),
        next_key: another_key_may_help(status),
    })
}

/// The chosen voice's gender, from its provider's details of it (Cartesia,
/// ElevenLabs; free). `None` when it can't say.
pub(super) fn voice_gender(provider: &str, key: &str, voice: &str) -> Option<Gender> {
    let req = voice_info_request(provider, key, voice)?;
    let client = reqwest::blocking::Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .timeout(Duration::from_secs(5))
        .build()
        .ok()?;
    let mut call = client.get(&req.url);
    for (name, value) in &req.headers {
        call = call.header(*name, value);
    }
    let reply = call.send().ok()?;
    if !reply.status().is_success() {
        return None;
    }
    parse_gender(provider, &reply.json().ok()?)
}

/// On the connection kept across sentences (`RivaLink`).
fn speak_riva(link: &RivaLink, key: &str, voice: &str, text: &str) -> Result<Vec<u8>, Failure> {
    link.run(|ch| async move { riva::speak(&ch, key, voice, text).await })
}
