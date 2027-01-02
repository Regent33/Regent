//! Export formats and the exact ffmpeg arguments for each. Pure: the model
//! never writes ffmpeg arguments, it picks a format and these are built here.

use super::composition::{Composition, Kind};
use super::error::MediaError;
use super::export_video::video_options;
use super::loudness::Master;
use std::collections::BTreeSet;
use std::path::Path;

/// The demuxers a file may be read with: the containers clips, sound and
/// pictures come in, and nothing that opens other files. ffmpeg picks the
/// demuxer by content, so a DASH or HLS manifest named `clip.mp4` would
/// otherwise read any media file on the PC, UNC paths (SMB) included (critic
/// C1). `image2` opens a `.jpg`; png and webp have demuxers of their own.
pub const DEMUXERS: &str = "mov,matroska,avi,mpegts,mpeg,asf,flv,ogg,wav,mp3,flac,aac,aiff,\
                            image2,png_pipe,jpeg_pipe,webp_pipe,gif";

/// Goes before every `-i` that reads a file: a crafted playlist or list inside
/// an input may name no URL, whatever this ffmpeg build allows by default, and
/// the file is read only as one of [`DEMUXERS`].
pub const LOCAL_ONLY: [&str; 4] = ["-protocol_whitelist", "file", "-format_whitelist", DEMUXERS];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VideoCodec {
    H264,
    H265,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExportFormat {
    Mp4(VideoCodec),
    Mov,
    Webm,
    Gif,
    PngSequence,
}

impl ExportFormat {
    /// The words the tools use: `mp4|mov|webm|gif|png`, and `h264|h265` for mp4.
    pub fn parse(format: &str, codec: Option<&str>) -> Result<Self, MediaError> {
        let bad = |m: String| MediaError::Invalid(m);
        let fmt = format.trim().to_ascii_lowercase();
        let codec = codec.map(|c| c.trim().to_ascii_lowercase());
        if codec.is_some() && fmt != "mp4" {
            return Err(bad("codec only applies to the mp4 format".into()));
        }
        Ok(match fmt.as_str() {
            "mp4" => match codec.as_deref() {
                None | Some("h264") => Self::Mp4(VideoCodec::H264),
                Some("h265") => Self::Mp4(VideoCodec::H265),
                Some(c) => return Err(bad(format!("codec '{c}' must be h264 or h265"))),
            },
            "mov" => Self::Mov,
            "webm" => Self::Webm,
            "gif" => Self::Gif,
            "png" => Self::PngSequence,
            other => {
                return Err(bad(format!(
                    "format '{other}' must be one of mp4, mov, webm, gif, png"
                )));
            }
        })
    }

    /// The encoder of the sound, in a format that has any.
    #[must_use]
    pub fn audio_codec(self) -> Option<&'static str> {
        match self {
            Self::Mp4(_) => Some("aac"),
            Self::Mov => Some("pcm_s16le"),
            Self::Webm => Some("libopus"),
            Self::Gif | Self::PngSequence => None,
        }
    }

    #[must_use]
    pub fn extension(self) -> &'static str {
        match self {
            Self::Mp4(_) => "mp4",
            Self::Mov => "mov",
            Self::Webm => "webm",
            Self::Gif => "gif",
            Self::PngSequence => "",
        }
    }
}

/// Encoder names from `ffmpeg -hide_banner -encoders`.
#[must_use]
pub fn parse_encoders(text: &str) -> BTreeSet<String> {
    let rows = text
        .lines()
        .skip_while(|l| !l.trim_start().starts_with("---"));
    rows.skip(1)
        .filter_map(|l| {
            let mut words = l.split_whitespace();
            let flags = words.next()?;
            (flags.len() == 6).then(|| words.next().map(str::to_owned))?
        })
        .collect()
}

/// The full ffmpeg command line for one export; frames arrive as PNGs on stdin.
/// `sound` is the finished mix, as long as the film, and how it is mastered.
pub fn encoder_args(
    fmt: &ExportFormat,
    comp: &Composition,
    encoders: &BTreeSet<String>,
    sound: Option<(&Path, Master)>,
    out: &Path,
) -> Result<Vec<String>, MediaError> {
    if comp.kind != Kind::Motion {
        return Err(MediaError::Invalid(
            "a mockup or prototype composition exports only as png".into(),
        ));
    }
    let fps = comp.fps.unwrap_or(30);
    let opts = video_options(fmt, (comp.width, comp.height, fps), encoders)?;
    let sound = opts.audio_codec.zip(sound);
    let s = |x: &str| x.to_owned();
    let mut a: Vec<String> = [
        "-hide_banner",
        "-loglevel",
        "error",
        "-n",
        "-f",
        "image2pipe",
    ]
    .map(String::from)
    .into();
    a.extend([
        s("-framerate"),
        fps.to_string(),
        s("-c:v"),
        s("png"),
        // ffmpeg 8 opens stdin through `fd`; older builds through `pipe`.
        s("-protocol_whitelist"),
        s("file,pipe,fd"),
        s("-i"),
        s("-"),
    ]);
    if let Some((_, (mix, _))) = sound {
        a.extend(LOCAL_ONLY.map(String::from));
        a.extend([s("-i"), mix.to_string_lossy().into_owned()]);
    }
    // Exactly the rendered frames long, so a longer soundtrack is cut to fit.
    let secs = f64::from(comp.frames()) / f64::from(fps);
    a.extend([s("-t"), format!("{secs:.6}")]);
    match sound {
        Some((codec, (_, master))) => a.extend([
            s("-map"),
            s("0:v"),
            s("-map"),
            s("1:a"),
            s("-af"),
            master.filters(),
            s("-c:a"),
            s(codec),
        ]),
        None => a.push(s("-an")),
    }
    if let Some(tail) = opts.tail_filter {
        a.extend([s("-vf"), s(tail)]);
    }
    a.extend(opts.args);
    a.push(out.to_string_lossy().into_owned());
    Ok(a)
}

#[cfg(test)]
#[path = "tests/export.rs"]
mod tests;
