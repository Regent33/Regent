//! Key names to Windows virtual-key codes, for the native backend.

use super::native;
pub(super) use crate::domain::mouse::WIN;
use crate::domain::mouse::{ALT, CTRL, SHIFT, modifier};

/// Held at once; more than this is a slip.
const MOST: usize = 6;
const CTRLS: [u8; 3] = [CTRL, 0xA2, 0xA3];
const ALTS: [u8; 3] = [ALT, 0xA4, 0xA5];

/// `ctrl+shift+s` as (what to hold, in order; the key to tap). Plain keys can
/// be held together too, as in a game: `shift+w+space`. An unknown name is an
/// error: a loud one beats a wrong key.
pub(super) fn parse(combo: &str) -> Result<(Vec<u8>, u8), String> {
    let combo = combo.trim().to_lowercase();
    // The last `+` may be the key itself: `ctrl++` zooms in.
    let (held, key) = match combo.rsplit_once('+') {
        Some((held, "")) => (held.trim_end_matches('+'), "+"),
        Some((held, key)) => (held, key.trim()),
        None => ("", combo.as_str()),
    };
    let code = |name: &str| {
        let modifier = modifier(name).map(|vk| (vk, false));
        modifier
            .or_else(|| key_to_vk(name))
            .ok_or_else(|| format!("no key is called '{name}'; to write text use the type action"))
    };
    let mut hold = Vec::new();
    for name in held.split('+').map(str::trim).filter(|n| !n.is_empty()) {
        let (vk, shift) = code(name)?;
        hold.extend(shift.then_some(SHIFT));
        hold.push(vk);
    }
    let (vk, shift) = code(key)?;
    let command = |vk: &u8| *vk == WIN || CTRLS.contains(vk) || ALTS.contains(vk);
    let plain = |vk: &u8| !command(vk) && *vk != SHIFT && !(0xA0..=0xA1).contains(vk);
    if hold.iter().any(plain) && (command(&vk) || hold.iter().any(command)) {
        return Err(format!(
            "'{combo}' is more than one shortcut; press them one after another (only plain keys, \
             like w+space, are held together)"
        ));
    }
    if shift && !hold.contains(&SHIFT) {
        hold.push(SHIFT);
    }
    let mut once = Vec::new();
    for key in hold {
        if key != vk && !once.contains(&key) {
            once.push(key);
        }
    }
    match once.len() < MOST {
        true => Ok((once, vk)),
        false => Err(format!("{MOST} keys at once is the most")),
    }
}

/// The keys of `combo` that are held as they are, when there are several:
/// `w+space`. None for a shortcut: Shift + Enter is not Enter.
pub(super) fn plain(combo: &str) -> Vec<&str> {
    let names = combo.split('+').map(str::trim).filter(|n| !n.is_empty());
    let plain: Vec<&str> = names
        .filter(|n| modifier(&n.to_lowercase()).is_none())
        .collect();
    if plain.len() > 1 { plain } else { Vec::new() }
}

/// Whether it closes a tab or a window, whatever its keys are called.
pub(super) fn closes(combo: &str) -> bool {
    let Ok((mut all, key)) = parse(combo) else {
        return false;
    };
    all.push(key);
    let has = |keys: &[u8]| all.iter().any(|vk| keys.contains(vk));
    let (ctrl, alt) = (has(&CTRLS), has(&ALTS));
    ctrl && !alt && has(b"W") || alt && has(&[0x73])
}

/// Whether it only moves something: a cursor, a selection, a page, a video.
/// It opens and presses nothing, so the next key can follow at once.
pub(super) fn moves(combo: &str) -> bool {
    let only = |held: &[u8]| held.iter().all(|vk| *vk == SHIFT || CTRLS.contains(vk));
    // Page up/down, End, Home and the arrows; Tab, but not to another tab.
    matches!(parse(combo), Ok((held, 0x21..=0x28)) if only(&held))
        || matches!(parse(combo), Ok((held, 0x09)) if held.iter().all(|vk| *vk == SHIFT))
}

/// Backspace and Delete.
pub(super) fn erases(combo: &str) -> bool {
    matches!(parse(combo), Ok((_, 0x08 | 0x2E)))
}

/// Louder or quieter.
pub(super) fn volume(vk: u8) -> bool {
    matches!(vk, 0xAE | 0xAF)
}

/// Whether `combo` does the same whatever window is in front: the sound, the
/// music, the desktop.
pub(super) fn everywhere(combo: &str) -> bool {
    let combo = combo.trim().to_lowercase();
    combo == "win+d" || !combo.contains('+') && matches!(key_to_vk(&combo), Some((0xAD..=0xB3, _)))
}

/// The code for a key name, and whether Shift goes with it.
fn key_to_vk(k: &str) -> Option<(u8, bool)> {
    let vk = match k {
        "enter" | "return" => 0x0D,
        "tab" => 0x09,
        "esc" | "escape" => 0x1B,
        "space" | "spacebar" => 0x20,
        "backspace" | "bksp" | "bs" => 0x08,
        "delete" | "del" => 0x2E,
        "insert" | "ins" => 0x2D,
        "home" => 0x24,
        "end" => 0x23,
        "pageup" | "pgup" => 0x21,
        "pagedown" | "pgdn" => 0x22,
        "up" => 0x26,
        "down" => 0x28,
        "left" => 0x25,
        "right" => 0x27,
        "printscreen" | "prtsc" | "prtscr" | "prtscn" => 0x2C,
        "pause" | "break" => 0x13,
        "help" => 0x2F,
        "capslock" => 0x14,
        "numlock" => 0x90,
        "scrolllock" => 0x91,
        // Numpad operators (the magnifier's Win + Plus/Minus lands on these).
        "add" | "plus" => 0x6B,
        "subtract" | "minus" => 0x6D,
        "multiply" => 0x6A,
        "divide" => 0x6F,
        "volumeup" | "volup" => 0xAF,
        "volumedown" | "voldown" => 0xAE,
        "mute" | "volumemute" | "volmute" => 0xAD,
        "medianext" | "nexttrack" => 0xB0,
        "mediaprev" | "prevtrack" | "previoustrack" => 0xB1,
        "mediastop" => 0xB2,
        "mediaplay" | "playpause" | "mediaplaypause" => 0xB3,
        "browserback" => 0xA6,
        "browserforward" => 0xA7,
        "browserrefresh" => 0xA8,
        "browserstop" => 0xA9,
        "browsersearch" => 0xAA,
        "browserfavorites" => 0xAB,
        "browserhome" => 0xAC,
        "apps" | "menu" | "contextmenu" => 0x5D,
        // Where it matters which of the two, or that it is the numpad's.
        "lshift" => 0xA0,
        "rshift" => 0xA1,
        "lctrl" => 0xA2,
        "rctrl" => 0xA3,
        "lalt" => 0xA4,
        "ralt" | "altgr" => 0xA5,
        "decimal" => 0x6E,
        other => {
            let pad = other.strip_prefix("num").filter(|n| n.len() == 1);
            if let Some(n) = pad.and_then(|n| n.parse::<u8>().ok()) {
                return Some((0x60 + n, false));
            }
            let mut chars = other.chars();
            return match (chars.next()?, chars.as_str()) {
                (c, "") if c.is_ascii_alphanumeric() => Some((c.to_ascii_uppercase() as u8, false)),
                (c, "") => native::char_key(c).or_else(|| us_key(c)),
                ('f', n) => {
                    let n = n.parse::<u8>().ok().filter(|n| (1..=24).contains(n))?;
                    Some((0x70 + n - 1, false))
                }
                _ => None,
            };
        }
    };
    Some((vk, false))
}

/// Punctuation on a US keyboard, for a character the user's layout has no key
/// for (`/` on some), where apps still expect the US position.
fn us_key(c: char) -> Option<(u8, bool)> {
    let (vk, plain) = match c {
        ';' | ':' => (0xBA, ';'),
        '=' | '+' => (0xBB, '='),
        ',' | '<' => (0xBC, ','),
        '-' | '_' => (0xBD, '-'),
        '.' | '>' => (0xBE, '.'),
        '/' | '?' => (0xBF, '/'),
        '`' | '~' => (0xC0, '`'),
        '[' | '{' => (0xDB, '['),
        '\\' | '|' => (0xDC, '\\'),
        ']' | '}' => (0xDD, ']'),
        '\'' | '"' => (0xDE, '\''),
        _ => return None,
    };
    Some((vk, c != plain))
}

/// Keys that share a code with the numpad and must say they are not it, or
/// with Num Lock on Shift+End moves the caret without selecting.
#[cfg_attr(not(windows), allow(dead_code))]
pub(super) fn extended(vk: u8) -> bool {
    matches!(vk, 0x21..=0x28 | 0x2C..=0x2E | 0x5B..=0x5D | 0x6F | 0x90 | 0xA3 | 0xA5..=0xB7)
}

#[cfg(test)]
#[path = "tests/keys.rs"]
mod tests;
