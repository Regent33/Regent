//! `grab`: the BitBlt copy of one monitor, split from `capture_windows.rs`
//! (file-size rule). A child of it, so it shares its Win32 declarations.

use super::{
    BitBlt, BitmapInfo, CAPTUREBLT, CreateCompatibleBitmap, CreateCompatibleDC, DeleteDC,
    DeleteObject, GetDC, GetDIBits, ReleaseDC, SRCCOPY, SelectObject,
};
use crate::domain::hidden::black_out;
use crate::domain::pointing::Rect;
use crate::infra::screen::hidden::parts;

/// The monitor's pixels as RGB, top row first, with the apps the owner keeps
/// from Regent blacked out: every picture of the screen starts here. `hide`:
/// keep Regent's own pop-ups out of the copy (a wait of up to
/// `popups::WAIT_MS`, so not for a frame taken ten times a second).
pub(in crate::infra::screen) fn grab(b: Rect, hide: bool) -> Result<Vec<u8>, String> {
    let mut bgra = vec![0u8; (b.width as usize) * (b.height as usize) * 4];
    let mut info = BitmapInfo {
        size: 40,
        width: b.width,
        height: -b.height, // negative: top-down rows
        planes: 1,
        bit_count: 32,
        ..BitmapInfo::default()
    };
    // Looked up before and after the copy: one may move or open meanwhile.
    let mut kept = parts()?;
    // Regent's own pop-ups stay out of what it sees, for the copy only
    // (a screen recording shows them the rest of the time; see `popups`).
    let hidden = hide.then(crate::infra::screen::popups::hide);
    // SAFETY: every handle is checked or released on every path below; the
    // bitmap is deselected before GetDIBits reads it, as the API requires.
    let copied = unsafe {
        let screen = GetDC(0);
        if screen == 0 {
            return Err("no screen to copy".into());
        }
        let mem = CreateCompatibleDC(screen);
        let bitmap = CreateCompatibleBitmap(screen, b.width, b.height);
        let old = SelectObject(mem, bitmap);
        let blt = BitBlt(
            mem,
            0,
            0,
            b.width,
            b.height,
            screen,
            b.x,
            b.y,
            SRCCOPY | CAPTUREBLT,
        );
        drop(hidden);
        SelectObject(mem, old);
        let lines = GetDIBits(
            mem,
            bitmap,
            0,
            b.height as u32,
            bgra.as_mut_ptr().cast(),
            &raw mut info,
            0,
        );
        DeleteObject(bitmap);
        DeleteDC(mem);
        ReleaseDC(0, screen);
        blt != 0 && lines != 0
    };
    if !copied {
        return Err("the screen could not be copied".into());
    }
    kept.extend(parts()?);
    black_out(&mut bgra, b, &kept);
    Ok(bgra
        .as_chunks::<4>()
        .0
        .iter()
        .flat_map(|p| [p[2], p[1], p[0]])
        .collect())
}
