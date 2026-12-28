//! Unit tests for `capture_guard` (repo convention: tests/ folder via #[path]).
use super::*;

#[test]
fn the_first_capture_hides_and_the_last_one_done_shows() {
    let (n, change) = step(0, Signal::Hide);
    assert_eq!((n, change), (1, Some(true)));
    // A second capture while the first runs: still hidden, nothing to do.
    let (n, change) = step(n, Signal::Hide);
    assert_eq!((n, change), (2, None));
    // The first is done; the second still captures: stay hidden.
    let (n, change) = step(n, Signal::Show);
    assert_eq!((n, change), (1, None));
    let (n, change) = step(n, Signal::Show);
    assert_eq!((n, change), (0, Some(false)), "in a recording again");
}

#[test]
fn a_capture_that_never_says_done_lets_it_show_again() {
    assert_eq!(step(3, Signal::Stuck), (0, Some(false)));
    assert_eq!(
        step(0, Signal::Show),
        (0, None),
        "a stray done changes nothing"
    );
}

#[test]
fn the_names_match_the_deacons() {
    // regent-tools' screen::popups opens these; keep the two in step.
    assert_eq!(HIDE, "Local\\RegentPopupsHide");
    assert_eq!(SHOW, "Local\\RegentPopupsShow");
    assert_eq!(HIDDEN, "Local\\RegentPopupsHidden");
}
