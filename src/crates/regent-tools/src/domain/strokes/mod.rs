//! A mouse that goes along curves with its button down: to draw, to sign, to
//! go around something. A model writes SVG path data well and a list of short
//! straight drags badly: "draw a cat" came to one dot (2026-12-28).

mod arc;
mod path;
mod skeleton;
#[cfg_attr(not(windows), allow(unused_imports))]
pub(crate) use skeleton::{Ink, written};

type Point = (f32, f32);

/// A stroke, moment by moment: where the mouse is within each.
pub(crate) type Stroke = Vec<Vec<(i32, i32)>>;

/// Many apps look where the mouse is once for each picture on the screen, and
/// join those places with straight lines. This far from the curve those may be.
const STRAY: f32 = 1.2;
/// An app that takes every place in between gets one this often, in pixels.
const FINE: f32 = 6.0;
/// Moments: about half a minute of drawing.
const MOST: usize = 2000;

/// The way of one stroke, in sixteenths of a pixel: a picture is often smaller
/// than its screen, and whole pixels of it make crooked letters there.
pub(crate) type Line = Vec<(i32, i32)>;
pub(crate) const PARTS: i32 = 16;

fn fine(line: &[Point]) -> Line {
    let part = |at: f32| (at * PARTS as f32).round() as i32;
    line.iter().map(|p| (part(p.0), part(p.1))).collect()
}

/// The pixel a place on a line is in.
pub(crate) fn pixel((x, y): (i32, i32)) -> (i32, i32) {
    let whole = |at: i32| (at + PARTS / 2).div_euclid(PARTS);
    (whole(x), whole(y))
}

/// The lines of SVG path data, in pixels there: one for each `M`.
pub(crate) fn lines(data: &str) -> Result<Vec<Line>, String> {
    let lines: Vec<Line> = path::lines(data)?.iter().map(|line| fine(line)).collect();
    strokes(&lines)?;
    Ok(lines)
}

/// `lines` as the mouse goes along them, in screen pixels.
pub(crate) fn strokes(lines: &[Line]) -> Result<Vec<Stroke>, String> {
    let whole = |at: i32| at as f32 / PARTS as f32;
    let strokes: Vec<Stroke> = lines
        .iter()
        .map(|line| {
            let line: Vec<Point> = line.iter().map(|&(x, y)| (whole(x), whole(y))).collect();
            moments(&line)
        })
        .collect();
    if strokes.iter().map(Vec::len).sum::<usize>() > MOST {
        return Err("the path is too long for one step: split it".into());
    }
    Ok(strokes)
}

fn moments(line: &[Point]) -> Stroke {
    let pixel = |p: &Point| (p.0.round() as i32, p.1.round() as i32);
    let mut stroke = vec![vec![pixel(&line[0])]];
    for bend in bends(line).windows(2) {
        let mut on_the_way = Vec::new();
        let mut last = line[bend[0]];
        for (i, p) in line.iter().enumerate().take(bend[1] + 1).skip(bend[0] + 1) {
            if i == bend[1] || (p.0 - last.0).hypot(p.1 - last.1) >= FINE {
                on_the_way.push(pixel(p));
                last = *p;
            }
        }
        // A dot has no way to go.
        if on_the_way.is_empty() {
            on_the_way.push(pixel(&line[bend[1]]));
        }
        stroke.push(on_the_way);
    }
    stroke
}

/// Which points of `line` it takes to keep its shape (Douglas and Peucker).
fn bends(line: &[Point]) -> Vec<usize> {
    let mut keep = vec![0];
    let mut parts = vec![(0, line.len() - 1)];
    while let Some((from, to)) = parts.pop() {
        let (a, b) = (line[from], line[to]);
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let long = dx.hypot(dy);
        let away = |i: usize| {
            let (x, y) = (line[i].0 - a.0, line[i].1 - a.1);
            match long < 1.0 {
                true => x.hypot(y),
                false => (x * dy - y * dx).abs() / long,
            }
        };
        let far = (from + 1..to).max_by(|i, j| away(*i).total_cmp(&away(*j)));
        match far.filter(|i| away(*i) > STRAY) {
            Some(i) => parts.extend([(i, to), (from, i)]),
            None => keep.push(to),
        }
    }
    keep
}

#[cfg(test)]
#[path = "tests/strokes.rs"]
mod tests;
