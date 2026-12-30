//! Python, split into the parts `names.rs` looks at. It must see what Python sees:
//! where the two differ, code could hide.

use super::Part;

/// Splits Python into its parts. What stands in the braces of an f-text is code.
pub(super) fn read(code: &str, parts: &mut Vec<Part>) -> Result<(), String> {
    let all: Vec<char> = code.chars().collect();
    let at = |i: usize| all.get(i).copied().unwrap_or('\0');
    let (mut i, mut depth) = (0, 0usize);
    while i < all.len() {
        let c = all[i];
        let from = i;
        if c == '#' {
            while i < all.len() && all[i] != '\n' {
                i += 1;
            }
        } else if c == '\\' && at(i + 1) == '\n' {
            i += 2;
        } else if c == ';' || (c == '\n' && depth == 0) {
            parts.push(Part::Line);
            i += 1;
        } else if c.is_ascii_whitespace() {
            i += 1;
        } else if c.is_ascii_digit() || (c == '.' && at(i + 1).is_ascii_digit()) {
            i = number_from(&all, i);
            parts.push(Part::Value);
        } else if c.is_ascii_alphabetic() || c == '_' || c == '"' || c == '\'' {
            while at(i).is_ascii_alphanumeric() || at(i) == '_' {
                i += 1;
            }
            let word: String = all[from..i].iter().collect();
            if !matches!(at(i), '"' | '\'') {
                parts.push(Part::Name(word));
                continue;
            }
            let how = word.to_ascii_lowercase();
            if !matches!(
                how.as_str(),
                "" | "r" | "u" | "b" | "f" | "rb" | "br" | "rf" | "fr"
            ) {
                return Err(format!("`{word}` before a text"));
            }
            let (text, after) = text_from(&all, i).ok_or("a text without an end")?;
            i = after;
            parts.push(Part::Value);
            if how.contains('f') {
                for inner in braces(text)? {
                    parts.push(Part::Line);
                    read(&inner, parts)?;
                    parts.push(Part::Line);
                }
            }
        } else if c.is_ascii() {
            match c {
                '(' | '[' | '{' => depth += 1,
                ')' | ']' | '}' => depth = depth.saturating_sub(1),
                _ => {}
            }
            parts.push(Part::Sign(c));
            i += 1;
        } else {
            return Err("a letter that isn't one of Python's".to_owned());
        }
    }
    Ok(())
}

/// Where the number at `i` is over: one point, one power, never a name behind it.
fn number_from(all: &[char], mut i: usize) -> usize {
    let at = |i: usize| all.get(i).copied().unwrap_or('\0');
    let digits = |mut i: usize, of: fn(&char) -> bool| {
        while of(&at(i)) || at(i) == '_' {
            i += 1;
        }
        i
    };
    if at(i) == '0' && matches!(at(i + 1), 'x' | 'X' | 'b' | 'B' | 'o' | 'O') {
        return digits(i + 2, char::is_ascii_hexdigit);
    }
    i = digits(i, char::is_ascii_digit);
    if at(i) == '.' {
        i = digits(i + 1, char::is_ascii_digit);
    }
    let sign = usize::from(matches!(at(i + 1), '+' | '-'));
    if matches!(at(i), 'e' | 'E') && at(i + 1 + sign).is_ascii_digit() {
        i = digits(i + 1 + sign, char::is_ascii_digit);
    }
    i + usize::from(matches!(at(i), 'j' | 'J'))
}

/// The text that begins with the quote at `i`, and where it is over.
fn text_from(all: &[char], i: usize) -> Option<(&[char], usize)> {
    let quote = all[i];
    let long = all.get(i + 1) == Some(&quote) && all.get(i + 2) == Some(&quote);
    let width = if long { 3 } else { 1 };
    let start = i + width;
    let mut j = start;
    while j < all.len() {
        match all[j] {
            '\\' => j += 2,
            '\n' if !long => return None,
            c if c == quote && (!long || all.get(j..j + 3) == Some(&[quote; 3])) => {
                return Some((&all[start..j], j + width));
            }
            _ => j += 1,
        }
    }
    None
}

/// The code in an f-text: what stands between single braces.
fn braces(text: &[char]) -> Result<Vec<String>, String> {
    let (mut found, mut depth, mut inner) = (Vec::new(), 0usize, String::new());
    let mut i = 0;
    while i < text.len() {
        let c = text[i];
        let twice = depth == 0 && text.get(i + 1) == Some(&c);
        match c {
            '{' | '}' if twice => i += 1,
            '{' => {
                depth += 1;
                inner.push(if depth == 1 { ' ' } else { c });
            }
            '}' if depth > 0 => {
                depth -= 1;
                match depth {
                    0 => found.push(std::mem::take(&mut inner)),
                    _ => inner.push(c),
                }
            }
            _ if depth > 0 => inner.push(c),
            _ => {}
        }
        i += 1;
    }
    match depth {
        0 => Ok(found),
        _ => Err("a text without an end".to_owned()),
    }
}
