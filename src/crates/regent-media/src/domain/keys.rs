//! Keys as people write them (`Enter`, `Control+z`), for the browser.

use serde_json::{Value, json};

/// Name, code and number of the keys that write nothing.
const NAMED: &[(&str, u32)] = &[
    ("Backspace", 8),
    ("Tab", 9),
    ("Enter", 13),
    ("Escape", 27),
    ("PageUp", 33),
    ("PageDown", 34),
    ("End", 35),
    ("Home", 36),
    ("ArrowLeft", 37),
    ("ArrowUp", 38),
    ("ArrowRight", 39),
    ("ArrowDown", 40),
    ("Delete", 46),
    ("F2", 113),
];

/// What one key press is to the browser, down and up. `None`: no such key.
#[must_use]
pub fn press(written: &str) -> Option<[Value; 2]> {
    let mut parts: Vec<&str> = written.split('+').collect();
    // `Control++` is the plus.
    if written.ends_with('+') {
        parts.truncate(parts.len().saturating_sub(2));
        parts.push("+");
    }
    let key = parts.pop()?;
    let mut held = 0;
    for part in parts {
        held |= match part.to_lowercase().as_str() {
            "alt" => 1,
            "control" | "ctrl" => 2,
            "meta" | "cmd" => 4,
            "shift" => 8,
            _ => return None,
        };
    }
    let named = NAMED
        .iter()
        .find(|(name, _)| name.eq_ignore_ascii_case(key));
    let mut letters = key.chars();
    let (name, number, text) = match (named, letters.next(), letters.next()) {
        (Some((name, number)), ..) => {
            let text = (*name == "Enter").then(|| "\r".to_owned());
            ((*name).to_owned(), *number, text)
        }
        (None, Some(one), None) => {
            let number = if one.is_ascii_alphanumeric() {
                one.to_ascii_uppercase() as u32
            } else {
                0
            };
            // With Control held it is an order, and writes nothing.
            (
                one.to_string(),
                number,
                (held & 7 == 0).then(|| one.to_string()),
            )
        }
        (None, ..) if key.eq_ignore_ascii_case("space") => {
            (" ".to_owned(), 32, Some(" ".to_owned()))
        }
        _ => return None,
    };
    let event = |kind: &str| {
        json!({
            "type": kind, "key": name, "modifiers": held, "windowsVirtualKeyCode": number,
            "code": if named.is_some() { name.as_str() } else { "" },
        })
    };
    let (mut down, up) = (event("rawKeyDown"), event("keyUp"));
    if let Some(text) = text {
        down["type"] = json!("keyDown");
        down["text"] = json!(text);
    }
    Some([down, up])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_are_read_as_they_are_written() {
        let down = |written: &str| press(written).unwrap()[0].clone();
        assert_eq!(down("enter")["text"], "\r");
        assert_eq!(
            (down("a")["text"].as_str(), down("a")["modifiers"].as_i64()),
            (Some("a"), Some(0))
        );
        let undo = down("Control+z");
        assert_eq!(
            (undo["key"].as_str(), undo["modifiers"].as_i64()),
            (Some("z"), Some(2))
        );
        assert!(undo.get("text").is_none(), "it would write a z");
        assert_eq!(down("Ctrl+Shift+ArrowDown")["modifiers"], 10);
        assert_eq!(down("+")["text"], "+");
        assert_eq!(down("Control++")["key"], "+");
        assert!(press("Nothing").is_none() && press("Hyper+a").is_none());
    }
}
