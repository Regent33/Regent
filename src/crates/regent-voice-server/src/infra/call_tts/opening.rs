//! Only the opening of a local reply is latency-sensitive. It is made in
//! pieces (`domain/opening.rs`), leaving prosody elsewhere intact.
use crate::domain::opening::pieces;
use crate::infra::engines::{CallAudio, TtsEngine};
use regent_kernel::AudioBuffer;
use std::sync::Arc;

// Kokoro pads each generated segment. Keep a margin around even very
// low-amplitude sounds, and a short breath after a pause mark. Never trim a
// silent buffer or change playback speed.
fn unpad(mut audio: AudioBuffer, breath_ms: Option<usize>) -> AudioBuffer {
    if audio.channels != 1 || audio.sample_rate == 0 {
        return audio;
    }
    let rate = audio.sample_rate as usize;
    let sound = |s: &i16| s.unsigned_abs() > 12;
    if let Some(start) = audio.samples.iter().position(sound) {
        if let Some(ms) = breath_ms
            && let Some(end) = audio.samples.iter().rposition(sound)
        {
            audio.samples.truncate(end + 1 + rate * ms / 1000);
        }
        audio.samples.drain(..start.saturating_sub(rate / 80));
    }
    audio
}

/// The pause after a piece, in ms. `None`: a sentence ends, with the voice's own.
fn breath(piece: &str) -> Option<usize> {
    match piece.chars().next_back() {
        Some(',' | ';' | ':') => Some(150),
        Some(c) if c.is_alphanumeric() => Some(25),
        _ => None,
    }
}

pub(super) fn sentence(
    voice: &Arc<dyn TtsEngine>,
    text: &str,
    soon: bool,
) -> Result<CallAudio, String> {
    if !soon {
        return voice.synthesize(text).map(Into::into);
    }
    let pieces = pieces(text);
    if pieces.len() == 1 {
        return voice
            .synthesize(&pieces[0])
            .map(|a| unpad(a, breath(&pieces[0])).into());
    }
    let engine = Arc::clone(voice);
    let mut made = pieces
        .into_iter()
        .map(move |piece| engine.synthesize(&piece).map(|a| unpad(a, breath(&piece))));
    // A voice that can't start is an error here, so another one can take over.
    let start = made.next().ok_or("Nothing to say.")??;
    Ok(CallAudio::Stream(Box::new(
        std::iter::once(Ok(start)).chain(made),
    )))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn trims_padding_and_preserves_quiet_consonants() {
        let mut samples = vec![0; 3200];
        samples[1100] = 13;
        samples[1600] = -150;
        samples[1800] = -13;
        let trimmed = unpad(AudioBuffer::new(samples.clone(), 16000, 1), Some(25));
        assert_eq!(trimmed.samples, samples[900..2201]);
        assert_eq!(
            unpad(AudioBuffer::new(samples.clone(), 16000, 1), None).samples,
            samples[900..]
        );
        assert_eq!(
            unpad(AudioBuffer::new(vec![0; 640], 16000, 1), Some(25))
                .samples
                .len(),
            640
        );
    }
}
