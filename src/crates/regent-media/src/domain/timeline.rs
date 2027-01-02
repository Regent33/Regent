//! Whether a motion follows its timeline: the moments `create_project` samples
//! once the poster is made, and what the model is told when the page stands
//! still for most of its length or cannot be seeked back.

/// Where the samples fall, as fractions of the duration: the first frame, the
/// poster (a third in) and uneven steps between, so a loop with a round period
/// does not line up with them.
pub const FRACTIONS: [f64; 9] = [0.0, 0.07, 0.19, 1.0 / 3.0, 0.46, 0.61, 0.74, 0.88, 0.98];
/// The poster's place in [`FRACTIONS`].
pub const POSTER: usize = 3;

/// The sampled moments of a `duration_s` motion, in ms, ascending.
#[must_use]
pub fn sample_ms(duration_s: f64) -> Vec<f64> {
    FRACTIONS.iter().map(|f| f * duration_s * 1000.0).collect()
}

/// The moment from which every later sample looks the same, when that still
/// stretch is at least half of the duration. `same[i]` says sample `i + 1`
/// looks like sample `i`.
#[must_use]
pub fn still_from(times_ms: &[f64], same: &[bool], duration_s: f64) -> Option<f64> {
    let last_change = same.iter().rposition(|s| !s).map_or(0, |i| i + 1);
    let from = *times_ms.get(last_change)?;
    // The last sample alone is no stretch at all.
    (last_change + 1 < times_ms.len() && from <= duration_s * 500.0).then_some(from)
}

/// Seconds as the model reads them: one decimal, none when whole.
pub(super) fn seconds(ms: f64) -> String {
    let text = format!("{:.1}", ms / 1000.0);
    text.strip_suffix(".0").map_or(text.clone(), str::to_owned)
}

/// The sampled moments that show one flat colour and nothing else.
#[must_use]
pub fn blank_warning(at_ms: &[f64]) -> Option<String> {
    let at: Vec<String> = at_ms.iter().map(|ms| seconds(*ms)).collect();
    (!at.is_empty()).then(|| {
        format!(
            "the frame is empty, one flat colour, at {} s: put something in it, unless you mean it",
            at.join(", ")
        )
    })
}

#[must_use]
pub fn still_warning(from_ms: f64, duration_s: f64) -> String {
    format!(
        "nothing changes after {} s of duration_s={}: shorten duration_s or animate the rest",
        seconds(from_ms),
        seconds(duration_s * 1000.0)
    )
}

#[must_use]
pub fn one_shot_warning(after_ms: f64) -> String {
    format!(
        "seeking back to 0 s after {} s does not show the first frame again: the page uses \
         one-shot code (a timeout that toggles styles, a run-once flag), so scrubbing the \
         preview can differ from the export. Animate with CSS @keyframes and animation-delay, \
         element.animate, or the kit's Regent.animate / Regent.show, which follow the clock",
        seconds(after_ms)
    )
}

#[cfg(test)]
#[path = "tests/timeline.rs"]
mod tests;
