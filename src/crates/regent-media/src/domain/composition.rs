//! A composition is a folder holding `index.html` (plus assets) and
//! `composition.json`. This module is the model and its limits.

use super::error::MediaError;
use serde::{Deserialize, Serialize};
use std::path::{Component, Path, PathBuf};

pub const MAX_LONG_SIDE: u32 = 3840;
pub const MAX_AREA: u64 = 3840 * 2160;
pub const MIN_SIDE: u32 = 16;
pub const MAX_FPS: u32 = 60;
pub const MAX_DURATION_S: f64 = 600.0;
const MAX_VOLUME: f64 = 10.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    /// A timed composition: fps and duration, exports as video.
    Motion,
    /// Static screens (`<section data-screen>`), one frame each.
    Mockup,
    /// Mockup screens wired with links; also walks through as a video.
    Prototype,
}

fn one() -> f64 {
    1.0
}

/// A soundtrack file mixed in by ffmpeg. `file` is relative to the folder.
/// It plays from `from_s` (to `to_s`) in the file, starting at `start_s` on
/// the timeline; `loop` repeats it to the end and `duck` dips it under the
/// other tracks. Every field but `file` has a default, so old files parse.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct AudioTrack {
    pub file: PathBuf,
    #[serde(default)]
    pub start_s: f64,
    #[serde(default = "one")]
    pub volume: f64,
    #[serde(default)]
    pub from_s: f64,
    #[serde(default)]
    pub to_s: Option<f64>,
    #[serde(default)]
    pub fade_in_s: f64,
    #[serde(default)]
    pub fade_out_s: f64,
    #[serde(default, rename = "loop")]
    pub looped: bool,
    #[serde(default)]
    pub duck: bool,
}

impl AudioTrack {
    /// A whole file from 0 s at full volume (sound the page made).
    #[must_use]
    pub fn whole(file: PathBuf) -> Self {
        Self {
            file,
            start_s: 0.0,
            volume: 1.0,
            from_s: 0.0,
            to_s: None,
            fade_in_s: 0.0,
            fade_out_s: 0.0,
            looped: false,
            duck: false,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Composition {
    pub kind: Kind,
    pub width: u32,
    pub height: u32,
    #[serde(default)]
    pub transparent: bool,
    pub fps: Option<u32>,
    pub duration_s: Option<f64>,
    #[serde(default)]
    pub audio: Vec<AudioTrack>,
    /// What the creation is called, kept as the person or model wrote it.
    #[serde(default)]
    pub title: Option<String>,
    /// Seeds the page's `Math.random`, so every render draws the same numbers.
    #[serde(default = "seed_one")]
    pub seed: u32,
}

fn seed_one() -> u32 {
    1
}

fn invalid(msg: String) -> MediaError {
    MediaError::Invalid(msg)
}

impl Composition {
    /// Reads and validates `<dir>/composition.json`.
    pub fn load(dir: &Path) -> Result<Self, MediaError> {
        let file = dir.join("composition.json");
        let text = std::fs::read_to_string(&file)
            .map_err(|e| invalid(format!("cannot read {}: {e}", file.display())))?;
        Self::parse(&text)
    }

    pub fn parse(text: &str) -> Result<Self, MediaError> {
        let comp: Self =
            serde_json::from_str(text).map_err(|e| invalid(format!("composition.json: {e}")))?;
        comp.validate()?;
        Ok(comp)
    }

    fn validate(&self) -> Result<(), MediaError> {
        for (name, v) in [("width", self.width), ("height", self.height)] {
            if v < MIN_SIDE || v % 2 != 0 {
                return Err(invalid(format!(
                    "{name} {v} must be even and at least {MIN_SIDE}"
                )));
            }
        }
        if self.width.max(self.height) > MAX_LONG_SIDE {
            return Err(invalid(format!(
                "{}x{}: the long side is limited to {MAX_LONG_SIDE} px",
                self.width, self.height
            )));
        }
        if u64::from(self.width) * u64::from(self.height) > MAX_AREA {
            return Err(invalid(format!(
                "{}x{}: the area is limited to 3840x2160 (8294400 px)",
                self.width, self.height
            )));
        }
        if self.kind == Kind::Motion {
            match self.fps {
                Some(f) if (1..=MAX_FPS).contains(&f) => {}
                other => {
                    return Err(invalid(format!(
                        "fps {other:?} must be between 1 and {MAX_FPS} for a motion composition"
                    )));
                }
            }
            match self.duration_s {
                Some(d) if d.is_finite() && d > 0.0 && d <= MAX_DURATION_S => {}
                other => {
                    return Err(invalid(format!(
                        "duration_s {other:?} must be above 0 and at most {MAX_DURATION_S} seconds"
                    )));
                }
            }
            if self.frames() < 1 {
                return Err(invalid(format!(
                    "duration_s {:?} at fps {:?} rounds to 0 frames; a motion needs at least one frame",
                    self.duration_s, self.fps
                )));
            }
        }
        self.audio.iter().try_for_each(validate_track)
    }

    /// Number of frames to render: `round(duration x fps)`; a mockup or prototype is one.
    #[must_use]
    pub fn frames(&self) -> u32 {
        match (self.kind, self.fps, self.duration_s) {
            (Kind::Motion, Some(f), Some(d)) => (d * f64::from(f)).round() as u32,
            _ => 1,
        }
    }
}

fn validate_track(track: &AudioTrack) -> Result<(), MediaError> {
    let inside = track.file.components().next().is_some()
        && track
            .file
            .components()
            .all(|c| matches!(c, Component::Normal(_)))
        // On Linux and macOS `C:\x.mp3` is one plain file name.
        && !track.file.to_string_lossy().contains(':');
    if !inside {
        return Err(invalid(format!(
            "audio file {} must be a relative path inside the composition folder",
            track.file.display()
        )));
    }
    let secs = |v: f64| v.is_finite() && (0.0..=MAX_DURATION_S).contains(&v);
    let times = [
        ("start_s", track.start_s),
        ("from_s", track.from_s),
        ("fade_in_s", track.fade_in_s),
        ("fade_out_s", track.fade_out_s),
    ];
    if let Some((name, _)) = times.iter().find(|(_, v)| !secs(*v)) {
        return Err(invalid(format!(
            "audio {name} must be 0 to {MAX_DURATION_S} seconds"
        )));
    }
    if let Some(to) = track.to_s
        && !(to.is_finite() && to > track.from_s)
    {
        return Err(invalid("audio to_s must be after from_s".into()));
    }
    if track.looped && (track.to_s.is_some() || track.from_s > 0.0) {
        // A loop restarts at the file's 0 s, in the export and the preview
        // alike, so an in-point would be heard only once (critic M5).
        return Err(invalid(
            "audio loop repeats the whole file to the end; leave out to_s and from_s (trim the \
             file first with edit_video to loop only part of it)"
                .into(),
        ));
    }
    if !(track.volume.is_finite() && (0.0..=MAX_VOLUME).contains(&track.volume)) {
        return Err(invalid(format!("audio volume must be 0 to {MAX_VOLUME}")));
    }
    Ok(())
}

#[cfg(test)]
#[path = "tests/composition.rs"]
mod tests;
