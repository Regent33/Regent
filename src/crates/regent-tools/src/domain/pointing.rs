//! Butler Point, the pure part: read a `[POINT:x,y:label:screenN]` tag, map
//! a point in a screenshot onto the monitor it was taken from, and pick the
//! UI Automation element a target names. No I/O.

/// A rectangle in physical pixels on the virtual desktop (monitors left of or
/// above the primary have negative origins).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
}

/// What a model said to point at, in its image's pixel space.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PointTag {
    pub x: u32,
    pub y: u32,
    pub label: Option<String>,
    /// 1-based monitor number from the image labels, when the model gave one.
    pub screen: Option<u32>,
}

/// A named UI element and where it is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Candidate {
    pub name: String,
    pub rect: Rect,
}

/// The last `[POINT:x,y(:label)(:screenN)]` in `text`. `[POINT:none]`, no
/// tag, or a malformed one (negative, missing a coordinate) is `None`.
#[must_use]
pub fn parse_point(text: &str) -> Option<PointTag> {
    static TAG: std::sync::OnceLock<regex::Regex> = std::sync::OnceLock::new();
    let tag = TAG.get_or_init(|| {
        regex::Regex::new(
            r"\[POINT:\s*(?:none|(\d+)\s*,\s*(\d+)\s*(?::\s*([^\]:]*?)\s*)?(?::\s*screen(\d+)\s*)?)\]",
        )
        .expect("point tag pattern compiles")
    });
    let caps = tag.captures_iter(text).last()?;
    let number = |i: usize| caps.get(i)?.as_str().parse::<u32>().ok();
    Some(PointTag {
        x: number(1)?,
        y: number(2)?,
        label: caps
            .get(3)
            .map(|m| m.as_str().trim().to_owned())
            .filter(|l| !l.is_empty()),
        screen: number(4),
    })
}

/// The last `[BOX:left,top,right,bottom]` in `text`, in the image's pixels:
/// what a circle or underline is drawn around. `None` when absent or empty.
#[must_use]
pub fn parse_box(text: &str) -> Option<(u32, u32, u32, u32)> {
    static TAG: std::sync::OnceLock<regex::Regex> = std::sync::OnceLock::new();
    let tag = TAG.get_or_init(|| {
        regex::Regex::new(r"\[BOX:\s*(\d+)\s*,\s*(\d+)\s*,\s*(\d+)\s*,\s*(\d+)\s*\]")
            .expect("box tag pattern compiles")
    });
    let caps = tag.captures_iter(text).last()?;
    let number = |i: usize| caps[i].parse::<u32>().ok();
    let (left, top, right, bottom) = (number(1)?, number(2)?, number(3)?, number(4)?);
    (right > left && bottom > top).then_some((left, top, right, bottom))
}

/// The last `[LINE:x1,y1,x2,y2]` in `text`, image pixels: a line or an edge
/// (a triangle's side) from one end to the other, traced rather than circled.
#[must_use]
pub fn parse_line(text: &str) -> Option<(u32, u32, u32, u32)> {
    static TAG: std::sync::OnceLock<regex::Regex> = std::sync::OnceLock::new();
    let tag = TAG.get_or_init(|| {
        regex::Regex::new(r"\[LINE:\s*(\d+)\s*,\s*(\d+)\s*,\s*(\d+)\s*,\s*(\d+)\s*\]")
            .expect("line tag pattern compiles")
    });
    let caps = tag.captures_iter(text).last()?;
    let number = |i: usize| caps[i].parse::<u32>().ok();
    let line = (number(1)?, number(2)?, number(3)?, number(4)?);
    (line.0 != line.2 || line.1 != line.3).then_some(line)
}

/// The last `[TEXT:…]` in `text`: the exact words of what was pointed at.
#[must_use]
pub fn parse_text(text: &str) -> Option<&str> {
    let (_, rest) = text.rsplit_once("[TEXT:")?;
    let (words, _) = rest.split_once(']')?;
    Some(words.trim()).filter(|w| !w.is_empty())
}

/// The text a target quotes (`the black "Get started free" button`): the
/// thing's visible name, when the model put it there instead of in `name`.
/// Left out, UI Automation never searched and vision alone pointed 200 px
/// off a button it would have found exactly (live, 2026-10-19).
#[must_use]
pub fn quoted(target: &str) -> Option<&str> {
    let (open, close) = [('"', '"'), ('\u{201C}', '\u{201D}')]
        .into_iter()
        .find(|(open, _)| target.contains(*open))?;
    let start = target.find(open)? + open.len_utf8();
    let len = target[start..].find(close)?;
    Some(target[start..start + len].trim()).filter(|n| !n.is_empty())
}

/// What UI Automation looks for: the control's `name` when the model gave
/// one, else the target when it is short enough to be a label (three words at
/// most). A description ("the Layout tab in the Word ribbon") is no control's
/// name: searching for one walked every window and found nothing, every time
/// (live, 2026-10-18).
#[must_use]
pub fn uia_name<'a>(name: Option<&'a str>, target: &'a str) -> Option<&'a str> {
    let short = |t: &&str| t.split_whitespace().count() <= 3;
    name.map(str::trim)
        .filter(|n| !n.is_empty())
        .or_else(|| Some(target.trim()).filter(|t| !t.is_empty()).filter(short))
}

/// A screen point (physical pixels) in an `image`-sized screenshot of
/// `monitor`; `None` when it is off that monitor. The inverse of
/// [`to_screen`].
#[must_use]
pub fn to_image(point: (i32, i32), image: (u32, u32), monitor: Rect) -> Option<(u32, u32)> {
    let inside = |p: i32, origin: i32, span: i32| p >= origin && p < origin + span;
    if !inside(point.0, monitor.x, monitor.width) || !inside(point.1, monitor.y, monitor.height) {
        return None;
    }
    let axis = |p: i32, origin: i32, span: i32, size: u32| {
        (f64::from(p - origin) * f64::from(size) / f64::from(span)).round() as u32
    };
    Some((
        axis(point.0, monitor.x, monitor.width, image.0),
        axis(point.1, monitor.y, monitor.height, image.1),
    ))
}

/// A point in an `image`-sized screenshot of `monitor`, in that monitor's
/// physical pixels. Never lands off the monitor, whatever the model said.
#[must_use]
pub fn to_screen(point: (u32, u32), image: (u32, u32), monitor: Rect) -> (i32, i32) {
    let axis = |p: u32, size: u32, origin: i32, span: i32| {
        let scaled = if size == 0 {
            0.0
        } else {
            f64::from(p) * f64::from(span) / f64::from(size)
        };
        origin + (scaled.round() as i32).clamp(0, (span - 1).max(0))
    };
    (
        axis(point.0, image.0, monitor.x, monitor.width),
        axis(point.1, image.1, monitor.y, monitor.height),
    )
}

/// The element `target` names: an exact name (case-insensitive) beats one
/// that contains it from the start of a word ("After Effects" in "Adobe After
/// Effects 2026 pinned", never "Start" in "restart"); among partial matches
/// the shortest name (fewest extra words); then the one nearest `hint` (the
/// cursor), else the first. `None` when nothing is named like it.
#[must_use]
pub fn choose_candidate<'a>(
    candidates: &'a [Candidate],
    target: &str,
    hint: Option<(i32, i32)>,
) -> Option<&'a Candidate> {
    rank_candidates(candidates, target, hint).into_iter().next()
}

/// Every element named like `target`, best first, by
/// [`choose_candidate`]'s order. Elements named like nothing are left out.
#[must_use]
pub fn rank_candidates<'a>(
    candidates: &'a [Candidate],
    target: &str,
    hint: Option<(i32, i32)>,
) -> Vec<&'a Candidate> {
    let want = target.trim().to_lowercase();
    // A whole word inside the name: "After Effects" in "Adobe After Effects
    // 2026 pinned", never "Start" in "restart" or "c" in "Close" (live,
    // 2026-10-18: the hypotenuse labelled c got a window's Close button).
    let whole_word = |name: &str| {
        let apart = |c: Option<char>| c.is_none_or(|c| !c.is_alphanumeric());
        name.match_indices(&want).any(|(i, m)| {
            apart(name[..i].chars().next_back()) && apart(name[i + m.len()..].chars().next())
        })
    };
    let score = |c: &Candidate| {
        let name = c.name.trim().to_lowercase();
        if name == want {
            2
        // A label of a letter or two ("c" on a triangle) is everywhere as a
        // word: "27°C" in the taskbar's weather widget (live, 2026-10-18).
        } else if want.chars().count() >= 3 && whole_word(&name) {
            1
        } else {
            0
        }
    };
    let extra = |c: &Candidate| c.name.trim().chars().count();
    let distance = |c: &Candidate| {
        hint.map_or(0, |(hx, hy)| {
            let (cx, cy) = (c.rect.x + c.rect.width / 2, c.rect.y + c.rect.height / 2);
            i64::from(cx - hx).pow(2) + i64::from(cy - hy).pow(2)
        })
    };
    let mut ranked: Vec<(u8, &Candidate)> = candidates
        .iter()
        .map(|c| (score(c), c))
        .filter(|(s, _)| *s > 0)
        .collect();
    ranked.sort_by_key(|(s, c)| {
        let extra = if *s == 1 { extra(c) } else { 0 };
        (std::cmp::Reverse(*s), extra, distance(c))
    });
    ranked.into_iter().map(|(_, c)| c).collect()
}

/// The name to show on the pointer. A taskbar button's accessible name
/// carries Windows' state ("Adobe After Effects 2026 pinned", "DaVinci
/// Resolve - 2 running windows pinned"); the label is the app's own name.
#[must_use]
pub fn display_name(name: &str) -> &str {
    let name = name.trim();
    let name = name.strip_suffix(" pinned").unwrap_or(name);
    match name.rfind(" - ") {
        Some(i) if name[i + 3..].contains("running window") => name[..i].trim_end(),
        _ => name,
    }
}

#[cfg(test)]
#[path = "tests/pointing.rs"]
mod tests;
