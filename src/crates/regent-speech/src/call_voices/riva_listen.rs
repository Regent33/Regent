//! NVIDIA's hosted speech-to-text, on the same Riva gRPC cloud as its voice:
//! Parakeet TDT 0.6B v2, English, given a whole recording at once (a call
//! turn is one utterance). The owner's NVIDIA keys already speak; until now
//! nothing they held could hear more accurately than Whisper on the CPU
//! (owner, 2026-10-20: "the current one is quite inaccurate and slow").
//! Field numbers from `riva_asr.proto` (nvidia-riva/common, checked
//! 2026-10-20); the function id from build.nvidia.com's API page.

use super::riva::{Failure, LINEAR_PCM, unary};
use prost::Message;
use tonic::transport::Channel;

/// Parakeet TDT 0.6B v2 (offline recognition) on NVIDIA's cloud.
const PARAKEET_FUNCTION: &str = "d3fe9151-442b-4204-a70d-5fcc597fd610";
const RECOGNIZE: &str = "/nvidia.riva.asr.RivaSpeechRecognition/Recognize";
/// What a call records at when a recording doesn't say.
const DEFAULT_RATE: i32 = 16_000;

#[derive(Clone, PartialEq, Message)]
struct RecognitionConfig {
    #[prost(int32, tag = "1")]
    encoding: i32,
    #[prost(int32, tag = "2")]
    sample_rate_hertz: i32,
    #[prost(string, tag = "3")]
    language_code: String,
    #[prost(int32, tag = "4")]
    max_alternatives: i32,
    #[prost(int32, tag = "7")]
    audio_channel_count: i32,
    #[prost(bool, tag = "11")]
    enable_automatic_punctuation: bool,
}

#[derive(Clone, PartialEq, Message)]
struct RecognizeRequest {
    #[prost(message, optional, tag = "1")]
    config: Option<RecognitionConfig>,
    #[prost(bytes = "vec", tag = "2")]
    audio: Vec<u8>,
}

#[derive(Clone, PartialEq, Message)]
struct RecognizeResponse {
    #[prost(message, repeated, tag = "1")]
    results: Vec<RecognitionResult>,
}

#[derive(Clone, PartialEq, Message)]
struct RecognitionResult {
    #[prost(message, repeated, tag = "1")]
    alternatives: Vec<Alternative>,
}

#[derive(Clone, PartialEq, Message)]
struct Alternative {
    #[prost(string, tag = "1")]
    transcript: String,
}

/// A WAV's sample rate (bytes 24..28 of a RIFF header), else 16 kHz.
fn sample_rate(wav: &[u8]) -> i32 {
    match wav.get(24..28) {
        Some(b) if wav.starts_with(b"RIFF") => i32::from_le_bytes([b[0], b[1], b[2], b[3]]),
        _ => DEFAULT_RATE,
    }
}

/// The whole transcript of one recording (a mono 16-bit WAV, sent as is, as
/// NVIDIA's own client does); empty when nothing was said.
pub async fn recognize(channel: &Channel, key: &str, wav: &[u8]) -> Result<String, Failure> {
    let req = RecognizeRequest {
        config: Some(RecognitionConfig {
            encoding: LINEAR_PCM,
            sample_rate_hertz: sample_rate(wav),
            // Parakeet TDT v2 hears English only.
            language_code: "en-US".to_owned(),
            max_alternatives: 1,
            audio_channel_count: 1,
            enable_automatic_punctuation: true,
        }),
        audio: wav.to_vec(),
    };
    let reply: RecognizeResponse = unary(channel, key, PARAKEET_FUNCTION, RECOGNIZE, req).await?;
    let said: Vec<&str> = reply
        .results
        .iter()
        .filter_map(|r| r.alternatives.first())
        .map(|a| a.transcript.trim())
        .filter(|t| !t.is_empty())
        .collect();
    Ok(said.join(" "))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_rate_comes_from_the_wav_header() {
        let mut wav = b"RIFF\0\0\0\0WAVEfmt \x10\0\0\0\x01\0\x01\0".to_vec();
        wav.extend_from_slice(&48_000u32.to_le_bytes());
        assert_eq!(sample_rate(&wav), 48_000);
        assert_eq!(sample_rate(b"raw"), DEFAULT_RATE);
    }

    #[test]
    fn the_request_says_english_pcm_with_punctuation() {
        let req = RecognizeRequest {
            config: Some(RecognitionConfig {
                encoding: LINEAR_PCM,
                sample_rate_hertz: 16_000,
                language_code: "en-US".into(),
                max_alternatives: 1,
                audio_channel_count: 1,
                enable_automatic_punctuation: true,
            }),
            audio: vec![1, 2],
        };
        let back = RecognizeRequest::decode(req.encode_to_vec().as_slice()).unwrap();
        assert_eq!(back, req);
    }
}
