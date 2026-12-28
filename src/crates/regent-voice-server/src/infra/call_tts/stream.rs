//! A successful first audio event commits the voice for this sentence.
//! No key rotation or fallback is possible once the caller has heard it.
use super::{CallTts, Hosted, pcm, send};
use crate::infra::{
    engines::{CallAudio, TtsEngine},
    hosted,
    key_ring::Failure,
};
use base64::{Engine, engine::general_purpose::STANDARD};
use regent_kernel::AudioBuffer;
use regent_speech::call_voices::{CALL_SAMPLE_RATE, stream_request};
use serde_json::Value;
use std::io::{BufRead, BufReader, Read};

const INVALID: &str = "Cartesia returned an invalid audio event.";
const INTERRUPTED: &str = "Cartesia stopped before finishing the sentence.";
const MAX_LINE: u64 = 512 * 1024;

struct Events<R> {
    reader: R,
    remaining: usize,
    done: bool,
}

impl<R: BufRead> Events<R> {
    fn packet(&mut self) -> Result<Option<AudioBuffer>, String> {
        let mut line = String::new();
        loop {
            line.clear();
            let count = (&mut self.reader)
                .take(MAX_LINE)
                .read_line(&mut line)
                .map_err(|_| INTERRUPTED)?;
            if count == 0 {
                return Err(INTERRUPTED.into());
            }
            if count as u64 == MAX_LINE {
                return Err(INVALID.into());
            }
            let Some(data) = line.strip_prefix("data:") else {
                continue;
            };
            let event: Value = serde_json::from_str(data.trim()).map_err(|_| INVALID)?;
            match event["type"].as_str() {
                Some("done") => {
                    let mut rest = (&mut self.reader).take(MAX_LINE);
                    if std::io::copy(&mut rest, &mut std::io::sink()).is_ok() {
                        hosted::finished("cartesia");
                    }
                    return Ok(None);
                }
                Some("timestamps" | "phoneme_timestamps") => continue,
                Some("chunk") => {}
                _ => return Err(INTERRUPTED.into()),
            }
            let pcm = STANDARD
                .decode(event["data"].as_str().ok_or(INVALID)?)
                .map_err(|_| INVALID)?;
            let (pairs, tail) = pcm.as_chunks::<2>();
            if pairs.is_empty() || !tail.is_empty() {
                return Err(INVALID.into());
            }
            self.remaining = self.remaining.checked_sub(pairs.len()).ok_or(INVALID)?;
            let samples = pairs.iter().copied().map(i16::from_le_bytes).collect();
            return Ok(Some(AudioBuffer::new(samples, CALL_SAMPLE_RATE, 1)));
        }
    }
}

impl<R: BufRead> Iterator for Events<R> {
    type Item = Result<AudioBuffer, String>;
    fn next(&mut self) -> Option<Self::Item> {
        if self.done {
            return None;
        }
        let result = self.packet();
        self.done = !matches!(result, Ok(Some(_)));
        result.transpose()
    }
}

fn open(reader: impl BufRead + Send + 'static) -> Result<CallAudio, String> {
    let packets = Events {
        reader,
        remaining: CALL_SAMPLE_RATE as usize * 120,
        done: false,
    };
    begun(packets, "Cartesia")
}

/// The sound, once there is some: until then another voice can take over.
pub(super) fn begun(
    mut packets: impl Iterator<Item = Result<AudioBuffer, String>> + Send + 'static,
    label: &str,
) -> Result<CallAudio, String> {
    let first = packets
        .next()
        .ok_or_else(|| format!("{label} sent no audio"))??;
    Ok(CallAudio::Stream(Box::new(
        std::iter::once(Ok(first)).chain(packets),
    )))
}

impl CallTts {
    fn start_sentence(&self, h: Hosted, text: &str) -> Result<CallAudio, String> {
        let id = h.provider.id;
        self.ring.run(id, h.keys, |key| {
            if id == "nvidia" {
                return pcm::riva(&self.riva, key, &h.voice, text);
            }
            let req = stream_request(id, key, &h.voice, &h.model, text).map_err(Failure::other)?;
            let reply = send::post(h.provider, key, req)?;
            match id {
                "cartesia" => open(BufReader::new(reply)),
                _ => pcm::open(reply, h.provider),
            }
            .map_err(Failure::other)
        })
    }
}

impl TtsEngine for CallTts {
    fn synthesize(&self, text: &str) -> Result<AudioBuffer, String> {
        self.synthesize_with(|local| local.synthesize(text), |h| self.speak(h, text))
    }

    fn sentence(&self, text: &str, soon: bool) -> Result<CallAudio, String> {
        self.synthesize_with(
            |local| super::opening::sentence(local, text, soon),
            |h| self.start_sentence(h, text),
        )
    }

    fn warm(&self) {
        match super::hosted(&self.env) {
            Ok(Some(h)) if h.provider.id == "nvidia" => self.riva.warm(),
            Ok(Some(h)) => hosted::warm(h.provider.id),
            _ => {}
        }
    }

    fn local_warmup(&self) -> Option<&dyn TtsEngine> {
        if !matches!(super::hosted(&self.env), Ok(None)) {
            return None;
        }
        self.local.as_deref()
    }

    fn unload(&self) {
        self.local.iter().for_each(|local| local.unload());
    }

    /// Behind a hosted voice that can speak, Kokoro stays away until it fails.
    fn wake(&self) {
        if !matches!(super::hosted(&self.env), Ok(Some(_))) {
            self.local.iter().for_each(|local| local.wake());
        }
    }

    fn cache_key(&self) -> String {
        match super::hosted(&self.env) {
            Ok(Some(h)) => format!("{}:{}:{}", h.provider.id, h.voice, h.model),
            _ => self
                .local
                .as_ref()
                .map_or_else(|| "none".to_owned(), |l| l.cache_key()),
        }
    }
}

#[cfg(test)]
#[path = "stream_tests.rs"]
mod tests;
