//! Turns an image file's bytes into what the webview can show: web formats up
//! to 5 MB go through untouched; anything bigger, wider than 2048 px, or in a
//! format browsers do not decode (TIFF, BMP) is decoded and re-encoded.
//! Also cuts a profile's or an agent's photo to its square (`square`).

use image::codecs::gif::GifDecoder;
use image::codecs::jpeg::JpegEncoder;
use image::codecs::png::PngEncoder;
use image::codecs::webp::WebPDecoder;
use image::imageops::FilterType;
use image::metadata::Orientation;
use image::{
    AnimationDecoder, DynamicImage, ExtendedColorType, ImageDecoder, ImageEncoder, ImageFormat,
    ImageReader, Limits,
};
use std::io::Cursor;

/// Largest file passed through as it is.
const PASS_THROUGH_BYTES: usize = 5 * 1024 * 1024;
/// Longest side of a re-encoded preview.
const MAX_SIDE: u32 = 2048;
const JPEG_QUALITY: u8 = 85;
/// Decode ceilings, so a small file whose header claims a huge picture cannot
/// make the deacon allocate it. Beyond them the image is refused, not shrunk.
const MAX_DECODE_ALLOC: u64 = 256 * 1024 * 1024;
const MAX_DECODE_SIDE: u32 = 20_000;
const NOT_DECODABLE: &str = "image could not be decoded for preview";

fn decode_limits() -> Limits {
    let mut limits = Limits::default();
    limits.max_alloc = Some(MAX_DECODE_ALLOC);
    limits.max_image_width = Some(MAX_DECODE_SIDE);
    limits.max_image_height = Some(MAX_DECODE_SIDE);
    limits
}

pub(super) struct Preview {
    pub mime: &'static str,
    pub bytes: Vec<u8>,
    /// The original's size, when it could be read.
    pub size: Option<(u32, u32)>,
}

/// `mime` is the file's own (from its extension), used when it passes through.
pub(super) fn build(bytes: Vec<u8>, mime: &'static str) -> Result<Preview, String> {
    let reader = ImageReader::new(Cursor::new(&bytes))
        .with_guessed_format()
        .map_err(|error| error.to_string())?;
    let format = reader.format();
    let size = reader.into_dimensions().ok();
    let small = bytes.len() <= PASS_THROUGH_BYTES;
    let flat = matches!(format, Some(ImageFormat::Tiff | ImageFormat::Bmp));
    // SVG, AVIF and truncated files cannot be measured: a small one goes
    // through and the webview decides; a big one has nothing to shrink with.
    // A GIF with no readable frame is not that: it is not decodable.
    let Some((w, h)) = size else {
        return if small && !flat && format != Some(ImageFormat::Gif) {
            Ok(Preview { mime, bytes, size })
        } else {
            Err(NOT_DECODABLE.to_owned())
        };
    };
    // Checked on the header's claim, before anything (a GIF frame walk
    // included) is decoded. A GIF decoder has no limits of its own, so the
    // canvas it would composite onto is held to the same ceiling here.
    if w > MAX_DECODE_SIDE
        || h > MAX_DECODE_SIDE
        || u64::from(w) * u64::from(h) * 4 > MAX_DECODE_ALLOC
    {
        return Err(NOT_DECODABLE.to_owned());
    }
    if !flat && small && w.max(h) <= MAX_SIDE {
        return Ok(Preview { mime, bytes, size });
    }
    // Re-encoding would freeze an animation, so it keeps its bytes while it fits.
    if is_animated(&bytes, format)? {
        return if small {
            Ok(Preview { mime, bytes, size })
        } else {
            Err("animated image exceeds the 5 MB preview limit".to_owned())
        };
    }
    reencode(&bytes, flat).map(|(mime, bytes)| Preview { mime, bytes, size })
}

/// `Err` when the limit-checked frame walk fails: such a file is not
/// decodable, so it is refused and never passed to the webview untouched.
fn is_animated(bytes: &[u8], format: Option<ImageFormat>) -> Result<bool, String> {
    Ok(match format {
        Some(ImageFormat::Gif) => match GifDecoder::new(Cursor::new(bytes))
            .and_then(|mut d| d.set_limits(decode_limits()).map(|()| d))
        {
            // Each frame is dropped once counted: holding them kept two
            // composited canvases alive beside the decoder's (critic K6).
            Ok(d) => {
                let counted = d.into_frames().take(2).try_fold(0, |n, f| f.map(|_| n + 1));
                counted.map_err(|_| NOT_DECODABLE.to_owned())? > 1
            }
            Err(_) => false,
        },
        Some(ImageFormat::WebP) => WebPDecoder::new(Cursor::new(bytes))
            .and_then(|mut d| d.set_limits(decode_limits()).map(|()| d))
            .map(|d| d.has_animation())
            .unwrap_or(false),
        _ => false,
    })
}

/// A photo as the picture of a profile or an agent is kept: the square in its middle, `side` px
/// at most, turned the way the camera was held. The first frame of a moving one.
pub(super) fn square(bytes: &[u8], side: u32) -> Result<(&'static str, Vec<u8>), String> {
    let refused = |_| NOT_DECODABLE.to_owned();
    let mut reader = ImageReader::new(Cursor::new(bytes))
        .with_guessed_format()
        .map_err(|error| error.to_string())?;
    reader.limits(decode_limits());
    let mut decoder = reader.into_decoder().map_err(refused)?;
    if decoder.total_bytes() > MAX_DECODE_ALLOC {
        return Err(NOT_DECODABLE.to_owned());
    }
    let turned = decoder.orientation().unwrap_or(Orientation::NoTransforms);
    let mut img = DynamicImage::from_decoder(decoder).map_err(refused)?;
    img.apply_orientation(turned);
    let (w, h) = (img.width(), img.height());
    let edge = w.min(h);
    img = img.crop_imm((w - edge) / 2, (h - edge) / 2, edge, edge);
    if edge > side {
        img = img.resize_exact(side, side, FilterType::Triangle);
    }
    encode(&img, false)
}

fn reencode(bytes: &[u8], prefer_png: bool) -> Result<(&'static str, Vec<u8>), String> {
    let mut reader = ImageReader::new(Cursor::new(bytes))
        .with_guessed_format()
        .map_err(|error| error.to_string())?;
    reader.limits(decode_limits());
    let mut img = reader.decode().map_err(|error| match error {
        image::ImageError::Limits(_) => NOT_DECODABLE.to_owned(),
        other => other.to_string(),
    })?;
    if img.width().max(img.height()) > MAX_SIDE {
        img = img.resize(MAX_SIDE, MAX_SIDE, FilterType::Triangle);
    }
    encode(&img, prefer_png)
}

/// PNG when the picture has alpha, or is a TIFF/BMP (scans and screenshots)
/// whose PNG still fits in 5 MB; JPEG q85 otherwise.
fn encode(img: &DynamicImage, prefer_png: bool) -> Result<(&'static str, Vec<u8>), String> {
    let (w, h) = (img.width(), img.height());
    let alpha = img.color().has_alpha();
    let mut out = Vec::new();
    if alpha || prefer_png {
        let enc = PngEncoder::new(&mut out);
        let written = if alpha {
            enc.write_image(img.to_rgba8().as_raw(), w, h, ExtendedColorType::Rgba8)
        } else {
            enc.write_image(img.to_rgb8().as_raw(), w, h, ExtendedColorType::Rgb8)
        };
        written.map_err(|error| error.to_string())?;
        if alpha || out.len() <= PASS_THROUGH_BYTES {
            return Ok(("image/png", out));
        }
        out.clear();
    }
    JpegEncoder::new_with_quality(&mut out, JPEG_QUALITY)
        .write_image(img.to_rgb8().as_raw(), w, h, ExtendedColorType::Rgb8)
        .map_err(|error| error.to_string())?;
    Ok(("image/jpeg", out))
}

#[cfg(test)]
#[path = "tests/image_preview.rs"]
mod tests;
