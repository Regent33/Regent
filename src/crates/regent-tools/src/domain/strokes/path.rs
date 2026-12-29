//! SVG path data as the points of its lines.

use super::Point;
use super::arc::arc;

/// Straight pieces a curve is read as.
const BENDS: usize = 20;
/// Places farther out than any screen.
const FAR: f32 = 100_000.0;

/// The lines of path data, closed ones ending where they began.
pub(super) fn lines(data: &str) -> Result<Vec<Vec<Point>>, String> {
    let mut pen = Pen::default();
    let mut read = Reader {
        text: data.as_bytes(),
        at: 0,
    };
    let mut command = None;
    while let Some(next) = read.command(command) {
        command = Some(next);
        // Half a drawing is worse than none: it can't be taken back.
        if pen.lines.is_empty() && !next.eq_ignore_ascii_case(&b'M')
            || pen.go(next, &mut read).is_none()
        {
            let near = data.get(..read.at).unwrap_or(data);
            let near: String = near.chars().rev().take(24).collect();
            let near: String = near.chars().rev().collect();
            return Err(format!("the path can't be read after \"{near}\""));
        }
    }
    if pen.lines.is_empty() || !read.done() {
        return Err("path takes SVG path data, like M 100 200 C 120 180 160 180 180 200".into());
    }
    if pen
        .lines
        .iter()
        .flatten()
        .any(|p| p.0.abs().max(p.1.abs()) > FAR)
    {
        return Err("the path leaves the screen".into());
    }
    Ok(pen.lines)
}

struct Reader<'a> {
    text: &'a [u8],
    at: usize,
}

impl Reader<'_> {
    fn done(&mut self) -> bool {
        self.skip();
        self.at >= self.text.len()
    }

    fn skip(&mut self) {
        while let Some(c) = self.text.get(self.at)
            && (c.is_ascii_whitespace() || *c == b',')
        {
            self.at += 1;
        }
    }

    /// The next command; the last one again when only its numbers go on.
    fn command(&mut self, last: Option<u8>) -> Option<u8> {
        self.skip();
        let next = *self.text.get(self.at)?;
        if next.is_ascii_alphabetic() {
            self.at += 1;
            return Some(next);
        }
        match last? {
            b'M' => Some(b'L'),
            b'm' => Some(b'l'),
            b'Z' | b'z' => None,
            same => Some(same),
        }
    }

    fn number(&mut self) -> Option<f32> {
        self.skip();
        let from = self.at;
        let (mut dot, mut power) = (false, false);
        while let Some(&c) = self.text.get(self.at) {
            let sign = matches!(c, b'+' | b'-');
            let starts = self.at == from || matches!(self.text[self.at - 1], b'e' | b'E');
            match c {
                b'0'..=b'9' => {}
                _ if sign && starts => {}
                b'.' if !dot && !power => dot = true,
                b'e' | b'E' if !power && self.at > from => power = true,
                _ => break,
            }
            self.at += 1;
        }
        let number = std::str::from_utf8(&self.text[from..self.at]).ok()?;
        number.parse().ok().filter(|n: &f32| n.is_finite())
    }

    /// The yes or no of an arc may stand right against the next number.
    fn flag(&mut self) -> Option<bool> {
        self.skip();
        let yes = match self.text.get(self.at)? {
            b'0' => false,
            b'1' => true,
            _ => return None,
        };
        self.at += 1;
        Some(yes)
    }
}

#[derive(Default)]
struct Pen {
    lines: Vec<Vec<Point>>,
    now: Point,
    start: Point,
    /// The next line begins afresh where the last one was closed.
    closed: bool,
    /// The last bend's handle, for a curve that goes on smoothly.
    cubic: Option<Point>,
    quad: Option<Point>,
}

impl Pen {
    fn to(&mut self, point: Point) {
        if std::mem::take(&mut self.closed) {
            self.lines.push(vec![self.now]);
        }
        if let Some(line) = self.lines.last_mut() {
            line.push(point);
        }
        self.now = point;
    }

    fn go(&mut self, command: u8, read: &mut Reader) -> Option<()> {
        let from = match command.is_ascii_lowercase() {
            true => self.now,
            false => (0.0, 0.0),
        };
        let mut point = || Some((from.0 + read.number()?, from.1 + read.number()?));
        let (cubic, quad) = (self.cubic.take(), self.quad.take());
        let mirrored = |handle: Option<Point>, now: Point| {
            handle.map_or(now, |h| (2.0 * now.0 - h.0, 2.0 * now.1 - h.1))
        };
        match command.to_ascii_uppercase() {
            b'M' => {
                self.now = point()?;
                self.start = self.now;
                self.closed = false;
                self.lines.push(vec![self.now]);
            }
            b'L' => {
                let to = point()?;
                self.to(to);
            }
            b'H' => {
                let to = (from.0 + read.number()?, self.now.1);
                self.to(to);
            }
            b'V' => {
                let to = (self.now.0, from.1 + read.number()?);
                self.to(to);
            }
            b'C' => {
                let (a, b, to) = (point()?, point()?, point()?);
                self.bend(a, b, to);
            }
            b'S' => {
                let a = mirrored(cubic, self.now);
                let (b, to) = (point()?, point()?);
                self.bend(a, b, to);
            }
            b'Q' => {
                let (handle, to) = (point()?, point()?);
                self.bow(handle, to);
            }
            b'T' => {
                let handle = mirrored(quad, self.now);
                let to = point()?;
                self.bow(handle, to);
            }
            b'A' => {
                let radii = (read.number()?.abs(), read.number()?.abs());
                let tilt = read.number()?.to_radians();
                let (large, sweep) = (read.flag()?, read.flag()?);
                let to = (from.0 + read.number()?, from.1 + read.number()?);
                for point in arc(self.now, radii, tilt, (large, sweep), to) {
                    self.to(point);
                }
            }
            b'Z' => {
                if self.now != self.start {
                    self.to(self.start);
                }
                self.closed = true;
            }
            _ => return None,
        }
        Some(())
    }

    fn bend(&mut self, a: Point, b: Point, to: Point) {
        let from = self.now;
        for i in 1..=BENDS {
            let t = i as f32 / BENDS as f32;
            let u = 1.0 - t;
            let at = |p: fn(Point) -> f32| {
                u * u * u * p(from)
                    + 3.0 * u * u * t * p(a)
                    + 3.0 * u * t * t * p(b)
                    + t * t * t * p(to)
            };
            self.to((at(|p| p.0), at(|p| p.1)));
        }
        self.cubic = Some(b);
    }

    fn bow(&mut self, handle: Point, to: Point) {
        let third = |end: Point| {
            let near = |e: f32, h: f32| e + 2.0 / 3.0 * (h - e);
            (near(end.0, handle.0), near(end.1, handle.1))
        };
        self.bend(third(self.now), third(to), to);
        self.cubic = None;
        self.quad = Some(handle);
    }
}

#[cfg(test)]
#[path = "tests/path.rs"]
mod tests;
