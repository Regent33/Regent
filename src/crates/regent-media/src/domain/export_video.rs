//! Per-format video options: encoder choice, quality, pixel format.

use super::error::MediaError;
use super::export::{ExportFormat, VideoCodec};
use std::collections::BTreeSet;

fn need(encoders: &BTreeSet<String>, name: &str) -> Result<(), MediaError> {
    if encoders.contains(name) {
        return Ok(());
    }
    Err(MediaError::Ffmpeg(format!(
        "this ffmpeg has no {name} encoder; run setup_ffmpeg for a full build"
    )))
}

fn h264(w: u32, h: u32, fps: u32, encoders: &BTreeSet<String>) -> Result<Vec<String>, MediaError> {
    let (w, h) = (u64::from(w), u64::from(h));
    let mut v: Vec<String> = if encoders.contains("libx264") {
        "-c:v libx264 -preset medium -crf 18"
            .split(' ')
            .map(String::from)
            .collect()
    } else {
        let hw = ["h264_nvenc", "h264_qsv", "h264_amf"]
            .into_iter()
            .find(|e| encoders.contains(*e))
            .ok_or_else(|| {
                MediaError::Ffmpeg(
                    "this ffmpeg has no H.264 encoder (libx264, NVENC, QuickSync or AMF); \
                     run setup_ffmpeg for a full build"
                        .into(),
                )
            })?;
        // 0.09 bit per pixel per frame: about CRF 18 quality for software x264.
        let bits = (0.09 * (w * h * u64::from(fps)) as f64).round() as u64;
        vec!["-c:v".into(), hw.into(), "-b:v".into(), bits.to_string()]
    };
    v.extend(["-pix_fmt", "yuv420p", "-movflags", "+faststart"].map(String::from));
    if fps > 30 && w * h > 1920 * 1080 {
        v.extend(["-level:v", "5.2"].map(String::from));
    }
    Ok(v)
}

/// What a format asks of ffmpeg beyond the input and the filters.
pub(crate) struct VideoOpts {
    pub args: Vec<String>,
    pub audio_codec: Option<&'static str>,
    /// A filter chain that must run last (a gif palette).
    pub tail_filter: Option<&'static str>,
}

const GIF_PALETTE: &str =
    "split[a][b];[a]palettegen=reserve_transparent=1[p];[b][p]paletteuse=alpha_threshold=128";

/// The video options and the audio codec for a format at this size and rate.
pub(crate) fn video_options(
    fmt: &ExportFormat,
    (w, h, fps): (u32, u32, u32),
    encoders: &BTreeSet<String>,
) -> Result<VideoOpts, MediaError> {
    let words = |s: &str| s.split(' ').map(String::from).collect::<Vec<_>>();
    let plain = |args, audio_codec| VideoOpts {
        args,
        audio_codec,
        tail_filter: None,
    };
    Ok(match fmt {
        ExportFormat::Mp4(VideoCodec::H264) => plain(h264(w, h, fps, encoders)?, Some("aac")),
        ExportFormat::Mp4(VideoCodec::H265) => {
            need(encoders, "libx265")?;
            plain(
                words("-c:v libx265 -crf 20 -tag:v hvc1 -pix_fmt yuv420p"),
                Some("aac"),
            )
        }
        ExportFormat::Mov => {
            need(encoders, "prores_ks")?;
            plain(
                words("-c:v prores_ks -profile:v 4444 -pix_fmt yuva444p10le -vendor apl0"),
                Some("pcm_s16le"),
            )
        }
        ExportFormat::Webm => {
            need(encoders, "libvpx-vp9")?;
            plain(
                words("-c:v libvpx-vp9 -pix_fmt yuva420p -b:v 0 -crf 30 -row-mt 1 -auto-alt-ref 0"),
                Some("libopus"),
            )
        }
        ExportFormat::Gif => {
            if fps > 50 {
                return Err(MediaError::Invalid(
                    "a gif cannot go above 50 fps (its frame delays are whole centiseconds)".into(),
                ));
            }
            VideoOpts {
                args: words("-loop 0"),
                audio_codec: None,
                tail_filter: Some(GIF_PALETTE),
            }
        }
        ExportFormat::PngSequence => {
            return Err(MediaError::Invalid(
                "png frames are written directly, not by ffmpeg".into(),
            ));
        }
    })
}
