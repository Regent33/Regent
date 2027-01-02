//! Typed edit operations. The model picks an operation and its numbers; the
//! ffmpeg arguments are built here, one run per operation. No ffmpeg text from
//! the model ever reaches a command line.

use super::error::MediaError;
use super::export::{ExportFormat, VideoCodec};
use super::loudness::Master;
use super::probe::ProbeReport;
use serde::Deserialize;
use std::path::{Path, PathBuf};

pub use super::edit_captions::{captions_text, staged_captions_name};
pub use super::edit_cmd::{Target, edit_args};
pub use super::edit_concat::concat_args;
#[cfg(test)]
use std::collections::BTreeSet;

fn one() -> f64 {
    1.0
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(tag = "op", rename_all = "snake_case", deny_unknown_fields)]
pub enum EditOp {
    Trim {
        start: f64,
        end: f64,
    },
    Cut {
        start: f64,
        end: f64,
    },
    /// First op only: joins `inputs` in order, each cut to its range when
    /// given, end to end or with a `transition` of `duration` seconds.
    Concat {
        ranges: Option<Vec<[f64; 2]>>,
        transition: Option<String>,
        duration: Option<f64>,
    },
    Crop {
        x: u32,
        y: u32,
        width: u32,
        height: u32,
    },
    Resize {
        width: u32,
        height: u32,
    },
    Speed {
        factor: f64,
    },
    Fps {
        fps: u32,
    },
    Overlay {
        input: String,
        x: i32,
        y: i32,
        start: Option<f64>,
        end: Option<f64>,
    },
    Captions {
        file: String,
        font_size: Option<u32>,
    },
    AudioReplace {
        input: String,
    },
    /// Mixes `input`'s sound in; `duck` dips it under the clip's own sound.
    AudioMix {
        input: String,
        #[serde(default = "one")]
        volume: f64,
        #[serde(default)]
        duck: bool,
    },
    Mute,
    AudioFade {
        fade_in: Option<f64>,
        fade_out: Option<f64>,
    },
    /// A green or blue screen becomes see-through (mov or webm only).
    ChromaKey {
        color: String,
        similarity: Option<f64>,
        blend: Option<f64>,
    },
    /// A locked-off shot: what differs from the first frame stays.
    BackgroundKey {
        threshold: Option<f64>,
        similarity: Option<f64>,
        blend: Option<f64>,
    },
    Color {
        brightness: Option<f64>,
        contrast: Option<f64>,
        saturation: Option<f64>,
        gamma: Option<f64>,
    },
    /// The sound levelled to `target` LUFS (default −14).
    Loudnorm {
        target: Option<f64>,
        /// Found out on the input by the runner (never given by the model).
        #[serde(skip)]
        master: Option<Master>,
    },
    /// A cut-out on a local model: `keep` is `subject` or `background`;
    /// `clean_plate` fills a removed subject from the clip's median frame.
    Matte {
        keep: String,
        clean_plate: Option<bool>,
        /// The model file, set by the tool (never by the model).
        #[serde(skip)]
        model: PathBuf,
    },
    Transcode {
        format: String,
        codec: Option<String>,
    },
}

impl EditOp {
    /// The one file this op names, so the caller can resolve it through the jail.
    pub fn path_mut(&mut self) -> Option<&mut String> {
        match self {
            Self::Overlay { input, .. }
            | Self::AudioReplace { input }
            | Self::AudioMix { input, .. } => Some(input),
            Self::Captions { file, .. } => Some(file),
            _ => None,
        }
    }

    /// The format after this op: only `transcode` changes it.
    pub fn format_after(&self, current: ExportFormat) -> Result<ExportFormat, MediaError> {
        match self {
            Self::Transcode { format, codec } => ExportFormat::parse(format, codec.as_deref()),
            _ => Ok(current),
        }
    }

    /// Whether this op leaves see-through pixels, which mp4 and gif drop.
    #[must_use]
    pub fn makes_alpha(&self) -> bool {
        match self {
            Self::ChromaKey { .. } | Self::BackgroundKey { .. } => true,
            Self::Matte { clean_plate, .. } => *clean_plate != Some(true),
            _ => false,
        }
    }

    /// Whether this op changes how the sound is heard.
    #[must_use]
    pub fn is_sound(&self) -> bool {
        matches!(
            self,
            Self::Loudnorm { .. }
                | Self::AudioMix { .. }
                | Self::AudioReplace { .. }
                | Self::AudioFade { .. }
        )
    }

    /// Where a `matte` op finds its model; `None` for any other op.
    pub fn model_mut(&mut self) -> Option<&mut PathBuf> {
        match self {
            Self::Matte { model, .. } => Some(model),
            _ => None,
        }
    }

    /// The op's name as the model writes it (`chroma_key`).
    #[must_use]
    pub fn name(&self) -> String {
        let debug = format!("{self:?}");
        let camel = debug.split(|c: char| !c.is_ascii_alphanumeric()).next();
        let mut out = String::new();
        for (i, c) in camel.unwrap_or("op").chars().enumerate() {
            if c.is_ascii_uppercase() && i > 0 {
                out.push('_');
            }
            out.push(c.to_ascii_lowercase());
        }
        out
    }
}

/// The output format when the caller names none: an input with alpha keeps
/// its own format if that holds alpha (mov stays mov, webm stays webm), so
/// alpha is never dropped silently; anything else becomes an H.264 mp4.
#[must_use]
pub fn default_format(input: &Path, p: &ProbeReport) -> ExportFormat {
    let ext = input
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or_default();
    match ext.to_ascii_lowercase().as_str() {
        "mov" if p.alpha => ExportFormat::Mov,
        "webm" if p.alpha => ExportFormat::Webm,
        _ => ExportFormat::Mp4(VideoCodec::H264),
    }
}

/// What the chain ends as: the last `transcode`, else `start`.
pub fn final_format(ops: &[EditOp], start: ExportFormat) -> Result<ExportFormat, MediaError> {
    ops.iter().try_fold(start, |f, op| op.format_after(f))
}

#[cfg(test)]
#[path = "tests/edit_concat.rs"]
mod concat_tests;
#[cfg(test)]
#[path = "tests/edit_key.rs"]
mod key_tests;
#[cfg(test)]
#[path = "tests/edit_more.rs"]
mod more_tests;
#[cfg(test)]
#[path = "tests/edit.rs"]
mod tests;
