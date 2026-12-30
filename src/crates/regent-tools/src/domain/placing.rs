//! Where a window goes: a half or a quarter of its screen, the next screen, a
//! size, a place. Pure geometry, in what is seen of a window, not the
//! invisible border Windows adds to it.

use super::pointing::Rect;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Place {
    /// Of the screen it is on, in halves: from where, and how many.
    Part {
        from: (i32, i32),
        halves: (i32, i32),
    },
    Middle,
    NextScreen,
    /// Per cent of its size, around the same middle.
    Scaled(i32),
    /// Left out: as it is.
    At {
        at: Option<(i32, i32)>,
        size: Option<(i32, i32)>,
    },
}

const SMALLER: i32 = 80;
const LARGER: i32 = 125;
/// Smaller than this, a window can't be used.
const LEAST: (i32, i32) = (200, 120);
/// So much of it has to be on a screen, to be found again.
const SEEN: i32 = 60;

/// Said of a part of the screen, without changing which part.
const FILLERS: &[&str] = &[
    "the", "half", "side", "corner", "part", "of", "screen", "monitor", "display", "quarter",
];

impl Place {
    /// "left half", "top right", "next monitor", "smaller", "800x600".
    #[must_use]
    pub fn named(words: &str) -> Option<Self> {
        let words = words.to_lowercase().replace(['-', '_'], " ");
        let all: Vec<&str> = words.split_whitespace().collect();
        if let ["next" | "other", "screen" | "monitor" | "display"] = all[..] {
            return Some(Self::NextScreen);
        }
        let named: Vec<&str> = all.into_iter().filter(|w| !FILLERS.contains(w)).collect();
        let part = |x, y, wide, high| {
            Some(Self::Part {
                from: (x, y),
                halves: (wide, high),
            })
        };
        match named[..] {
            ["left"] => part(0, 0, 1, 2),
            ["right"] => part(1, 0, 1, 2),
            ["top" | "upper"] => part(0, 0, 2, 1),
            ["bottom" | "lower"] => part(0, 1, 2, 1),
            ["top" | "upper", "left"] | ["left", "top"] => part(0, 0, 1, 1),
            ["top" | "upper", "right"] | ["right", "top"] => part(1, 0, 1, 1),
            ["bottom" | "lower", "left"] | ["left", "bottom"] => part(0, 1, 1, 1),
            ["bottom" | "lower", "right"] | ["right", "bottom"] => part(1, 1, 1, 1),
            ["middle" | "center" | "centre"] => Some(Self::Middle),
            ["next"] => Some(Self::NextScreen),
            ["smaller"] => Some(Self::Scaled(SMALLER)),
            ["larger" | "bigger"] => Some(Self::Scaled(LARGER)),
            [size] => {
                let (wide, high) = size.split_once('x')?;
                let size = Some((wide.parse().ok()?, high.parse().ok()?));
                Some(Self::At { at: None, size })
            }
            _ => None,
        }
    }

    /// What a window at `now` becomes on `screens` (what the taskbar leaves of
    /// each, left to right).
    pub fn rect(self, now: Rect, screens: &[Rect]) -> Result<Rect, String> {
        let middle = (now.x + now.width / 2, now.y + now.height / 2);
        let holds = |s: &Rect| {
            (s.x..s.x + s.width).contains(&middle.0) && (s.y..s.y + s.height).contains(&middle.1)
        };
        let here = screens.iter().position(holds).unwrap_or(0);
        let screen = *screens.get(here).ok_or("no screen was found")?;
        let around = |width: i32, height: i32| {
            let width = width.clamp(LEAST.0.min(screen.width), screen.width);
            let height = height.clamp(LEAST.1.min(screen.height), screen.height);
            Rect {
                x: (middle.0 - width / 2).clamp(screen.x, screen.x + screen.width - width),
                y: (middle.1 - height / 2).clamp(screen.y, screen.y + screen.height - height),
                width,
                height,
            }
        };
        Ok(match self {
            Self::Part { from, halves } => {
                let (x, width) = part(screen.width, from.0, halves.0);
                let (y, height) = part(screen.height, from.1, halves.1);
                Rect {
                    x: screen.x + x,
                    y: screen.y + y,
                    width,
                    height,
                }
            }
            Self::Middle => Rect {
                x: screen.x + (screen.width - now.width) / 2,
                y: screen.y + ((screen.height - now.height) / 2).max(0),
                ..now
            },
            Self::NextScreen => {
                if screens.len() < 2 {
                    return Err("there is only one screen".into());
                }
                // The same part of it: a left half stays a left half.
                let next = screens[(here + 1) % screens.len()];
                let across = |n: i32| n * next.width / screen.width.max(1);
                let down = |n: i32| n * next.height / screen.height.max(1);
                Rect {
                    x: next.x + across(now.x - screen.x),
                    y: next.y + down(now.y - screen.y),
                    width: across(now.width),
                    height: down(now.height),
                }
            }
            Self::Scaled(by) => around(now.width * by / 100, now.height * by / 100),
            Self::At { at, size } => {
                let (x, y) = at.unwrap_or((now.x, now.y));
                let (width, height) = size.unwrap_or((now.width, now.height));
                if width < LEAST.0 || height < LEAST.1 {
                    return Err(format!(
                        "a window of {width}x{height} is too small to use (at least {}x{})",
                        LEAST.0, LEAST.1
                    ));
                }
                let there = Rect {
                    x,
                    y,
                    width,
                    height,
                };
                if !screens.iter().any(|s| can_be_seen(&there, s)) {
                    return Err(format!("({x}, {y}) is on no screen"));
                }
                there
            }
        })
    }

    /// Where it is then, told to a person.
    #[must_use]
    pub fn told(self) -> String {
        let Self::Part { from, halves } = self else {
            return match self {
                Self::Middle => "It is in the middle of the screen now.",
                Self::NextScreen => "It is on the next screen now.",
                Self::Scaled(by) if by < 100 => "It is smaller now.",
                Self::Scaled(_) => "It is larger now.",
                _ => "Done.",
            }
            .into();
        };
        let side = ["left", "right"][from.0.clamp(0, 1) as usize];
        let end = ["top", "bottom"][from.1.clamp(0, 1) as usize];
        match halves {
            (1, 2) => format!("It is on the {side} half now."),
            (2, 1) => format!("It is on the {end} half now."),
            _ => format!("It is in the {end} {side} corner now."),
        }
    }
}

/// Where a hand takes hold of the edge of a window that is seen at `seen`,
/// when `at` is meant for it: only its last two pixels are the edge, and the
/// rest of it is not to be seen. Not the top one: that is where the title is.
#[must_use]
pub fn edge(seen: &Rect, at: (i32, i32)) -> Option<(i32, i32)> {
    const INSIDE: i32 = 6;
    const OUTSIDE: i32 = 8;
    let (right, bottom) = (seen.x + seen.width, seen.y + seen.height);
    let near = |n: i32, end: i32| (end - INSIDE..=end + OUTSIDE).contains(&n);
    let across = match at.0 {
        x if near(x, right) => Some(right + 2),
        x if near(-x, -seen.x) => Some(seen.x - 3),
        _ => None,
    };
    let down = near(at.1, bottom).then_some(bottom + 2);
    let beside = (seen.y..=bottom + OUTSIDE).contains(&at.1)
        && (seen.x - OUTSIDE..=right + OUTSIDE).contains(&at.0);
    let there = (across.unwrap_or(at.0), down.unwrap_or(at.1));
    (beside && there != at).then_some(there)
}

/// `halves` of `whole`, from half number `from`: where, and how much.
fn part(whole: i32, from: i32, halves: i32) -> (i32, i32) {
    let half = whole / 2;
    match (from, halves) {
        (0, 2) => (0, whole),
        (0, _) => (0, half),
        _ => (half, whole - half),
    }
}

/// Whether enough of the top of a window at `there` shows on this screen.
fn can_be_seen(there: &Rect, screen: &Rect) -> bool {
    let across = (there.x + there.width).min(screen.x + screen.width) - there.x.max(screen.x);
    across >= SEEN && there.y >= screen.y - SEEN && there.y <= screen.y + screen.height - SEEN
}

#[cfg(test)]
#[path = "tests/placing.rs"]
mod tests;
