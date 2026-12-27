use super::*;

fn keys(combo: &str) -> (Vec<u8>, u8) {
    parse(combo).unwrap_or_else(|e| panic!("{combo}: {e}"))
}

#[test]
fn a_shortcut_is_what_to_hold_and_the_key_to_tap() {
    assert_eq!(keys("ctrl+s"), (vec![0x11], 0x53));
    assert_eq!(keys(" Ctrl + Shift + T "), (vec![0x11, 0x10], 0x54));
    assert_eq!(keys("alt+f4"), (vec![0x12], 0x73));
    assert_eq!(keys("shift+end"), (vec![0x10], 0x23));
    assert_eq!(keys("ctrl+alt+win+delete"), (vec![0x11, 0x12, WIN], 0x2E));
    for alias in ["win+r", "super+r", "meta+r", "cmd+r"] {
        assert_eq!(keys(alias), (vec![WIN], 0x52), "{alias}");
    }
}

#[test]
fn single_keys_by_the_names_models_use() {
    for (name, vk) in [
        ("enter", 0x0D),
        ("esc", 0x1B),
        ("space", 0x20),
        ("pgup", 0x21),
        ("ins", 0x2D),
        ("prtsc", 0x2C),
        ("pause", 0x13),
        ("a", 0x41),
        ("0", 0x30),
        ("f1", 0x70),
        ("f24", 0x87),
        ("volumeup", 0xAF),
        ("playpause", 0xB3),
        ("browserback", 0xA6),
    ] {
        assert_eq!(keys(name), (vec![], vk), "{name}");
    }
}

/// These four sit on the same code on every layout.
#[test]
fn punctuation_works_and_takes_shift_when_it_needs_it() {
    assert_eq!(keys("win+."), (vec![WIN], 0xBE));
    assert_eq!(keys("ctrl+,"), (vec![0x11], 0xBC));
    assert_eq!(keys("ctrl+-"), (vec![0x11], 0xBD));
    assert_eq!(us_key('?'), Some((0xBF, true)));
    assert_eq!(us_key('/'), Some((0xBF, false)));
    // The last plus is the key: zoom in.
    assert_eq!(keys("ctrl++").1, 0xBB);
    assert_eq!(keys("+").1, 0xBB);
}

#[test]
fn a_wrong_name_is_a_loud_error_never_a_wrong_key() {
    for wrong in [
        "",
        "wat",
        "f0",
        "f25",
        "ctrl+k+s",
        "w+ctrl",
        "a+b+c+d+e+f+g",
        "num12",
        "hello world",
    ] {
        assert!(parse(wrong).is_err(), "{wrong}");
    }
}

#[test]
fn plain_keys_go_together_and_one_that_modifies_can_go_alone() {
    assert_eq!(keys("w+space"), (vec![0x57], 0x20));
    assert_eq!(keys("shift+w+a"), (vec![SHIFT, 0x57], 0x41));
    assert_eq!(keys("shift"), (vec![], SHIFT));
    assert_eq!(keys("win"), (vec![], WIN));
    assert_eq!(keys("num7"), (vec![], 0x67));
    assert_eq!(keys("rctrl+right"), (vec![0xA3], 0x27));
    assert_eq!(keys("w+w"), (vec![], 0x57), "once each");
}

#[test]
fn a_shortcut_that_closes_is_known_by_its_keys() {
    for combo in [
        "ctrl+w",
        "rctrl+w",
        "ctrl+shift+w",
        "lalt+f4",
        "shift+alt+f4",
    ] {
        assert!(closes(combo), "{combo}");
    }
    for combo in ["w", "shift+w", "ctrl+s", "f4", "alt+tab", "ctrl+alt+w"] {
        assert!(!closes(combo), "{combo}");
    }
}

#[test]
fn keys_shared_with_the_numpad_say_so() {
    // End, arrows, Delete, Windows, media; not letters, Shift or Enter.
    assert!(
        [0x23, 0x25, 0x28, 0x2E, WIN, 0xAF]
            .into_iter()
            .all(extended)
    );
    assert!(extended(0xA3) && extended(0xA5), "the right Ctrl and Alt");
    assert!(![0x41, SHIFT, 0x0D, 0x70].into_iter().any(extended));
}
