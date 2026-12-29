//! Butler Point's eyes: one JPEG per monitor, in physical pixels, with the
//! monitor's place on the virtual desktop, so a point in the image maps back
//! to a real pixel (`domain::pointing::to_screen`).

use crate::domain::pointing::Rect;

/// One monitor's screenshot.
#[derive(Debug, Clone)]
pub struct MonitorShot {
    /// 1-based, in the order Windows enumerates monitors.
    pub index: u32,
    /// The monitor the mouse is on: what the owner is looking at.
    pub is_cursor_screen: bool,
    /// Where the monitor is, in physical pixels.
    pub bounds: Rect,
    pub jpeg: Vec<u8>,
    /// The encoded image's size (after scaling down), the model's coordinate
    /// space.
    pub width: u32,
    pub height: u32,
}

/// `size` scaled down to at most `max_width` wide, keeping its shape. Small
/// images ground better: providers downsample big ones and lose precision.
#[must_use]
pub fn fit(size: (u32, u32), max_width: u32) -> (u32, u32) {
    let (w, h) = size;
    if w == 0 || w <= max_width {
        return size;
    }
    let height = (f64::from(h) * f64::from(max_width) / f64::from(w)).round() as u32;
    (max_width, height.max(1))
}

/// Captures every monitor, scaled to at most `max_width` wide. Exactly one is
/// marked as the cursor's (the primary when the cursor can't be read).
pub fn capture_monitors(max_width: u32) -> Result<Vec<MonitorShot>, String> {
    #[cfg(windows)]
    {
        win::capture(max_width)
    }
    #[cfg(not(windows))]
    {
        let _ = max_width;
        Err("screen capture for Butler Point is Windows-only for now".into())
    }
}

/// A greyscale picture: one byte per pixel, `width` bytes to a row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Frame {
    pub width: usize,
    pub luma: Vec<u8>,
}

/// RGB pixels of `size` as a greyscale [`Frame`] at most `max_width` wide
/// (box-averaged, so a small mover loses contrast as the width shrinks).
pub fn to_frame(rgb: Vec<u8>, size: (u32, u32), max_width: u32) -> Result<Frame, String> {
    let (width, height) = fit(size, max_width);
    let image = image::RgbImage::from_raw(size.0, size.1, rgb).ok_or("bad frame size")?;
    let small = image::imageops::thumbnail(&image, width, height);
    Ok(Frame {
        width: width as usize,
        luma: image::DynamicImage::ImageRgb8(small)
            .into_luma8()
            .into_raw(),
    })
}

/// A greyscale picture of the window in front, at most `max_width` wide: cheap
/// to take often, for comparing one moment with the next.
pub fn capture_luma(max_width: u32) -> Result<Frame, String> {
    #[cfg(windows)]
    {
        luma::luma(max_width)
    }
    #[cfg(not(windows))]
    {
        let _ = max_width;
        Err("screen capture is Windows-only for now".into())
    }
}

/// The middle of the window in front, in physical pixels. `None` off Windows,
/// with no window in front, or when it is minimised.
#[must_use]
pub fn front_centre() -> Option<(i32, i32)> {
    #[cfg(windows)]
    {
        luma::front_centre()
    }
    #[cfg(not(windows))]
    {
        None
    }
}

/// Where the mouse is, in physical pixels. `None` off Windows or unreadable.
#[must_use]
pub fn cursor_position() -> Option<(i32, i32)> {
    #[cfg(windows)]
    {
        win::cursor()
    }
    #[cfg(not(windows))]
    {
        None
    }
}

/// The monitors' RGB pixels as shots, in their order. Shrinking and packing
/// one takes about 130 ms (2560x1600, measured 2026-12-22), so they are done
/// side by side.
#[cfg_attr(not(windows), allow(dead_code))]
fn shots(
    copies: Vec<(Rect, Vec<u8>)>,
    max_width: u32,
    cursor: Option<(i32, i32)>,
) -> Result<Vec<MonitorShot>, String> {
    let shot = |index: u32, bounds: Rect, rgb: Vec<u8>| {
        let size = (bounds.width as u32, bounds.height as u32);
        let (width, height) = fit(size, max_width);
        Ok(MonitorShot {
            index,
            is_cursor_screen: cursor.is_some_and(|(x, y)| {
                x >= bounds.x
                    && x < bounds.x + bounds.width
                    && y >= bounds.y
                    && y < bounds.y + bounds.height
            }),
            bounds,
            jpeg: encode(rgb, size, (width, height))?,
            width,
            height,
        })
    };
    let shot = &shot;
    std::thread::scope(|threads| {
        let packing: Vec<_> = copies
            .into_iter()
            .zip(1..)
            .map(|((bounds, rgb), index)| threads.spawn(move || shot(index, bounds, rgb)))
            .collect();
        packing
            .into_iter()
            .map(|one| one.join().map_err(|_| "could not encode the screenshot")?)
            .collect()
    })
}

/// RGB pixels of `size`, scaled to `target`, as a quality-80 JPEG.
#[cfg_attr(not(windows), allow(dead_code))]
fn encode(rgb: Vec<u8>, size: (u32, u32), target: (u32, u32)) -> Result<Vec<u8>, String> {
    let frame = image::RgbImage::from_raw(size.0, size.1, rgb).ok_or("bad frame size")?;
    let frame = if target == size {
        frame
    } else {
        image::imageops::resize(
            &frame,
            target.0,
            target.1,
            image::imageops::FilterType::Triangle,
        )
    };
    let mut out = Vec::new();
    image::codecs::jpeg::JpegEncoder::new_with_quality(&mut out, 80)
        .encode_image(&frame)
        .map_err(|e| format!("could not encode the screenshot: {e}"))?;
    Ok(out)
}

#[cfg(windows)]
#[path = "capture_luma.rs"]
mod luma;
#[cfg(windows)]
#[path = "capture_windows.rs"]
mod win;
#[cfg(windows)]
pub(super) use luma::front_on;
#[cfg(windows)]
pub(crate) use win::aware;
#[cfg(windows)]
pub(super) use win::{bounds_of, grab, monitors};

#[cfg(test)]
#[path = "tests/capture.rs"]
mod tests;
