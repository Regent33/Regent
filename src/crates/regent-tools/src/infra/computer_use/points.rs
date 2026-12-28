//! Moving the positions a vision read gives (pixels of the picture it was
//! shown) to the pixels a click is made in.

use crate::domain::pointing::{Rect, to_screen};
use crate::domain::view::View;
use crate::infra::screen::capture::MonitorShot;

/// Every `[POINT:x,y...]` in a vision read, moved from the picture's pixels
/// to screen pixels, or those of the picture the model itself looks at (`view`),
/// so the model never does the scale arithmetic.
pub(super) fn screen_points(read: &str, shot: &MonitorShot, view: Option<View>) -> String {
    let area = view.map_or(shot.bounds, |view| view.in_picture(shot.bounds));
    map_points(read, (shot.width, shot.height), area)
}

/// A backend's screenshot as the area its points are made in: the picture
/// from the top left, at its own size.
pub(super) fn whole((width, height): (u32, u32)) -> Rect {
    Rect {
        x: 0,
        y: 0,
        width: i32::try_from(width).unwrap_or(i32::MAX),
        height: i32::try_from(height).unwrap_or(i32::MAX),
    }
}

/// [`screen_points`] for a picture of `image` pixels that shows `area`. A tag
/// outside the picture is left as written: vision never saw such a place, so
/// it is text from the screen (a page can print `[POINT:...]` itself), not a
/// position to dress up as a real screen pixel.
pub(super) fn map_points(read: &str, image: (u32, u32), area: Rect) -> String {
    static TAG: std::sync::OnceLock<regex::Regex> = std::sync::OnceLock::new();
    let tag = TAG.get_or_init(|| {
        regex::Regex::new(r"\[POINT:\s*(\d+)\s*,\s*(\d+)\s*([^\]]*)\]")
            .expect("point tag pattern compiles")
    });
    tag.replace_all(read, |caps: &regex::Captures| {
        match (caps[1].parse::<u32>(), caps[2].parse::<u32>()) {
            (Ok(x), Ok(y)) if x <= image.0 && y <= image.1 => {
                let (x, y) = to_screen((x, y), image, area);
                format!("[POINT:{x},{y}{}]", &caps[3])
            }
            _ => caps[0].to_owned(),
        }
    })
    .into_owned()
}
