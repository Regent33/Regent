//! Letters as a pen writes them: a picture of the text in a handwriting font,
//! thinned to one line and followed from left to right. A model draws a cat well
//! enough by curves of its own and never a name that can be read: six tries at
//! "Ana" were cleared again (2026-12-28).

use super::{Line, Point, fine};
use crate::domain::pointing::Rect;

/// A picture of nothing but ink and paper.
pub(crate) struct Ink {
    pub(crate) width: usize,
    pub(crate) height: usize,
    pub(crate) dark: Vec<bool>,
}

type Spot = (usize, usize);

/// Left free around the text, of the height or the width it is given.
const MARGIN: f32 = 0.08;
/// A side line this short is a flaw of the thinning, not a stroke.
const SPUR: usize = 6;

/// The strokes of `ink`, as large as fits in the middle of `area`.
pub(crate) fn written(ink: Ink, area: &Rect) -> Vec<Line> {
    let lines = follow(&thin(ink));
    let all = || lines.iter().flatten();
    let least = |of: fn(&Point) -> f32| all().map(of).fold(f32::MAX, f32::min);
    let most = |of: fn(&Point) -> f32| all().map(of).fold(f32::MIN, f32::max);
    if lines.is_empty() {
        return Vec::new();
    }
    let (left, top) = (least(|p| p.0), least(|p| p.1));
    let (wide, high) = (most(|p| p.0) - left, most(|p| p.1) - top);
    let (width, height) = (area.width as f32, area.height as f32);
    let room = 1.0 - 2.0 * MARGIN;
    let by = (width * room / wide.max(1.0)).min(height * room / high.max(1.0));
    let at = |p: &Point| {
        (
            area.x as f32 + (width - wide * by) / 2.0 + (p.0 - left) * by,
            area.y as f32 + (height - high * by) / 2.0 + (p.1 - top) * by,
        )
    };
    let placed = |line: &Vec<Point>| fine(&line.iter().map(at).collect::<Vec<_>>());
    lines.iter().map(placed).collect()
}

/// The eight around a spot, clockwise from the one above.
fn around(ink: &Ink, (x, y): Spot) -> [Option<Spot>; 8] {
    const STEPS: [(isize, isize); 8] = [
        (0, -1),
        (1, -1),
        (1, 0),
        (1, 1),
        (0, 1),
        (-1, 1),
        (-1, 0),
        (-1, -1),
    ];
    STEPS.map(|(dx, dy)| {
        let to = (x.checked_add_signed(dx)?, y.checked_add_signed(dy)?);
        let inside = to.0 < ink.width && to.1 < ink.height;
        (inside && ink.dark[to.1 * ink.width + to.0]).then_some(to)
    })
}

/// Down to lines one spot wide (Zhang and Suen, 1984).
fn thin(mut ink: Ink) -> Ink {
    loop {
        let mut changed = false;
        for second in [false, true] {
            let mut gone = Vec::new();
            for (i, _) in ink.dark.iter().enumerate().filter(|(_, dark)| **dark) {
                let near = around(&ink, (i % ink.width, i / ink.width)).map(|n| n.is_some());
                let count = near.iter().filter(|n| **n).count();
                let turns = (0..8).filter(|n| !near[*n] && near[(n + 1) % 8]).count();
                let [up, _, right, _, down, _, left, _] = near;
                let edge = match second {
                    false => !(up && right && down || right && down && left),
                    true => !(up && right && left || up && down && left),
                };
                if (2..=6).contains(&count) && turns == 1 && edge {
                    gone.push(i);
                }
            }
            changed |= !gone.is_empty();
            for i in gone {
                ink.dark[i] = false;
            }
        }
        if !changed {
            return ink;
        }
    }
}

fn follow(ink: &Ink) -> Vec<Vec<Point>> {
    let mut seen = vec![false; ink.dark.len()];
    let spots = || {
        let columns = (0..ink.width).flat_map(|x| (0..ink.height).map(move |y| (x, y)));
        columns.filter(|&(x, y)| ink.dark[y * ink.width + x])
    };
    let ends = |spot: &Spot| around(ink, *spot).iter().flatten().count() <= 1;
    // From the ends first, left to right, and then what only goes round.
    let starts: Vec<Spot> = spots().filter(ends).chain(spots()).collect();
    let mut lines = Vec::new();
    for start in starts {
        if seen[start.1 * ink.width + start.0] {
            continue;
        }
        let line = walk(ink, start, &mut seen);
        let joins = |spot: &Spot| {
            let near = around(ink, *spot).into_iter().flatten();
            let own = |n: &Spot| line.contains(n);
            near.filter(|n| !own(n)).count() > 0
        };
        let spur = line.len() < SPUR && line.iter().any(joins);
        if !spur {
            lines.push(smooth(&line));
        }
    }
    lines
}

/// On from `start` to where nothing new is, as straight as it goes.
fn walk(ink: &Ink, start: Spot, seen: &mut [bool]) -> Vec<Spot> {
    /// So far back the way it goes is measured.
    const BACK: usize = 4;
    let mut line = vec![start];
    loop {
        let here = line[line.len() - 1];
        seen[here.1 * ink.width + here.0] = true;
        let from = line[line.len().saturating_sub(BACK + 1)];
        let along = |to: Spot| {
            let way = |a: usize, b: usize| b as f32 - a as f32;
            let (dx, dy) = (way(from.0, here.0), way(from.1, here.1));
            let (ex, ey) = (way(here.0, to.0), way(here.1, to.1));
            (dx * ex + dy * ey) / ex.hypot(ey)
        };
        let near = || around(ink, here).into_iter().flatten();
        let new = near()
            .filter(|n| !seen[n.1 * ink.width + n.0])
            .max_by(|a, b| along(*a).total_cmp(&along(*b)));
        match new {
            Some(next) => line.push(next),
            None => {
                // Up to the line it ends at, or back to where it began.
                let before = line.len().saturating_sub(3);
                line.extend(near().find(|n| !line[before..].contains(n)));
                return line;
            }
        }
    }
}

/// Without the steps of the grid it was read from.
fn smooth(line: &[Spot]) -> Vec<Point> {
    const WIDE: usize = 3;
    let last = line.len() - 1;
    let at = |i: usize| {
        let reach = WIDE.min(i).min(last - i);
        let part = &line[i - reach..=i + reach];
        let mean =
            |of: fn(&Spot) -> usize| part.iter().map(of).sum::<usize>() as f32 / part.len() as f32;
        (mean(|s| s.0), mean(|s| s.1))
    };
    (0..=last).map(at).collect()
}

#[cfg(test)]
#[path = "tests/skeleton.rs"]
mod tests;
