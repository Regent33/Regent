//! The moments a motion's check looked at, as one picture with the second under
//! each, so a blank or broken scene is seen before an export is paid for.

use image::imageops::{FilterType, overlay, resize};
use image::{ImageFormat, Rgba, RgbaImage};
use std::io::Cursor;

const ACROSS: u32 = 3;
/// What one still may cost a model that looks: 320x180, whatever its shape.
const PIXELS: f64 = 57_600.0;
const GAP: u32 = 4;
/// A figure is 3 by 5 dots of this many pixels.
const DOT: u32 = 3;
const LABEL: u32 = 5 * DOT + 6;
/// 0 to 9 and the point, row by row. A font would be a dependency for eleven signs.
const FIGURES: [&str; 11] = [
    "111101101101111",
    "010110010010111",
    "111001111100111",
    "111001111001111",
    "101101111001001",
    "111100111001111",
    "111100111101111",
    "111001010010010",
    "111101111101111",
    "111101111001111",
    "000000000000010",
];

fn write_figures(on: &mut RgbaImage, text: &str, (x, y): (u32, u32)) {
    for (i, sign) in text.chars().enumerate() {
        let figure = FIGURES[sign.to_digit(10).unwrap_or(10) as usize];
        for (dot, _) in figure.bytes().enumerate().filter(|(_, b)| *b == b'1') {
            let (left, top) = (
                x + (i as u32 * 4 + dot as u32 % 3) * DOT,
                y + dot as u32 / 3 * DOT,
            );
            for (dx, dy) in (0..DOT * DOT).map(|n| (n % DOT, n / DOT)) {
                on.put_pixel(left + dx, top + dy, Rgba([255; 4]));
            }
        }
    }
}

/// `stills` in reading order, three across, as a JPEG. `None` when one of them
/// is no picture.
pub(super) fn contact_sheet(stills: &[Vec<u8>], times_ms: &[f64]) -> Option<Vec<u8>> {
    let stills: Vec<RgbaImage> = stills
        .iter()
        .map(|png| image::load_from_memory(png).ok().map(|i| i.to_rgba8()))
        .collect::<Option<_>>()?;
    let (w, h) = stills.first()?.dimensions();
    let scale = (PIXELS / (f64::from(w) * f64::from(h))).sqrt();
    let small = |side: u32| (f64::from(side) * scale).round().max(1.0) as u32;
    let (w, h) = (small(w), small(h));
    let (cell_w, cell_h) = (w + GAP, h + LABEL + GAP);
    let down = (stills.len() as u32).div_ceil(ACROSS);
    let (width, height) = (ACROSS * cell_w + GAP, down * cell_h + GAP);
    // Grey between them, so a black scene and a white one both have an edge.
    let mut sheet = RgbaImage::from_pixel(width, height, Rgba([128, 128, 128, 255]));
    for (i, (still, ms)) in stills.iter().zip(times_ms).enumerate() {
        let i = i as u32;
        let (x, y) = (GAP + i % ACROSS * cell_w, GAP + i / ACROSS * cell_h);
        let still = resize(still, w, h, FilterType::Triangle);
        overlay(&mut sheet, &still, i64::from(x), i64::from(y));
        let strip = RgbaImage::from_pixel(w, LABEL, Rgba([0, 0, 0, 255]));
        overlay(&mut sheet, &strip, i64::from(x), i64::from(y + h));
        let second = format!("{:.1}", ms / 1000.0);
        // 600.0 s is 57 px wide; a still is never that narrow in a real size.
        if second.len() as u32 * 4 * DOT < w {
            write_figures(&mut sheet, &second, (x + 4, y + h + 3));
        }
    }
    let mut out = Cursor::new(Vec::new());
    let plain = image::DynamicImage::ImageRgba8(sheet).to_rgb8();
    plain.write_to(&mut out, ImageFormat::Jpeg).ok()?;
    Some(out.into_inner())
}

#[cfg(test)]
#[path = "tests/contact_sheet.rs"]
mod tests;
