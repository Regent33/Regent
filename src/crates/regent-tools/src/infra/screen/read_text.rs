//! The words on the screen and exactly where they are, from the text reader
//! built into Windows. Nothing leaves the computer and no model is asked:
//! 368 of 368 words on a 2560x1600 page, each edge within 2 px, in about
//! 0.15 s (measured 2026-12-22), where a vision model takes seconds and lands
//! some pixels off.

use super::capture::{aware, bounds_of, cursor_position, front_on, grab, monitors};
use crate::domain::pointing::Rect;
use crate::domain::reading::Word;
use crate::infra::computer_use::shows_at;
use std::sync::OnceLock;
use windows::Graphics::Imaging::{BitmapPixelFormat, SoftwareBitmap};
use windows::Media::Ocr::{OcrEngine, OcrResult};
use windows::Security::Cryptography::CryptographicBuffer;

/// Where each monitor is.
fn places() -> Result<Vec<Rect>, String> {
    let numbered = monitors()?.into_iter().zip(1..);
    numbered
        .map(|(handle, index)| bounds_of(index, handle))
        .collect()
}

/// The words in the window in front, whichever monitor it is on. Only its own
/// part of the screen is copied, so it takes a fraction of `words`.
pub(super) fn in_front() -> Result<Vec<Word>, String> {
    aware(|| {
        let front = places()?.into_iter().find_map(front_on);
        let front = front.ok_or("no window is in front")?;
        let mut words = seen(read(&grab(front, true)?, front)?);
        words.retain(|w| w.front);
        Ok(words)
    })
}

/// The words on the monitor the cursor is on, or on monitor number `screen`.
pub(super) fn words(screen: Option<u64>) -> Result<Vec<Word>, String> {
    aware(|| {
        let places = places()?;
        let holds = |b: &&Rect, (x, y): (i32, i32)| {
            x >= b.x && x < b.x + b.width && y >= b.y && y < b.y + b.height
        };
        let here = match screen {
            Some(n) => places
                .get(n.wrapping_sub(1) as usize)
                .ok_or("no such screen")?,
            None => cursor_position()
                .and_then(|at| places.iter().find(|b| holds(b, at)))
                .unwrap_or(&places[0]),
        };
        let picture = grab(*here, true)?;
        let mut words = seen(read(&picture, *here)?);
        // The window in front is read once more by itself: on a busy screen
        // the reader passes over short labels ("Drop zone") that it finds at
        // once in the window alone, which costs 15 ms or so.
        if let Some(front) = front_on(*here).filter(|f| f != here) {
            let mut own = seen(read(&cut(&picture, *here, front), front)?);
            own.retain(|w| w.front);
            if !own.is_empty() {
                let lines = own.iter().map(|w| w.line + 1).max().unwrap_or(0);
                words.retain(|w| !w.front);
                own.extend(words.into_iter().map(|w| Word {
                    line: w.line + lines,
                    ..w
                }));
                words = own;
            }
        }
        Ok(words)
    })
}

/// `words` marked as in front or not. Regent's own are left out: its pop-ups
/// are hidden for the copy but its window is not, and that repeats what was
/// asked, so "underline revenue" would find itself.
fn seen(mut words: Vec<Word>) -> Vec<Word> {
    words.retain_mut(|w| {
        let r = w.rect;
        let shown = shows_at(r.x + r.width / 2, r.y + r.height / 2);
        w.front = shown == Some(true);
        shown.is_some()
    });
    words
}

/// The pixels of `part` out of those of `whole`, which holds all of it.
fn cut(rgb: &[u8], whole: Rect, part: Rect) -> Vec<u8> {
    let stride = whole.width as usize * 3;
    let from = (part.x - whole.x) as usize * 3;
    rgb.chunks_exact(stride)
        .skip((part.y - whole.y) as usize)
        .take(part.height as usize)
        .flat_map(|row| &row[from..from + part.width as usize * 3])
        .copied()
        .collect()
}

/// The words in `rgb`, the pixels of `place`, in screen pixels.
fn read(rgb: &[u8], place: Rect) -> Result<Vec<Word>, String> {
    static READER: OnceLock<Option<OcrEngine>> = OnceLock::new();
    let reader = READER
        .get_or_init(|| OcrEngine::TryCreateFromUserProfileLanguages().ok())
        .as_ref()
        .ok_or("Windows has no text reader for this user's languages")?;
    let grey: Vec<u8> = rgb
        .as_chunks::<3>()
        .0
        .iter()
        .map(|p| ((u32::from(p[0]) * 77 + u32::from(p[1]) * 150 + u32::from(p[2]) * 29) >> 8) as u8)
        .collect();
    let result = || -> windows::core::Result<OcrResult> {
        let bytes = CryptographicBuffer::CreateFromByteArray(&grey)?;
        let (width, height) = (place.width, place.height);
        let picture =
            SoftwareBitmap::CreateCopyFromBuffer(&bytes, BitmapPixelFormat::Gray8, width, height)?;
        reader.RecognizeAsync(&picture)?.get()
    };
    to_words(&result().map_err(|e| e.to_string())?, place).map_err(|e| e.to_string())
}

fn to_words(result: &OcrResult, place: Rect) -> windows::core::Result<Vec<Word>> {
    let mut words = Vec::new();
    for (line, found) in result.Lines()?.into_iter().enumerate() {
        for word in found.Words()? {
            let r = word.BoundingRect()?;
            let rect = Rect {
                x: place.x + r.X.round() as i32,
                y: place.y + r.Y.round() as i32,
                width: r.Width.round() as i32,
                height: r.Height.round() as i32,
            };
            let text = word.Text()?.to_string();
            words.push(Word {
                text,
                rect,
                line,
                front: false,
            });
        }
    }
    Ok(words)
}

#[cfg(test)]
#[path = "tests/read_text.rs"]
mod tests;
