//! What a finished film's sound measures, as part of a tool's result.

use regent_media::application::hearing::hear_film;
use regent_media::domain::probe::ProbeReport;
use serde_json::{Value, json};
use std::path::Path;

/// Puts `sound` in `result` when `film` has any. The film is made by now, so
/// a measurement that fails is said and costs nothing else.
pub(crate) async fn add_sound(result: &mut Value, film: &Path, probe: &ProbeReport) {
    if probe.has_audio {
        result["sound"] = match hear_film(film, probe.duration_s()).await {
            Ok(sound) => json!(sound),
            Err(why) => json!({"error": why.to_string()}),
        };
    }
}
