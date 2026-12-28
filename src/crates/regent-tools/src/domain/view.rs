//! The picture a model looks at, and where it lies on the screen. Told to
//! multiply, a model forgot to and clicked where things are in the picture
//! (2026-12-28). So it works in the picture's own pixels, and this does the sum.

use super::pointing::Rect;
use super::strokes::PARTS;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct View {
    area: Rect,
    /// Screen pixels to one of the picture.
    by: f64,
}

impl View {
    /// `None` when the two are the same.
    #[must_use]
    pub fn of(area: Rect, picture_width: u32) -> Option<Self> {
        let by = f64::from(area.width) / f64::from(picture_width.max(1));
        let same = (by - 1.0).abs() < 1e-6 && (area.x, area.y) == (0, 0);
        (!same).then_some(Self { area, by })
    }

    #[must_use]
    pub fn on_screen(&self, (x, y): (i32, i32)) -> (i32, i32) {
        // The middle of that pixel, not its corner.
        let along = |at: i32| ((f64::from(at) + 0.5) * self.by).floor() as i32;
        (self.area.x + along(x), self.area.y + along(y))
    }

    /// The same for a place on a line, in sixteenths (`strokes::PARTS`).
    pub(crate) fn fine(&self, (x, y): (i32, i32)) -> (i32, i32) {
        let along = |at: i32| (f64::from(at) * self.by).round() as i32;
        (
            self.area.x * PARTS + along(x),
            self.area.y * PARTS + along(y),
        )
    }

    /// Where something on the screen is in the picture.
    #[must_use]
    pub fn in_picture(&self, r: Rect) -> Rect {
        let along = |at: i32| (f64::from(at) / self.by).round() as i32;
        Rect {
            x: along(r.x - self.area.x),
            y: along(r.y - self.area.y),
            width: along(r.width),
            height: along(r.height),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SECOND: Rect = Rect {
        x: 2560,
        y: -100,
        width: 1920,
        height: 1080,
    };

    #[test]
    fn a_place_in_the_picture_is_that_place_on_the_screen() {
        let view = View::of(SECOND, 1280).unwrap();
        assert_eq!(view.on_screen((0, 0)), (2560, -100));
        assert_eq!(view.on_screen((640, 360)), (3520, 440));
        let button = Rect {
            x: 3500,
            y: 430,
            width: 60,
            height: 30,
        };
        let seen = view.in_picture(button);
        assert_eq!(
            (seen.x, seen.y, seen.width, seen.height),
            (627, 353, 40, 20)
        );
        // Its middle, clicked, lands on it.
        let (x, y) = view.on_screen((seen.x + seen.width / 2, seen.y + seen.height / 2));
        assert!(
            (3500..3560).contains(&x) && (430..460).contains(&y),
            "{x}, {y}"
        );
    }

    #[test]
    fn a_picture_as_large_as_its_screen_needs_no_sum() {
        let first = Rect {
            x: 0,
            y: 0,
            ..SECOND
        };
        assert_eq!(View::of(first, 1920), None);
        assert!(View::of(SECOND, 1920).is_some(), "it doesn't begin at 0");
    }
}
