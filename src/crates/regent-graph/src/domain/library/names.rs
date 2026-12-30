//! A file name from words somebody else chose.

use regent_kernel::is_invisible_or_control;

const LONGEST: usize = 80;

/// `raw` as the name of one file: no path, nothing Windows keeps for itself or
/// reads as something else (`page.md:hidden`, `FERRYT~1`), nothing that breaks
/// a `[[link]]`. `None` when no name is left.
#[must_use]
pub fn safe_name(raw: &str) -> Option<String> {
    let spaced: String = raw
        .chars()
        .map(|c| {
            let taken = r#"/\:*?"<>|#^[]%~`"#.contains(c) || is_invisible_or_control(c);
            if taken { ' ' } else { c }
        })
        .collect();
    let words = spaced.split_whitespace().collect::<Vec<_>>().join(" ");
    let short: String = words
        .trim_matches(['.', ' '])
        .chars()
        .take(LONGEST)
        .collect();
    let name = short.trim_matches(['.', ' ']);
    let stem = name.split('.').next().unwrap_or(name).trim_end();
    match name {
        "" => None,
        _ if is_device(stem) => Some(format!("_{name}")),
        _ => Some(name.to_owned()),
    }
}

/// Windows opens `CON`, `nul.txt` or `COM1.md` as a device, in any folder.
fn is_device(stem: &str) -> bool {
    let stem = stem.to_uppercase();
    let port = |rest: &str| rest.chars().count() == 1 && "0123456789¹²³".contains(rest);
    ["CON", "PRN", "AUX", "NUL", "CONIN$", "CONOUT$"].contains(&stem.as_str())
        || ["COM", "LPT"]
            .iter()
            .any(|kind| stem.strip_prefix(kind).is_some_and(port))
}

/// Whether two names are one file on a disk that doesn't tell `A` from `a`.
pub(crate) fn same(one: &str, other: &str) -> bool {
    one.to_lowercase() == other.to_lowercase()
}

/// `text` without the characters a reader can't see and a model can. The two
/// joiners that emoji and several scripts need stay.
#[must_use]
pub fn visible(text: &str) -> String {
    let joins = |c: char| matches!(c, '\u{200C}' | '\u{200D}');
    text.chars()
        .filter(|c| !is_invisible_or_control(*c) || joins(*c))
        .collect()
}
