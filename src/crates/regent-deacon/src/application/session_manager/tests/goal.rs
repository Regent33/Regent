use super::{Verdict, verdict};

#[test]
fn the_check_is_read_by_its_first_words() {
    let not_met = |why: &str| Verdict::NotMet(why.to_owned());
    assert_eq!(
        verdict("MET: all 12 pass"),
        Verdict::Met("all 12 pass".into())
    );
    assert_eq!(verdict("**NOT MET**: two fail"), not_met("two fail"));
    assert_eq!(verdict("\n not met - two fail\nmore"), not_met("two fail"));
    assert_eq!(
        verdict("STUCK: needs your login"),
        Verdict::Stuck("needs your login".into())
    );
}

/// An answer nobody can read must end the work, never repeat it for money.
#[test]
fn an_unclear_check_stops() {
    for answer in ["", "I think it is fine", "é", "NO"] {
        assert!(matches!(verdict(answer), Verdict::Stuck(_)), "{answer}");
    }
}
