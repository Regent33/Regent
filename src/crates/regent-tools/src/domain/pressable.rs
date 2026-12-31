//! What can be pressed in a window, in few words: the names Windows gives, in
//! their groups, and which are on or greyed out. With these a model aims at
//! "Shape fill" by its name. Without them it asked for the "Fill dropdown" in
//! Paint and got the paint bucket, twice (the owner's call, 2026-12-27).

use super::named::{overlap, same};
use super::pointing::Rect;

/// One thing in a window, in the order the window lists them.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Thing {
    pub name: String,
    pub rect: Rect,
    /// It holds other things ("Shapes"), and is not to be pressed itself.
    pub group: bool,
    pub enabled: bool,
    /// Pressed in, ticked or chosen; `None` for what can't be.
    pub on: Option<bool>,
    /// The page of a browser, or a document.
    pub page: bool,
    /// What a field, a list to choose from or a slider holds: it is set, not
    /// pressed.
    pub holds: Option<String>,
}

/// Whether a page is there and nothing on it has a name yet: a browser begins
/// to describe one only once somebody asks.
#[must_use]
pub fn undescribed(things: &[Thing]) -> bool {
    let on = |page: &Thing| {
        let inside = |t: &&Thing| !t.group && holds(&page.rect, middle(&t.rect));
        things.iter().any(|t| inside(&t))
    };
    let mut pages = things.iter().filter(|t| t.page).peekable();
    pages.peek().is_some() && !pages.any(on)
}

/// A place to work in, a sheet or a page: named, this large, and with nothing in
/// it to press. Regent drew a house whose walls began left of Paint's sheet and
/// whose roof lay above it, as nobody had told it where the sheet is.
const AREA: (i32, i32) = (200, 150);

/// Longer than this, a name is the text of a row or a message.
const LONGEST: usize = 48;
/// Cut off, an address leads nowhere: "remember this website".
const LONGEST_ADDRESS: usize = 300;

/// The names, a line for each group, in at most about `most` characters.
/// `None` when nothing there has a name. What is there twice gets its place.
#[must_use]
pub fn told(things: &[Thing], most: usize) -> Option<String> {
    let mut rows: Vec<(Option<&Thing>, Vec<Thing>)> = Vec::new();
    let mut groups: Vec<&Thing> = Vec::new();
    for thing in things.iter().filter(|t| !t.name.trim().is_empty()) {
        if thing.group {
            groups.push(thing);
            continue;
        }
        let holds = |g: &&&Thing| holds(&g.rect, middle(&thing.rect));
        let group = groups.iter().rev().find(holds).copied();
        // A button in a list row of the same name is one place to press.
        let twin =
            |t: &&mut Thing| same(&t.name) == same(&thing.name) && overlap(&t.rect, &thing.rect);
        if let Some(twin) = rows.iter_mut().flat_map(|(_, all)| all).find(twin) {
            twin.on = twin.on.or(thing.on);
            twin.enabled &= thing.enabled;
            continue;
        }
        match rows.last_mut() {
            Some((last, all)) if *last == group => all.push(thing.clone()),
            _ => rows.push((group, vec![thing.clone()])),
        }
    }
    let all: Vec<String> = rows
        .iter()
        .flat_map(|(_, row)| row)
        .map(|t| same(&t.name))
        .collect();
    let twice = |thing: &Thing| all.iter().filter(|n| **n == same(&thing.name)).count() > 1;
    let (mut text, mut left) = (String::new(), all.len());
    let mut add = |title: String, things: &[&Thing]| {
        if things.is_empty() || text.chars().count() >= most {
            return;
        }
        let mut line = title;
        for (i, thing) in things.iter().enumerate() {
            let name = one(thing, twice(thing));
            if text.chars().count() + line.chars().count() + name.chars().count() > most {
                break;
            }
            line.push_str(if i > 0 { ", " } else { "" });
            line.push_str(&name);
            left -= 1;
        }
        text.push_str(&line);
        text.push('\n');
    };
    // First what can be set: six lists called Size were opened and gone through
    // by letters, wrong, where one step each sets them (2026-12-28).
    let fields = rows.iter().flat_map(|(_, row)| row);
    let fields: Vec<&Thing> = fields.filter(|t| t.holds.is_some()).collect();
    add(
        "To set (action set, no click), with what each holds: ".into(),
        &fields,
    );
    for (group, row) in &rows {
        let title = group.map(|g| format!("{}: ", short(&g.name)));
        let row: Vec<&Thing> = row.iter().filter(|t| t.holds.is_none()).collect();
        add(title.unwrap_or_default(), &row);
    }
    if left > 0 && !all.is_empty() {
        text.push_str(&format!("and {left} more"));
    }
    let mut text = text.trim_end().to_owned();
    for area in groups.iter().filter(|g| is_area(g, things)).take(3) {
        let r = &area.rect;
        text.push_str(&format!(
            "\nArea \"{}\", from ({}, {}) to ({}, {}): what you draw or drop has to stay inside it",
            short(&area.name),
            r.x,
            r.y,
            r.x + r.width,
            r.y + r.height
        ));
    }
    let text = text.trim();
    (!text.is_empty()).then(|| text.to_owned())
}

fn holds(r: &Rect, (x, y): (i32, i32)) -> bool {
    (r.x..r.x + r.width).contains(&x) && (r.y..r.y + r.height).contains(&y)
}

fn is_area(group: &Thing, things: &[Thing]) -> bool {
    let r = &group.rect;
    let large = r.width >= AREA.0 && r.height >= AREA.1;
    let named = |t: &&Thing| !t.name.trim().is_empty() && !std::ptr::eq(*t, group);
    large
        && !things
            .iter()
            .filter(named)
            .any(|t| holds(r, middle(&t.rect)))
}

fn middle(r: &Rect) -> (i32, i32) {
    (r.x + r.width / 2, r.y + r.height / 2)
}

fn one(thing: &Thing, twice: bool) -> String {
    let mut told = short(&thing.name);
    if let Some(holds) = &thing.holds {
        told.push_str(" = ");
        told.push_str(&match holds.trim() {
            "" => "nothing".into(),
            holds if holds.contains('.') && holds.contains('/') && !holds.contains(' ') => {
                format!("{:?}", cut(holds, LONGEST_ADDRESS))
            }
            holds => format!("{:?}", short(holds)),
        });
    }
    if twice {
        let (x, y) = middle(&thing.rect);
        told.push_str(&format!(" at ({x}, {y})"));
    }
    told.push_str(match (thing.enabled, thing.on) {
        (false, _) => " (greyed out)",
        (true, Some(true)) => " (on)",
        _ => "",
    });
    told
}

/// On one line, and cut where it goes on for long.
fn short(name: &str) -> String {
    cut(name, LONGEST)
}

fn cut(name: &str, most: usize) -> String {
    let line = name.split_whitespace().collect::<Vec<_>>().join(" ");
    match line.char_indices().nth(most) {
        Some((end, _)) => format!("{}…", &line[..end]),
        None => line,
    }
}

#[cfg(test)]
#[path = "tests/pressable.rs"]
mod tests;
