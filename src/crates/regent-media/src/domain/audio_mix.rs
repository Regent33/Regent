//! The soundtrack: each track's ffmpeg input options, and the one filter graph
//! that fades, levels, ducks and masters the tracks. Pure, like the rest of the
//! export arguments; the model never writes any of it.

use super::composition::AudioTrack;
use super::export::LOCAL_ONLY;

/// Loudness on the master: the streaming target, true peak under −1 dBTP.
const MASTER: &str = "loudnorm=I=-14:TP=-1.5:LRA=11,aresample=48000";
/// Gentle enough not to pump: a fast attack, a slow release.
pub(super) const DUCK: &str = "sidechaincompress=threshold=0.03:ratio=6:attack=20:release=500";

/// Everything before and including one track's `-i`: loop, in-point and
/// length. Its place on the timeline (`start_s`) is an `adelay` in the graph:
/// an input offset does not survive the mix (measured).
#[must_use]
pub fn input_args(t: &AudioTrack) -> Vec<String> {
    let mut a: Vec<String> = Vec::new();
    if t.looped {
        a.extend(["-stream_loop".into(), "-1".into()]);
    }
    if t.from_s > 0.0 {
        a.extend(["-ss".into(), t.from_s.to_string()]);
    }
    if let Some(to) = t.to_s {
        a.extend(["-t".into(), format!("{:.6}", to - t.from_s)]);
    }
    a.extend(LOCAL_ONLY.map(String::from));
    a.extend(["-i".into(), t.file.to_string_lossy().into_owned()]);
    a
}

/// Where a track stops on the timeline: its out-point, else the end.
/// ponytail: a file shorter than the composition with no `to_s` fades out at
/// the end, after it has already stopped; probe each file if that matters.
fn span_end(t: &AudioTrack, secs: f64) -> f64 {
    t.to_s
        .map_or(secs, |to| t.start_s + (to - t.from_s))
        .min(secs)
}

/// `labels` mixed into `[out]`; one label passes through.
fn mix(labels: &str, n: usize, out: &str) -> String {
    if n == 1 {
        format!("{labels}anull[{out}]")
    } else {
        format!("{labels}amix=inputs={n}:normalize=0[{out}]")
    }
}

/// The `-filter_complex` for `tracks` (inputs 1..), ending in `[aout]`, exactly
/// `secs` long. Each track is delayed to its start, faded on its own span and
/// levelled; a ducked track is compressed under the mix of the others (kept
/// going with silence, so the ducked track never stops with them); then one
/// mix and one loudness pass on the master.
#[must_use]
pub fn audio_graph(tracks: &[AudioTrack], secs: f64) -> String {
    let (mut parts, mut plain, mut ducked) = (Vec::new(), Vec::new(), Vec::new());
    for (i, t) in tracks.iter().enumerate() {
        let mut chain = Vec::new();
        if t.start_s > 0.0 {
            let ms = (t.start_s * 1000.0).round();
            chain.push(format!("adelay=delays={ms}:all=1"));
        }
        if t.fade_in_s > 0.0 {
            chain.push(format!("afade=t=in:st={}:d={}", t.start_s, t.fade_in_s));
        }
        if t.fade_out_s > 0.0 {
            let at = (span_end(t, secs) - t.fade_out_s).max(t.start_s);
            chain.push(format!("afade=t=out:st={at:.6}:d={}", t.fade_out_s));
        }
        chain.push(format!("volume={}", t.volume));
        parts.push(format!("[{}:a]{}[t{i}]", i + 1, chain.join(",")));
        if t.duck { &mut ducked } else { &mut plain }.push(format!("[t{i}]"));
    }
    if ducked.is_empty() || plain.is_empty() {
        let all: String = plain.iter().chain(&ducked).cloned().collect();
        parts.push(mix(&all, tracks.len(), "mix"));
    } else {
        // The others are heard once, and once more per ducked track as its key.
        let keys: String = (0..ducked.len()).map(|k| format!("[key{k}]")).collect();
        let others = plain.concat();
        let split = format!("apad,asplit={}[main]{keys}", ducked.len() + 1);
        parts.push(match plain.len() {
            1 => format!("{others}{split}"),
            n => format!("{others}amix=inputs={n}:normalize=0,{split}"),
        });
        let mut down = String::from("[main]");
        for (k, label) in ducked.iter().enumerate() {
            parts.push(format!("{label}[key{k}]{DUCK}[d{k}]"));
            down += &format!("[d{k}]");
        }
        parts.push(mix(&down, ducked.len() + 1, "mix"));
    }
    parts.push(format!("[mix]{MASTER},apad,atrim=end={secs:.6}[aout]"));
    parts.join(";")
}

#[cfg(test)]
#[path = "tests/audio_mix.rs"]
mod tests;
