//! A text in the handwriting font every Windows has, as ink on paper.

use crate::domain::strokes::Ink;
use windows_sys::Win32::Foundation::SIZE;
use windows_sys::Win32::Graphics::Gdi as gdi;

/// How high the letters are drawn before they are thinned.
const HIGH: i32 = 150;
/// Longer than this it is a text to type.
const MOST: usize = 60;

/// `None`: it can't be written.
pub(super) fn ink(text: &str) -> Option<Ink> {
    let letters: Vec<u16> = text.encode_utf16().collect();
    let count = i32::try_from(letters.len()).ok()?;
    if letters.is_empty() || letters.len() > MOST {
        return None;
    }
    let font: Vec<u16> = "Segoe Script".encode_utf16().chain([0]).collect();
    // SAFETY: a memory device of this call's own; what is made is put back and
    // freed below in the order GDI asks for, and the bits are read before that.
    unsafe {
        let dc = gdi::CreateCompatibleDC(std::ptr::null_mut());
        let font = gdi::CreateFontW(-HIGH, 0, 0, 0, 400, 0, 0, 0, 1, 0, 0, 3, 0, font.as_ptr());
        let old_font = gdi::SelectObject(dc, font);
        let mut size = SIZE { cx: 0, cy: 0 };
        gdi::GetTextExtentPoint32W(dc, letters.as_ptr(), count, &mut size);
        // A curl may reach out of its own box.
        let (width, height) = (size.cx + HIGH, size.cy + HIGH / 2);
        let mut about: gdi::BITMAPINFO = std::mem::zeroed();
        about.bmiHeader.biSize = size_of::<gdi::BITMAPINFOHEADER>() as u32;
        about.bmiHeader.biWidth = width;
        about.bmiHeader.biHeight = -height;
        about.bmiHeader.biPlanes = 1;
        about.bmiHeader.biBitCount = 32;
        let mut bits = std::ptr::null_mut();
        let picture = gdi::CreateDIBSection(dc, &about, 0, &mut bits, std::ptr::null_mut(), 0);
        let mut ink = None;
        if !picture.is_null() && !bits.is_null() && size.cx > 0 {
            let old = gdi::SelectObject(dc, picture);
            let count_of = (width * height) as usize;
            // White paper, black letters (the text colour of a new device).
            std::slice::from_raw_parts_mut(bits.cast::<u32>(), count_of).fill(0x00FF_FFFF);
            gdi::TextOutW(dc, HIGH / 2, HIGH / 4, letters.as_ptr(), count);
            gdi::GdiFlush();
            let dark = std::slice::from_raw_parts(bits.cast::<u32>(), count_of)
                .iter()
                .map(|pixel| pixel & 0xFF < 0x80);
            ink = Some(Ink {
                width: width as usize,
                height: height as usize,
                dark: dark.collect(),
            });
            gdi::SelectObject(dc, old);
            gdi::DeleteObject(picture);
        }
        gdi::SelectObject(dc, old_font);
        gdi::DeleteObject(font);
        gdi::DeleteDC(dc);
        ink
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_is_drawn_in_ink() {
        let name = ink("Ana").unwrap();
        let dark = name.dark.iter().filter(|d| **d).count();
        assert!(dark > 1000 && dark < name.dark.len() / 4, "{dark}");
        assert!(ink("").is_none() && ink(&"x".repeat(61)).is_none());
    }
}
