//! "Dark roast Size": the control called Size in the row of Dark roast. Six rows
//! of a list each have one, and people name it by what it belongs to.

use super::pointing::Rect;

/// Said between the two, or about what kind of thing it is.
const BETWEEN: [&str; 22] = [
    "for", "of", "the", "next", "to", "beside", "by", "in", "on", "at", "row", "from", "with",
    "dropdown", "list", "box", "field", "selector", "menu", "picker", "value", "'s",
];
/// The name of a control has at most this many words.
const LONGEST: usize = 3;

/// What the control may be called, and what its row says: every way to read it.
#[must_use]
pub(crate) fn name_and_row(target: &str) -> Vec<(String, String)> {
    let words: Vec<&str> = target
        .split(|c: char| c.is_whitespace() || ",:;()\"".contains(c))
        .filter(|w| !w.is_empty())
        .collect();
    let bare = |words: &[&str]| -> String {
        let said = |w: &&&str| !BETWEEN.contains(&w.to_lowercase().as_str());
        let words: Vec<&str> = words.iter().filter(said).copied().collect();
        words.join(" ")
    };
    let mut ways = Vec::new();
    for long in 1..=LONGEST.min(words.len().saturating_sub(1)) {
        let (row, name) = words.split_at(words.len() - long);
        ways.push((bare(name), bare(row)));
        let (name, row) = words.split_at(long);
        ways.push((bare(name), bare(row)));
    }
    ways.retain(|(name, row)| !name.is_empty() && !row.is_empty());
    ways.dedup();
    ways
}

/// The one of `controls` that stands in the row of `text`, when it is one.
#[must_use]
pub(crate) fn in_row(controls: &[Rect], text: &Rect) -> Option<usize> {
    let middle = |r: &Rect| r.y + r.height / 2;
    let same_row = |r: &&Rect| (middle(r) - middle(text)).abs() * 2 <= r.height.max(text.height);
    let mut there = controls.iter().enumerate().filter(|(_, r)| same_row(r));
    there
        .next()
        .map(|(i, _)| i)
        .filter(|_| there.next().is_none())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_control_is_named_by_the_row_it_is_in() {
        for target in [
            "Dark roast Size",
            "Size for Dark roast",
            "Size dropdown next to Dark roast",
            "Dark roast size field",
        ] {
            let ways = name_and_row(target);
            let is = |(name, row): &(String, String)| {
                name.eq_ignore_ascii_case("size") && row == "Dark roast"
            };
            assert!(ways.iter().any(is), "{target}: {ways:?}");
        }
        assert!(name_and_row("Size").is_empty());
    }

    #[test]
    fn the_row_is_the_height_the_text_is_at() {
        let at = |y: i32| Rect {
            x: 500,
            y,
            width: 100,
            height: 40,
        };
        let sizes = [at(100), at(200), at(300)];
        let text = |y: i32| Rect {
            x: 20,
            y,
            width: 90,
            height: 24,
        };
        assert_eq!(in_row(&sizes, &text(208)), Some(1));
        assert_eq!(in_row(&sizes, &text(258)), None);
        // Two in one row: either could be meant.
        assert_eq!(in_row(&[at(100), at(102)], &text(108)), None);
    }
}
