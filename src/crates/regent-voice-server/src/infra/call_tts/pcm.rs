//! A hosted voice's raw samples, handed on as they arrive. A sentence used to
//! be waited for to its last sample before its first one could be heard.
use super::stream::begun;
use crate::infra::engines::CallAudio;
use crate::infra::hosted;
use crate::infra::key_ring::Failure;
use crate::infra::riva_link::{RivaLink, RivaSound};
use regent_kernel::AudioBuffer;
use regent_speech::call_voices::{CALL_SAMPLE_RATE, CallVoiceProvider, pcm16le};
use std::io::Read;

/// 100 ms: the player gets about ten packets for each second. The first one
/// is twice that: a second one that comes late would be heard as a gap.
const PACKET: usize = CALL_SAMPLE_RATE as usize / 10 * 2;
/// Two minutes, more than any sentence takes to say.
const LONGEST: u64 = CALL_SAMPLE_RATE as u64 * 2 * 120;

struct Samples<R> {
    reader: R,
    provider: &'static CallVoiceProvider,
    begun: bool,
    done: bool,
}

impl<R: Read> Samples<R> {
    fn packet(&mut self) -> Result<Option<AudioBuffer>, String> {
        let size = if self.begun { PACKET } else { 2 * PACKET };
        let mut bytes = Vec::with_capacity(size);
        let read = (&mut self.reader).take(size as u64).read_to_end(&mut bytes);
        read.map_err(|_| {
            let label = self.provider.label;
            format!("{label} stopped before finishing the sentence.")
        })?;
        if bytes.len() < size {
            self.done = true;
            hosted::finished(self.provider.id);
        }
        // The first bytes may be a WAV header after all (`pcm16le` drops it).
        let samples = match self.begun {
            false => pcm16le(&bytes),
            true => bytes
                .as_chunks()
                .0
                .iter()
                .copied()
                .map(i16::from_le_bytes)
                .collect(),
        };
        self.begun = true;
        Ok((!samples.is_empty()).then(|| AudioBuffer::new(samples, CALL_SAMPLE_RATE, 1)))
    }
}

impl<R: Read> Iterator for Samples<R> {
    type Item = Result<AudioBuffer, String>;
    fn next(&mut self) -> Option<Self::Item> {
        if self.done {
            return None;
        }
        let packet = self.packet();
        self.done |= !matches!(packet, Ok(Some(_)));
        packet.transpose()
    }
}

/// The reply to a voice request, once its first sound is here.
pub(super) fn open(
    reply: impl Read + Send + 'static,
    provider: &'static CallVoiceProvider,
) -> Result<CallAudio, String> {
    let samples = Samples {
        reader: reply.take(LONGEST),
        provider,
        begun: false,
        done: false,
    };
    begun(samples, provider.label)
}

/// The same from NVIDIA, on the connection kept across sentences.
pub(super) fn riva(
    link: &RivaLink,
    key: &str,
    voice: &str,
    text: &str,
) -> Result<CallAudio, Failure> {
    match link.speak(key, voice, text)? {
        RivaSound::Whole(bytes) => {
            let audio = AudioBuffer::new(pcm16le(&bytes), CALL_SAMPLE_RATE, 1);
            Ok(CallAudio::Whole(audio))
        }
        RivaSound::Pieces(pieces) => {
            let packets = pieces.map(|piece| -> Result<AudioBuffer, String> {
                let samples = pcm16le(&piece?);
                Ok(AudioBuffer::new(samples, CALL_SAMPLE_RATE, 1))
            });
            begun(packets, "NVIDIA").map_err(Failure::other)
        }
    }
}

#[cfg(test)]
#[path = "pcm_tests.rs"]
mod tests;
