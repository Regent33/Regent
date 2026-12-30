//! How long a turn's parts took: logged, and sent to the client. Split from
//! `turn.rs` (file-size rule).

use serde_json::json;
use std::time::{Duration, Instant};

/// The turn's timing line, printed and returned for the client.
pub(super) fn report(
    t0: Instant,
    t_asr: Duration,
    t_first_tok: Option<Duration>,
    first_audio: Option<Duration>,
    t_spec: Option<Duration>,
) -> serde_json::Value {
    let timing = json!({
        "asr": round2(t_asr),
        "brain_ttft": round2(t_first_tok.unwrap_or_else(|| t0.elapsed()) - t_asr),
        "first_audio": first_audio.map(round2),
        // `null` on a turn with no diagram, which is most of them — an absent
        // number here means "none was drawn", never "it was instant".
        "spec": t_spec.map(round2),
        "total": round2(t0.elapsed()),
    });
    println!(
        "[turn] asr={}s brain_ttft={}s first_audio={:?} spec={:?} total={}s",
        timing["asr"],
        timing["brain_ttft"],
        first_audio.map(round2),
        t_spec.map(round2),
        timing["total"]
    );
    timing
}

fn round2(d: Duration) -> f64 {
    (d.as_secs_f64() * 100.0).round() / 100.0
}
