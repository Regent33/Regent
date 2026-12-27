//! Unit tests for `hold` (repo convention: tests/ folder via #[path]).
use super::*;
use std::time::{Duration, Instant};

const T: u32 = 0x54; // the T in Ctrl+Alt+T
const RIGHT_ALT: u32 = 0xA5; // what AltGr sends, with a left Ctrl

fn ms(start: Instant, n: u64) -> Instant {
    start + Duration::from_millis(n)
}

#[test]
fn holding_the_chord_listens_and_letting_go_sends() {
    let (mut hold, t0) = (Hold::default(), Instant::now());
    assert_eq!(hold.key(LEFT_CTRL, true, t0), None);
    // The microphone opens at once: waiting to be sure cost a fast speaker
    // the first words (2026-12-26).
    assert_eq!(hold.key(LEFT_ALT, true, ms(t0, 20)), Some(Cue::Ready));
    assert_eq!(hold.key(LEFT_ALT, true, ms(t0, 50)), None, "a key repeats");
    assert_eq!(hold.tick(ms(t0, 200)), None, "not held long enough yet");
    assert_eq!(hold.tick(ms(t0, 300)), Some(Cue::Listen));
    assert_eq!(hold.tick(ms(t0, 400)), None, "listening once");
    assert_eq!(hold.key(LEFT_ALT, false, ms(t0, 2000)), Some(Cue::Send));
    assert_eq!(hold.key(LEFT_CTRL, false, ms(t0, 2010)), None);
}

#[test]
fn a_ctrl_alt_shortcut_never_listens() {
    let (mut hold, t0) = (Hold::default(), Instant::now());
    hold.key(LEFT_CTRL, true, t0);
    hold.key(LEFT_ALT, true, ms(t0, 10));
    assert_eq!(hold.key(T, true, ms(t0, 60)), Some(Cue::Unready));
    assert_eq!(hold.key(T, false, ms(t0, 120)), None);
    assert_eq!(
        hold.tick(ms(t0, 400)),
        None,
        "Ctrl+Alt+T is the app's, not ours"
    );
    assert_eq!(hold.key(LEFT_ALT, false, ms(t0, 500)), None);
}

#[test]
fn another_key_while_listening_cancels_and_the_chord_must_be_released() {
    let (mut hold, t0) = (Hold::default(), Instant::now());
    hold.key(LEFT_CTRL, true, t0);
    hold.key(LEFT_ALT, true, t0);
    assert_eq!(hold.tick(ms(t0, 260)), Some(Cue::Listen));
    assert_eq!(hold.key(T, true, ms(t0, 900)), Some(Cue::Cancel));
    assert_eq!(
        hold.tick(ms(t0, 2000)),
        None,
        "no second listen without letting go"
    );
    hold.key(LEFT_CTRL, false, ms(t0, 2100));
    hold.key(LEFT_ALT, false, ms(t0, 2100));
    hold.key(LEFT_CTRL, true, ms(t0, 3000));
    hold.key(LEFT_ALT, true, ms(t0, 3000));
    assert_eq!(
        hold.tick(ms(t0, 3300)),
        Some(Cue::Listen),
        "a fresh hold works again"
    );
}

#[test]
fn altgr_is_not_the_chord() {
    let (mut hold, t0) = (Hold::default(), Instant::now());
    hold.key(LEFT_CTRL, true, t0);
    hold.key(RIGHT_ALT, true, t0);
    assert_eq!(hold.tick(ms(t0, 500)), None);
}

#[test]
fn a_chord_with_shift_is_someone_elses() {
    // Ctrl+Alt+Shift+Esc is the computer-use emergency stop.
    let (mut hold, t0) = (Hold::default(), Instant::now());
    hold.key(0xA0, true, t0); // left Shift
    hold.key(LEFT_CTRL, true, t0);
    hold.key(LEFT_ALT, true, t0);
    assert_eq!(hold.tick(ms(t0, 500)), None);
}

#[test]
fn escape_dismisses_regent_but_cancels_a_hold() {
    let (mut hold, t0) = (Hold::default(), Instant::now());
    assert_eq!(hold.key(ESCAPE, true, t0), Some(Cue::Dismiss));
    assert_eq!(hold.key(ESCAPE, false, t0), None);
    hold.key(LEFT_CTRL, true, t0);
    hold.key(LEFT_ALT, true, t0);
    assert_eq!(hold.tick(ms(t0, 300)), Some(Cue::Listen));
    assert_eq!(hold.key(ESCAPE, true, ms(t0, 400)), Some(Cue::Cancel));
}

// W1 step 3: Ctrl + Alt + Space opens the pill for typing, before or after
// listening began; letting go then sends nothing.
#[test]
fn ctrl_alt_space_types_instead_and_the_release_sends_nothing() {
    let (mut hold, t0) = (Hold::default(), Instant::now());
    hold.key(LEFT_CTRL, true, t0);
    hold.key(LEFT_ALT, true, ms(t0, 10));
    assert_eq!(hold.key(SPACE, true, ms(t0, 60)), Some(Cue::Type));
    assert_eq!(
        hold.tick(ms(t0, 400)),
        None,
        "no listening after typing began"
    );
    assert_eq!(hold.key(LEFT_ALT, false, ms(t0, 500)), None);
    assert_eq!(hold.key(LEFT_CTRL, false, ms(t0, 510)), None);

    let (mut hold, t0) = (Hold::default(), Instant::now());
    hold.key(LEFT_CTRL, true, t0);
    hold.key(LEFT_ALT, true, ms(t0, 10));
    assert_eq!(hold.tick(ms(t0, 300)), Some(Cue::Listen));
    assert_eq!(
        hold.key(SPACE, true, ms(t0, 900)),
        Some(Cue::Type),
        "switch to typing"
    );
    assert_eq!(
        hold.key(LEFT_ALT, false, ms(t0, 1000)),
        None,
        "nothing to send"
    );
}

#[test]
fn space_with_another_key_or_modifier_is_someone_elses_shortcut() {
    let (mut hold, t0) = (Hold::default(), Instant::now());
    hold.key(LEFT_CTRL, true, t0);
    hold.key(LEFT_ALT, true, ms(t0, 10));
    hold.key(0xA0, true, ms(t0, 20)); // left Shift
    assert_ne!(hold.key(SPACE, true, ms(t0, 60)), Some(Cue::Type));
    let (mut hold, t0) = (Hold::default(), Instant::now());
    hold.key(LEFT_CTRL, true, t0);
    assert_ne!(
        hold.key(SPACE, true, ms(t0, 60)),
        Some(Cue::Type),
        "Ctrl+Space alone"
    );
}

#[test]
fn a_tap_opens_the_microphone_and_closes_it_again() {
    let (mut hold, t0) = (Hold::default(), Instant::now());
    hold.key(LEFT_ALT, true, t0);
    assert_eq!(hold.key(LEFT_CTRL, true, ms(t0, 10)), Some(Cue::Ready));
    assert_eq!(hold.key(LEFT_CTRL, false, ms(t0, 90)), Some(Cue::Unready));
    assert_eq!(hold.tick(ms(t0, 400)), None);
}
