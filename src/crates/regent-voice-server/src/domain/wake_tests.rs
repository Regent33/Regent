use super::{Wake, request, wake};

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
        assert_eq!(wake(said, true, false), heard(""), "{said}");
    }
}

#[test]
fn what_follows_in_the_same_breath_is_the_request() {
    assert_eq!(
        wake("Hey Regent, what's on my screen?", true, false),
        heard("what's on my screen?")
    );
    assert_eq!(
        wake("hey region open Notepad", true, false),
        heard("open Notepad")
    );
    assert_eq!(
        wake("A regent, what time is it?", true, false),
        heard("what time is it?")
    );
    assert_eq!(wake("Hey Regent’s, café?", true, false), heard("café?"));
}

#[test]
fn ruth_is_called_only_while_it_is_she_who_speaks() {
    assert_eq!(
        wake("Hey Ruth, open Notepad.", true, true),
        heard("open Notepad.")
    );
    assert_eq!(wake("Okay, hey Ruth.", true, true), heard(""));
    assert_eq!(wake("Hey Ru", false, true), Wake::Maybe);
    assert_eq!(wake("Hey Regent.", true, true), heard(""));
    assert_eq!(wake("Hey Ruth, are you coming?", true, false), Wake::No);
    assert_eq!(wake("Ruth is coming.", true, true), Wake::No);
}

#[test]
fn a_turn_is_the_request_without_the_phrase() {
    for (said, asked) in [
        ("Hey Regent, what time is it?", "what time is it?"),
        ("Hey Regent.", "Hey Regent."),
        ("What is a regent?", "What is a regent?"),
        ("Hey, really?", "Hey, really?"),
    ] {
        assert_eq!(request(said.to_owned()), asked);
    }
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
        assert_eq!(wake(said, true, false), Wake::No, "{said}");
    }
}

#[test]
fn a_piece_that_may_still_become_it_waits() {
    for said in ["", "Hey", "Oh, hey", "Hey re", "Okay, hey reader.", "A"] {
        assert_eq!(wake(said, false, false), Wake::Maybe, "{said}");
        assert_eq!(wake(said, true, false), Wake::No, "{said}");
    }
    for said in ["Hey Reg", "A regent"] {
        assert_eq!(wake(said, false, false), Wake::Maybe, "{said}");
        assert_eq!(wake(said, true, false), heard(""), "{said}");
    }
    assert_eq!(wake("Hey Regent", false, false), heard(""));
    for said in ["What time", "Hey Rachel", "A regent rules", "Regent"] {
        assert_eq!(wake(said, false, false), Wake::No, "{said}");
    }
}
