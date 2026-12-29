//! What `point_at` makes of an answer: a vision reply mapped onto the screen,
//! a partial UI Automation match checked against it, and the small result
//! the voice server turns into a pointer. Split from `point_at.rs` (file-size
//! rule).

use super::capture::MonitorShot;
use crate::domain::named::Named;
use crate::domain::pointing::{
    Rect, display_name, parse_box, parse_line, parse_point, parse_text, to_screen,
};
use crate::domain::reading::Passage;
use crate::infra::computer_use::{PointerSpeed, pointer_speed};
use serde_json::json;

/// How far from a named element vision may land and still mean it. Vision
/// finds the right area but can be an icon or two off: GLM 5.3 Flash put
/// VS Code's Extensions 66-279 px from the real icon on the Activity Bar.
const SNAP_PX: i64 = 320;

/// Where the target is, in physical pixels.
#[derive(Debug, Clone)]
pub struct Located {
    pub at: (i32, i32),
    pub size: Option<(i32, i32)>,
    /// Both ends, when it is a line or an edge (traced, not circled).
    pub line: Option<[i32; 4]>,
    pub label: Option<String>,
    /// Text that runs over several lines, a rectangle for each: every one is
    /// underlined. Empty for anything else.
    pub lines: Vec<Rect>,
    /// The words themselves, when it is text.
    pub text: Option<String>,
    pub via: &'static str,
    /// Greyed out: it is there, but can't be used now.
    pub off: bool,
}

impl Located {
    /// Words read off the screen.
    pub(super) fn written(place: &Passage, words: Option<&str>) -> Self {
        let r = place.whole();
        Self {
            at: middle(&r),
            size: Some((r.width, r.height)),
            line: None,
            label: words.map(str::to_owned),
            lines: if place.lines.len() > 1 {
                place.lines.clone()
            } else {
                Vec::new()
            },
            text: None,
            via: "text",
            off: false,
        }
    }

    /// The one thing of that name in the window in front.
    pub(super) fn named(thing: &Named) -> Self {
        let r = thing.rect;
        Self {
            at: middle(&r),
            size: Some((r.width, r.height)),
            line: None,
            label: Some(display_name(&thing.name).to_owned()),
            lines: Vec::new(),
            text: None,
            via: "uia",
            off: !thing.enabled,
        }
    }

    /// Where a model saw it on the picture it was given.
    pub(in crate::infra) fn seen(at: (i32, i32), label: Option<&str>) -> Self {
        Self {
            at,
            size: None,
            line: None,
            label: label.map(str::to_owned),
            lines: Vec::new(),
            text: None,
            via: "its place",
            off: false,
        }
    }

    /// Where to click it: the middle, or for text over several lines the
    /// middle of the first, as the middle of them all can be a gap.
    #[must_use]
    pub fn spot(&self) -> (i32, i32) {
        self.lines.first().map_or(self.at, middle)
    }
}

fn middle(r: &Rect) -> (i32, i32) {
    (r.x + r.width / 2, r.y + r.height / 2)
}

/// A vision answer about `shot`, mapped onto the screen. `None`: not seen.
pub(super) fn located(answer: &str, shot: &MonitorShot) -> Option<Located> {
    let p = parse_point(answer)?;
    let image = (shot.width, shot.height);
    let screen = |x, y| to_screen((x, y), image, shot.bounds);
    let mut at = screen(p.x, p.y);
    // The outline, when the model gave one: the mark goes round it.
    let size = parse_box(answer).map(|(left, top, right, bottom)| {
        let (a, b) = (screen(left, top), screen(right, bottom));
        at = ((a.0 + b.0) / 2, (a.1 + b.1) / 2);
        (b.0 - a.0, b.1 - a.1)
    });
    let line = parse_line(answer).map(|(x1, y1, x2, y2)| {
        let (a, b) = (screen(x1, y1), screen(x2, y2));
        [a.0, a.1, b.0, b.1]
    });
    Some(Located {
        at,
        size,
        line,
        label: p.label,
        lines: Vec::new(),
        text: parse_text(answer).map(str::to_owned),
        via: "vision",
        off: false,
    })
}

/// Vision referees every name match. The pointer snaps to the named element
/// nearest vision's answer (within [`SNAP_PX`]), for its exact rectangle;
/// with none that near, vision's own answer stands. Even an exact name can be
/// the wrong element: VS Code keeps an invisible "Extensions" in its top bar,
/// and the arrow flew there instead of the Activity Bar (live, 2026-10-19). A
/// line (a shape's side) is vision's alone. Vision that couldn't find it
/// leaves the best name match, if there is one.
pub(super) fn snap(found: Vec<Located>, seen: Result<Located, String>) -> Result<Located, String> {
    // From the point to the element's edge: 0 anywhere inside it.
    let gap = |hit: &Located, (x, y): (i32, i32)| {
        let (w, h) = hit.size.unwrap_or((0, 0));
        let dx = i64::from(((x - hit.at.0).abs() - w / 2).max(0));
        let dy = i64::from(((y - hit.at.1).abs() - h / 2).max(0));
        dx * dx + dy * dy
    };
    match seen {
        Ok(vision) if vision.line.is_some() => Ok(vision),
        Ok(vision) => {
            let nearest = found
                .into_iter()
                .map(|hit| (gap(&hit, vision.at), hit))
                .filter(|(d, _)| *d <= SNAP_PX * SNAP_PX)
                .min_by_key(|(d, _)| *d);
            Ok(nearest.map_or(vision, |(_, hit)| hit))
        }
        Err(error) => found.into_iter().next().ok_or(error),
    }
}

/// Lines of a passage sent to be underlined one by one; more than this would
/// not fit the summary below. Fewer fit with a note.
const MAX_LINES: usize = 8;
const MAX_LINES_NOTED: usize = 5;

/// The result the voice server turns into a pointer: small, so it fits the
/// 500-character `tool.complete` summary. `w`/`h` are the thing's size and
/// `line` its two ends, in physical pixels, when known: what a mark follows.
/// A line is traced along whichever mark was asked for, unless just the arrow.
/// `note` is written beside it on the owner's screen, and `wait` says the next
/// step is held back until they have done this one.
pub(super) fn point(found: &Located, target: &str, mark: &str, note: &str, wait: bool) -> String {
    let label: String = found
        .label
        .as_deref()
        .unwrap_or(target)
        .chars()
        .take(40)
        .collect();
    let mark = if found.line.is_some() && mark != "arrow" {
        "trace"
    } else {
        mark
    };
    let (x, y) = found.at;
    // The model's own words, which it is likely to say again: the client shows
    // the mark when a spoken sentence names it (plan E).
    let target: String = target.chars().take(60).collect();
    let via = found.via;
    let mut p = json!({"x": x, "y": y, "label": label, "via": via, "mark": mark, "target": target});
    let speed = pointer_speed();
    if speed != PointerSpeed::Normal {
        p["speed"] = json!(speed);
    }
    let most = if note.is_empty() {
        MAX_LINES
    } else {
        p["note"] = json!(note.chars().take(60).collect::<String>());
        MAX_LINES_NOTED
    };
    if wait {
        p["wait"] = json!(true);
    }
    if let Some((w, h)) = found.size {
        p["w"] = json!(w);
        p["h"] = json!(h);
    }
    if let Some(line) = found.line {
        p["line"] = json!(line);
    }
    if !found.lines.is_empty() {
        let line = |r: &Rect| [r.x, r.y, r.width, r.height];
        p["lines"] = json!(found.lines.iter().take(most).map(line).collect::<Vec<_>>());
    }
    json!({ "point": p }).to_string()
}
