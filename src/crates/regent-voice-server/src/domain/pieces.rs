//! Long recordings, cut where the speaker pauses. Whisper hears only the
//! first 30 seconds it is given, and Parakeet's memory grows with the length
//! until the server runs out: ten minutes at once ended it.

/// Just over the App's longest turn (27.7 s), so a turn is never cut.
const LONGEST_SECS: usize = 28;

/// The recording in pieces no longer than a recognizer can hear, each cut at
/// the quietest moment of its last third.
#[must_use]
pub fn pieces(samples: &[f32], rate: u32) -> Vec<&[f32]> {
    let rate = rate as usize;
    let (longest, step) = (LONGEST_SECS * rate, (rate / 10).max(1));
    let mut rest = samples;
    let mut out = Vec::new();
    while longest > 0 && rest.len() > longest {
        let from = longest * 2 / 3;
        let loudness = |chunk: &[f32]| chunk.iter().map(|s| s * s).sum::<f32>();
        let quietest = rest[from..longest]
            .chunks_exact(step)
            .enumerate()
            .min_by(|(_, a), (_, b)| loudness(a).total_cmp(&loudness(b)))
            .map_or(longest, |(i, _)| from + i * step + step / 2);
        let (piece, after) = rest.split_at(quietest);
        out.push(piece);
        rest = after;
    }
    out.push(rest);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_turn_stays_whole() {
        let turn = vec![0.1; 16_000 * 28];
        assert_eq!(pieces(&turn, 16_000), [turn.as_slice()]);
        assert_eq!(pieces(&[], 16_000).len(), 1);
    }

    #[test]
    fn a_long_talk_is_cut_in_its_pauses_and_loses_nothing() {
        // Speech with a 0.3 s pause every 5 s, for two minutes.
        let talk: Vec<f32> = (0..16_000 * 120)
            .map(|i| if i % 80_000 < 4_800 { 0.0 } else { 0.2 })
            .collect();
        let cut = pieces(&talk, 16_000);
        assert!(cut.len() >= 5, "{}", cut.len());
        assert!(cut.iter().all(|p| p.len() <= 16_000 * 28));
        assert_eq!(cut.concat(), talk);
        for piece in &cut[1..] {
            assert_eq!(piece[0], 0.0, "cut in a pause");
        }
    }
}
