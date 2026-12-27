use super::{Wake, wake};

fn heard(rest: &str) -> Wake {
    Wake::Heard(rest.to_owned())
}

#[test]
fn the_phrase_and_its_usual_misspellings_open() {
    for said in [
        "Hey Regent",
        "Hey, Regent.",
        "hey region",
        "Hay regent!",
        "Hey reagent.",
        "Hey Reg",
        "HeyRegent",
        "Oh, hey Regent.",
        "Um, okay, hey Regent.",
        "A regent.",
        "A regent,",
        "Uh, regent.",
    ] {
        assert_eq!(wake(said, true), heard(""), "{said}");
    }
}

#[test]
fn what_follows_in_the_same_breath_is_the_request() {
    assert_eq!(
        wake("Hey Regent, what's on my screen?", true),
        heard("what's on my screen?")
    );
    assert_eq!(wake("hey region open Notepad", true), heard("open Notepad"));
    assert_eq!(
        wake("A regent, what time is it?", true),
        heard("what time is it?")
    );
    assert_eq!(wake("Hey Regent’s, café?", true), heard("café?"));
}

#[test]
fn ordinary_sentences_stay_closed() {
    for said in [
        "",
        "Hey.",
        "Regent.",
        "Regent is a program on my computer.",
        "A regent rules in place of a king.",
        "A region of France.",
        "Hey Rachel, are you coming?",
        "Hey, really?",
        "Hey Reg, are you coming?",
        "I told them to say hey Regent.",
        "They were at Regent Street.",
        "The Prince Regent, hey.",
        "So, a regent rules for a king.",
    ] {
        assert_eq!(wake(said, true), Wake::No, "{said}");
    }
}

#[test]
fn a_piece_that_may_still_become_it_waits() {
    for said in ["", "Hey", "Oh, hey", "Hey re", "Okay, hey reader.", "A"] {
        assert_eq!(wake(said, false), Wake::Maybe, "{said}");
        assert_eq!(wake(said, true), Wake::No, "{said}");
    }
    for said in ["Hey Reg", "A regent"] {
        assert_eq!(wake(said, false), Wake::Maybe, "{said}");
        assert_eq!(wake(said, true), heard(""), "{said}");
    }
    assert_eq!(wake("Hey Regent", false), heard(""));
    for said in ["What time", "Hey Rachel", "A regent rules", "Regent"] {
        assert_eq!(wake(said, false), Wake::No, "{said}");
    }
}
