//! Finding a phrase in the words read off the screen. No I/O.

use super::pointing::Rect;

/// One word on the screen. Words come in reading order, line by line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Word {
    pub text: String,
    pub rect: Rect,
    pub line: usize,
    /// It is in the window in front.
    pub front: bool,
}

/// `words` line by line, up to about `most` bytes.
#[must_use]
pub fn as_text(words: &[Word], most: usize) -> String {
    let mut text = String::new();
    let mut line = None;
    for word in words {
        if text.len() > most {
            break;
        }
        text.push(if line == Some(word.line) { ' ' } else { '\n' });
        line = Some(word.line);
        text.push_str(&word.text);
    }
    text.trim().to_owned()
}

/// A place a phrase is written: one rectangle for each line it runs over.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Passage {
    pub lines: Vec<Rect>,
    /// Letters that differ from what was asked for; 0 is word for word.
    pub off: usize,
    /// It stands on its own, as a button or a menu item does, not inside a
    /// sentence.
    pub apart: bool,
    /// It is in the window in front.
    pub front: bool,
}

impl Passage {
    /// The rectangle round all of it.
    #[must_use]
    pub fn whole(&self) -> Rect {
        self.lines[1..]
            .iter()
            .fold(self.lines[0], |a, b| union(a, *b))
    }
}

fn union(a: Rect, b: Rect) -> Rect {
    let (x, y) = (a.x.min(b.x), a.y.min(b.y));
    Rect {
        x,
        y,
        width: (a.x + a.width).max(b.x + b.width) - x,
        height: (a.y + a.height).max(b.y + b.height) - y,
    }
}

/// Everywhere `phrase` is written, the closest spellings only: with the exact
/// words on screen, "Expert" is no longer taken for "Export". Where the window
/// in front has it, the windows behind don't count.
#[must_use]
pub fn find_phrase(words: &[Word], phrase: &str) -> Vec<Passage> {
    let want = plain_words(phrase);
    if want.is_empty() {
        return Vec::new();
    }
    let seen: Vec<String> = words.iter().map(|w| plain(&w.text)).collect();
    let mut found: Vec<Passage> = (0..words.len())
        .filter_map(|start| follow(words, &seen, &want, start))
        .collect();
    let best = found.iter().map(|p| p.off).min().unwrap_or(0);
    found.retain(|p| p.off == best);
    if found.iter().any(|p| p.front) {
        found.retain(|p| p.front);
    }
    found
}

/// Where `phrase` is written, when there is no doubt about it: word for word,
/// in one place only, on its own or long enough to be nothing else, and the
/// `target` it is part of doesn't ask for something beside it.
#[must_use]
pub fn only_place(words: &[Word], phrase: &str, target: &str) -> Option<Passage> {
    // The words are not the thing itself: a picture with a name, or a control
    // whose name is written next to it.
    const NOT_THE_WORDS: [&str; 26] = [
        "icon",
        "logo",
        "image",
        "picture",
        "photo",
        "symbol",
        "avatar",
        "thumbnail",
        "video",
        "checkbox",
        "check",
        "box",
        "toggle",
        "switch",
        "slider",
        "field",
        "input",
        "dropdown",
        "arrow",
        "next",
        "beside",
        "near",
        "above",
        "below",
        "under",
        "shape",
    ];
    let named = plain_words(phrase);
    let beside = plain_words(target)
        .iter()
        .any(|w| !named.contains(w) && NOT_THE_WORDS.contains(&w.as_str()));
    if beside || named.iter().map(|w| w.chars().count()).sum::<usize>() < 3 {
        return None;
    }
    let mut found = find_phrase(words, phrase);
    let place = found.pop().filter(|p| found.is_empty() && p.off == 0)?;
    (place.apart || named.len() >= 3).then_some(place)
}

fn plain_words(text: &str) -> Vec<String> {
    text.split_whitespace()
        .map(plain)
        .filter(|w| !w.is_empty())
        .collect()
}

/// The phrase read from word `start` on, over as many lines as it takes.
fn follow(words: &[Word], seen: &[String], want: &[String], start: usize) -> Option<Passage> {
    let mut off = differ(&seen[start], &want[0])?;
    let mut lines = vec![words[start].rect];
    let mut at = start;
    let mut next = 1;
    while next < want.len() {
        let mut to = at + 1;
        // Punctuation on its own ("·", "|") is not a word of the phrase.
        while to < words.len() && words[to].line == words[at].line && seen[to].is_empty() {
            to += 1;
        }
        let same_line = to < words.len() && words[to].line == words[at].line;
        if same_line {
            off += differ(&seen[to], &want[next])?;
            let last = lines.last_mut()?;
            *last = union(*last, words[to].rect);
        } else {
            to = line_below(words, at)?;
            off += differ(&seen[to], &want[next])?;
            lines.push(words[to].rect);
        }
        at = to;
        next += 1;
    }
    // Words of a sentence sit a quarter of a letter's height or so apart.
    let gap = |a: usize, b: usize| {
        let (a, b) = (&words[a], &words[b]);
        a.line != b.line || (b.rect.x - a.rect.x - a.rect.width) * 5 > b.rect.height * 4
    };
    let apart = (start == 0 || gap(start - 1, start)) && (at + 1 == words.len() || gap(at, at + 1));
    Some(Passage {
        lines,
        off,
        apart,
        front: words[start].front,
    })
}

/// The first word of the line a paragraph goes on with after word `at`: the
/// nearest one just below that shares its column.
fn line_below(words: &[Word], at: usize) -> Option<usize> {
    let line = |n: usize| {
        words
            .iter()
            .filter(move |w| w.line == n)
            .map(|w| w.rect)
            .reduce(union)
    };
    let here = line(words[at].line)?;
    words
        .iter()
        .enumerate()
        .filter(|(i, w)| *i == 0 || words[i - 1].line != w.line)
        .filter_map(|(i, w)| {
            let there = line(w.line)?;
            let down = there.y - here.y;
            let shares = there.x < here.x + here.width && here.x < there.x + there.width;
            // Closer than half a line is the same line; past two and a half
            // it is another paragraph.
            (shares && down * 2 > here.height && down * 2 < here.height * 5).then_some((down, i))
        })
        .min()
        .map(|(_, i)| i)
}

/// Lower case, letters and digits only: `"Layout,"` reads as `layout`.
fn plain(word: &str) -> String {
    word.chars()
        .filter(|c| c.is_alphanumeric())
        .flat_map(char::to_lowercase)
        .collect()
}

/// How many letters two words differ by, or `None` for different words. The
/// reader may take an l for a 1; short words must match outright.
fn differ(seen: &str, want: &str) -> Option<usize> {
    if seen == want {
        return Some(0);
    }
    let (a, b): (Vec<char>, Vec<char>) = (seen.chars().collect(), want.chars().collect());
    let room = (b.len() / 5).min(2);
    if a.len().abs_diff(b.len()) > room {
        return None;
    }
    let mut row: Vec<usize> = (0..=b.len()).collect();
    for (i, x) in a.iter().enumerate() {
        let mut corner = row[0];
        row[0] = i + 1;
        for (j, y) in b.iter().enumerate() {
            let swap = corner + usize::from(x != y);
            corner = row[j + 1];
            row[j + 1] = swap.min(corner + 1).min(row[j] + 1);
        }
    }
    Some(row[b.len()]).filter(|off| *off <= room)
}

#[cfg(test)]
#[path = "tests/reading.rs"]
mod tests;
