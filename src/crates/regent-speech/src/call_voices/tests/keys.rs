//! Key slots: which key a call tries, and when it moves on.
use super::*;

#[test]
fn slot_one_is_the_base_name() {
    assert_eq!(slot_var("FISH_API_KEY", 1), "FISH_API_KEY");
    assert_eq!(slot_var("FISH_API_KEY", 3), "FISH_API_KEY_3");
    assert_eq!(parse_slot(" 2 "), Some(2));
    assert_eq!(parse_slot("0"), None);
    assert_eq!(parse_slot("9"), None);
}

#[test]
fn the_chosen_key_goes_first_and_the_rest_follow_when_switching() {
    assert_eq!(try_order(&[1, 2, 3], 2, true), [2, 1, 3]);
    assert_eq!(try_order(&[1, 2, 3], 2, false), [2]);
    // The chosen key was removed: the first one left speaks.
    assert_eq!(try_order(&[1, 3], 2, false), [1]);
    assert_eq!(try_order(&[], 1, true), Vec::<u8>::new());
}

#[test]
fn switching_is_on_unless_turned_off() {
    assert!(switch_on(None));
    assert!(switch_on(Some("on")));
    assert!(switch_on(Some("")));
    assert!(!switch_on(Some(" Off ")));
    assert!(!switch_on(Some("0")));
}

#[test]
fn only_key_trouble_moves_to_the_next_key() {
    for status in [401, 402, 403, 429] {
        assert!(another_key_may_help(status), "{status}");
    }
    for status in [400, 404, 422, 500, 503] {
        assert!(!another_key_may_help(status), "{status}");
    }
}
