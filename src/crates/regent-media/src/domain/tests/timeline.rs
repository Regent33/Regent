use super::*;

#[test]
fn the_samples_span_the_motion_and_include_the_poster() {
    let t = sample_ms(180.0);
    assert_eq!(t.len(), FRACTIONS.len());
    assert_eq!(t[0], 0.0);
    assert!((t[POSTER] - 60_000.0).abs() < 1e-6, "{}", t[POSTER]);
    assert!(t.windows(2).all(|w| w[0] < w[1]), "ascending: {t:?}");
    assert!(*t.last().unwrap() < 180_000.0, "inside the motion");
}

#[test]
fn a_motion_that_stops_early_is_still_from_the_first_unchanged_sample() {
    let t = sample_ms(180.0);
    // The owner's page: the phone frame came in between 0 s and 12.6 s, then nothing.
    let mut same = vec![true; t.len() - 1];
    same[0] = false;
    let from = still_from(&t, &same, 180.0).expect("still for most of it");
    assert!((from - 12_600.0).abs() < 1e-6, "{from}");
    let text = still_warning(from, 180.0);
    assert_eq!(
        text,
        "nothing changes after 12.6 s of duration_s=180: shorten duration_s or animate the rest"
    );
    // Nothing at all moves: still from the first frame.
    assert_eq!(still_from(&t, &vec![true; t.len() - 1], 180.0), Some(0.0));
}

#[test]
fn a_motion_still_for_less_than_half_or_moving_to_the_end_is_not_flagged() {
    let t = sample_ms(10.0);
    // A hold for the last 40 % (the last change lands at 0.61) is a design choice.
    let mut same = vec![true; t.len() - 1];
    same[4] = false;
    assert_eq!(still_from(&t, &same, 10.0), None);
    // Moving between the last two samples: no still stretch to speak of.
    assert_eq!(still_from(&t, &vec![false; t.len() - 1], 10.0), None);
}

#[test]
fn the_one_shot_warning_names_the_fix() {
    let text = one_shot_warning(176_400.0);
    for part in [
        "176.4 s",
        "one-shot",
        "@keyframes",
        "animation-delay",
        "element.animate",
        "Regent.animate",
        "Regent.show",
    ] {
        assert!(text.contains(part), "{part} missing from: {text}");
    }
}
