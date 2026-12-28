//! What ffprobe says about a finished export, and whether it is what was asked for.

use super::composition::Composition;
use super::error::MediaError;
use super::export::{DEMUXERS, ExportFormat, VideoCodec};
use serde::Serialize;
use serde_json::Value;

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ProbeReport {
    pub codec: String,
    pub width: u32,
    pub height: u32,
    pub fps: f64,
    pub frames: u64,
    pub pix_fmt: String,
    /// An alpha plane in the pixel format, or the container's `alpha_mode` tag
    /// (WebM stores alpha beside a stream ffprobe reports as plain yuv420p).
    pub alpha: bool,
    /// Whether the file has any audio stream.
    pub has_audio: bool,
}

/// The ffprobe arguments whose output [`ProbeReport::from_json`] reads; the
/// file goes last, and may be read as a local file only, with one of
/// [`DEMUXERS`].
pub const PROBE_ARGS: [&str; 12] = [
    "-v",
    "error",
    "-protocol_whitelist",
    "file",
    "-format_whitelist",
    DEMUXERS,
    "-count_frames",
    "-show_entries",
    "stream=codec_type,codec_name,width,height,r_frame_rate,duration,nb_read_frames,pix_fmt:\
     stream_tags=alpha_mode,rotate:stream_side_data=rotation:format=duration",
    "-of",
    "json",
    "--",
];

fn bad(what: &str) -> MediaError {
    MediaError::Probe(format!("ffprobe output has no usable {what}"))
}

impl ProbeReport {
    pub fn from_json(text: &str) -> Result<Self, MediaError> {
        let v: Value =
            serde_json::from_str(text).map_err(|e| MediaError::Probe(format!("not JSON: {e}")))?;
        let streams = v["streams"].as_array().map_or(&[][..], Vec::as_slice);
        // A stream with no codec_type is taken as video (older ffprobe output).
        let kind = |s: &Value| s["codec_type"].as_str().unwrap_or("video").to_owned();
        let s = streams
            .iter()
            .find(|s| kind(s) == "video")
            .ok_or_else(|| bad("video stream"))?;
        let has_audio = streams.iter().any(|s| kind(s) == "audio");
        let num = |k: &str| s[k].as_u64().ok_or_else(|| bad(k));
        let size = |k: &str| u32::try_from(num(k)?).map_err(|_| bad(k));
        let pix_fmt = s["pix_fmt"].as_str().unwrap_or_default().to_owned();
        let tagged = s["tags"]["alpha_mode"].as_str() == Some("1");
        let frames: u64 = s["nb_read_frames"]
            .as_str()
            .and_then(|n| n.parse().ok())
            .ok_or_else(|| bad("nb_read_frames"))?;
        let (w, h) = (size("width")?, size("height")?);
        // A phone clip shot upright is stored sideways with a rotation; every
        // decode turns it, so the size given is the size shown (critic I4).
        let (width, height) = if rotation(s) % 180 == 90 {
            (h, w)
        } else {
            (w, h)
        };
        let seconds = |v: &Value| v.as_str().and_then(|d| d.parse::<f64>().ok());
        let length = seconds(&s["duration"]).or_else(|| seconds(&v["format"]["duration"]));
        let nominal = rate(s["r_frame_rate"].as_str().unwrap_or_default());
        Ok(Self {
            codec: s["codec_name"]
                .as_str()
                .ok_or_else(|| bad("codec_name"))?
                .to_owned(),
            width,
            height,
            fps: shown_rate(nominal, frames, length).ok_or_else(|| bad("r_frame_rate"))?,
            frames,
            alpha: tagged || has_alpha_plane(&pix_fmt),
            has_audio,
            pix_fmt,
        })
    }
}

/// The turn a player applies, 0..360: the display matrix's `rotation`, or an
/// old `rotate` tag.
fn rotation(s: &Value) -> i64 {
    let side = s["side_data_list"].as_array().into_iter().flatten();
    let turn = side
        .filter_map(|d| d["rotation"].as_f64())
        .next()
        .or_else(|| s["tags"]["rotate"].as_str().and_then(|r| r.parse().ok()));
    (turn.unwrap_or(0.0).round() as i64).rem_euclid(360)
}

/// The rate frames really arrive at. A constant-rate file keeps its nominal
/// rate exactly; a variable-rate phone clip (30 fps, then 60) gets its frames
/// over its seconds, so its length comes out right, not `frames / 60`.
fn shown_rate(nominal: Option<f64>, frames: u64, length: Option<f64>) -> Option<f64> {
    let mean = length.filter(|l| *l > 0.0).map(|l| frames as f64 / l);
    match (nominal, mean) {
        (Some(n), Some(m)) if m > 0.0 && (n - m).abs() > n * 0.02 => Some(m),
        (Some(n), _) => Some(n),
        (None, m) => m.filter(|m| *m > 0.0),
    }
}

fn rate(text: &str) -> Option<f64> {
    let (n, d) = text.split_once('/')?;
    let (n, d): (f64, f64) = (n.parse().ok()?, d.parse().ok()?);
    (d != 0.0).then_some(n / d)
}

fn has_alpha_plane(pix_fmt: &str) -> bool {
    [
        "yuva", "rgba", "bgra", "argb", "abgr", "gbrap", "ya8", "ya16",
    ]
    .iter()
    .any(|p| pix_fmt.starts_with(p))
}

impl ProbeReport {
    /// Length in seconds, from the frames actually counted (and, for a
    /// variable-rate clip, its real rate).
    #[must_use]
    pub fn duration_s(&self) -> f64 {
        self.frames as f64 / self.fps
    }
}

/// The mismatches between what was exported and what was asked; empty is OK.
#[must_use]
pub fn check(r: &ProbeReport, fmt: &ExportFormat, comp: &Composition) -> Vec<String> {
    let mut bad = Vec::new();
    let want_codec = match fmt {
        ExportFormat::Mp4(VideoCodec::H264) => "h264",
        ExportFormat::Mp4(VideoCodec::H265) => "hevc",
        ExportFormat::Mov => "prores",
        ExportFormat::Webm => "vp9",
        ExportFormat::Gif => "gif",
        ExportFormat::PngSequence => return bad,
    };
    if r.codec != want_codec {
        bad.push(format!("codec is {}, expected {want_codec}", r.codec));
    }
    if (r.width, r.height) != (comp.width, comp.height) {
        bad.push(format!(
            "size is {}x{}, expected {}x{}",
            r.width, r.height, comp.width, comp.height
        ));
    }
    let fps = f64::from(comp.fps.unwrap_or(30));
    // GIF delays are whole centiseconds, so its rate legitimately reads back rounded.
    if *fmt != ExportFormat::Gif && (r.fps - fps).abs() > 0.01 {
        bad.push(format!("fps is {}, expected {fps}", r.fps));
    }
    if r.frames != u64::from(comp.frames()) {
        bad.push(format!("{} frames, expected {}", r.frames, comp.frames()));
    }
    match fmt {
        // What every player decodes; a hardware encoder left on its default can differ.
        ExportFormat::Mp4(_) if r.pix_fmt != "yuv420p" => {
            bad.push(format!("pixel format is {}, expected yuv420p", r.pix_fmt));
        }
        ExportFormat::Mov if !r.pix_fmt.starts_with("yuva444") => {
            bad.push(format!("pixel format is {}, expected yuva444*", r.pix_fmt));
        }
        ExportFormat::Webm if !r.alpha => {
            bad.push("no alpha: neither an alpha pixel format nor an alpha_mode tag".into());
        }
        _ => {}
    }
    bad
}

#[cfg(test)]
#[path = "tests/probe.rs"]
mod tests;
