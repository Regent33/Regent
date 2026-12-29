//! The apps the owner keeps from Regent (`tools.hidden_apps`): which windows
//! are theirs, and which parts of the screen show them. Pure. Where it can't
//! be sure, it hides more, never less.

use crate::domain::pointing::Rect;

/// A window on the screen.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Window {
    pub id: isize,
    /// The window it belongs to (a dialog's or a menu's), else itself.
    pub owner: isize,
    /// Its program's file name, without `.exe`.
    pub program: String,
    /// What its program calls itself ("Google Chrome"); may be empty.
    pub about: String,
    pub title: String,
    pub rect: Rect,
    /// Nothing behind it shows through.
    pub solid: bool,
}

/// How far a window is taken to reach less than it says, in pixels: what is
/// behind shows past its rounded corners.
const CORNER: i32 = 14;

/// Letters and digits only, so "1 Password" is "1Password".
fn plain(name: &str) -> String {
    let name = name.trim().to_lowercase();
    name.strip_suffix(".exe")
        .unwrap_or(&name)
        .chars()
        .filter(|c| c.is_alphanumeric())
        .collect()
}

/// The names in a title: "(3) WhatsApp - Google Chrome" is WhatsApp's too, so
/// an app's web page is hidden like the app.
pub(super) fn titles(title: &str) -> impl Iterator<Item = &str> {
    let mut parts = vec![title];
    for between in [" - ", " | ", " \u{2013} ", " \u{2014} ", " \u{b7} "] {
        parts = parts.iter().flat_map(|p| p.split(between)).collect();
    }
    parts.into_iter().map(|part| {
        let part = part.trim();
        let part = match part.strip_prefix('(').and_then(|p| p.split_once(')')) {
            Some((count, rest)) if count.trim_end_matches('+').parse::<u32>().is_ok() => rest,
            _ => part,
        };
        // Edge: "WhatsApp and 3 more pages".
        match part.rsplit_once(" and ") {
            Some((page, more)) if more.contains(" more page") => page,
            _ => part,
        }
    })
}

/// Whether `window` is one of the apps in `names`, by its program, by what
/// the program calls itself, or by a name in its title.
#[must_use]
pub fn is_named(window: &Window, names: &[String]) -> bool {
    let own = std::iter::once(window.program.as_str())
        .chain(window.program.split('.').next())
        .chain([window.about.as_str()])
        .chain(titles(&window.title))
        .map(plain)
        .collect::<Vec<_>>();
    names
        .iter()
        .map(|name| plain(name))
        .any(|name| !name.is_empty() && own.contains(&name))
}

/// The ids of the windows to hide: those apps' own, and what belongs to one.
#[must_use]
pub fn hidden(windows: &[Window], names: &[String]) -> Vec<isize> {
    let named: Vec<isize> = windows
        .iter()
        .filter(|w| is_named(w, names))
        .map(|w| w.id)
        .collect();
    windows
        .iter()
        .filter(|w| named.contains(&w.id) || named.contains(&w.owner))
        .map(|w| w.id)
        .collect()
}

/// The parts of the screen that show a hidden app. `windows`: front to back.
#[must_use]
pub fn shown_parts(windows: &[Window], names: &[String]) -> Vec<Rect> {
    let hidden = hidden(windows, names);
    let mut parts = Vec::new();
    for (i, window) in windows.iter().enumerate() {
        if !hidden.contains(&window.id) {
            continue;
        }
        let mut left = vec![window.rect];
        for above in &windows[..i] {
            if above.solid && !hidden.contains(&above.id) {
                let r = above.rect;
                let cut = Rect {
                    x: r.x + CORNER,
                    y: r.y + CORNER,
                    width: r.width - 2 * CORNER,
                    height: r.height - 2 * CORNER,
                };
                left = left.into_iter().flat_map(|r| without(r, cut)).collect();
            }
        }
        parts.append(&mut left);
    }
    parts
}

/// What is left of `r` outside `cut`: at most four pieces.
fn without(r: Rect, cut: Rect) -> Vec<Rect> {
    let (x0, y0) = (r.x.max(cut.x), r.y.max(cut.y));
    let x1 = (r.x + r.width).min(cut.x + cut.width);
    let y1 = (r.y + r.height).min(cut.y + cut.height);
    if x1 <= x0 || y1 <= y0 {
        return vec![r];
    }
    let piece = |x, y, right, bottom| Rect {
        x,
        y,
        width: right - x,
        height: bottom - y,
    };
    let (right, bottom) = (r.x + r.width, r.y + r.height);
    [
        piece(r.x, r.y, right, y0),
        piece(r.x, y1, right, bottom),
        piece(r.x, y0, x0, y1),
        piece(x1, y0, right, y1),
    ]
    .into_iter()
    .filter(|p| p.width > 0 && p.height > 0)
    .collect()
}

/// Blackens `parts` of the screen in `pixels`, a copy of `place` with four
/// bytes to a pixel.
pub fn black_out(pixels: &mut [u8], place: Rect, parts: &[Rect]) {
    let stride = place.width.max(0) as usize * 4;
    let within = |v: i32, from: i32, size: i32| (v - from).clamp(0, size) as usize;
    for part in parts {
        let left = within(part.x, place.x, place.width) * 4;
        let right = within(part.x + part.width, place.x, place.width) * 4;
        let top = within(part.y, place.y, place.height);
        let bottom = within(part.y + part.height, place.y, place.height);
        if left < right && top < bottom {
            for row in pixels.chunks_exact_mut(stride).take(bottom).skip(top) {
                row[left..right].fill(0);
            }
        }
    }
}

#[cfg(test)]
#[path = "tests/hidden.rs"]
mod tests;
