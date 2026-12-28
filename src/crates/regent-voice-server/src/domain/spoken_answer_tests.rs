//! Spoken (or typed) answers to a waiting card.
use super::*;

/// The answer `heard` gives, or a panic naming what it was instead.
fn taken(heard: Heard) -> Value {
    match heard {
        Heard::Answer(answer) => answer,
        other => panic!("not an answer: {other:?}"),
    }
}

#[test]
fn an_answer_can_repeat_words_from_an_open_question() {
    let cards = PendingCards::default();
    cards.put(
        "butler",
        &json!({"id": "q", "questions": [
        {"id": "answer", "prompt": "Should I use the Archive folder?", "kind": "text"}]}),
        "",
    );
    let answer = taken(cards.answer("butler", "Archive"));
    assert_eq!(
        answer["answers"][0][1],
        json!({"kind": "text", "text": "Archive"})
    );
}

#[test]
fn speaking_an_option_number_returns_its_id() {
    let cards = PendingCards::default();
    cards.put("butler", &json!({"id": "q", "questions": [{"id": "pick", "prompt": "Choose a folder",
        "kind": "single_select", "options": [{"id": "first", "label": "Alpha"}, {"id": "second", "label": "Beta"}]}]}), "");
    let answer = taken(cards.answer("butler", "2"));
    assert_eq!(
        answer["answers"][0][1],
        json!({"kind": "selected", "option_ids": ["second"]})
    );
}

#[test]
fn a_plain_yes_or_no_answers() {
    for said in ["Yes.", "yeah go ahead", "Okay, do it", "Sige", "allow it"] {
        assert_eq!(yes_or_no(said), Some(true), "{said}");
    }
    for said in [
        "No.",
        "Nope",
        "don't do it",
        "Cancel that",
        "not now",
        "Huwag",
    ] {
        assert_eq!(yes_or_no(said), Some(false), "{said}");
    }
}

/// A7 I3: these said no and were left waiting on the card.
#[test]
fn forget_it_abort_and_skip_it_say_no() {
    for said in ["Forget it.", "abort", "Skip it", "don't do it"] {
        assert_eq!(yes_or_no(said), Some(false), "{said}");
    }
}

#[test]
fn a_mixed_or_long_reply_is_left_to_be_a_new_turn() {
    assert_eq!(yes_or_no("no, yes, allow it"), None);
    assert_eq!(yes_or_no("what does that command do"), None);
    assert_eq!(
        yes_or_no("yes but first open my email and read the newest one"),
        None
    );
    assert_eq!(yes_or_no(""), None);
    // A word that merely contains "no" is not a no.
    assert_eq!(yes_or_no("nothing"), None);
}

/// Owner, 2026-10-21: the pop-up said "say your answer", and saying it
/// started a new turn that dropped the question.
#[test]
fn any_other_card_takes_the_words_as_said() {
    let cards = PendingCards::default();
    let open = json!({"id": "ask-1", "questions": [
        {"id": "answer", "prompt": "Which folder should I use?", "kind": "text"}]});
    cards.put("anywhere", &open, "");
    assert_eq!(
        cards.answer("anywhere", "Which folder should I use?"),
        Heard::Echo,
        "Regent's own words"
    );
    let answer = taken(cards.answer("anywhere", " The Archive one. "));
    assert_eq!(
        answer["answers"][0],
        json!(["answer", {"kind": "text", "text": "The Archive one."}])
    );
    assert_eq!(
        cards.answer("anywhere", "again"),
        Heard::NewTurn,
        "answered once"
    );
}

#[test]
fn a_yes_or_no_card_waits_for_a_yes_or_no_and_is_answered_once() {
    let cards = PendingCards::default();
    let confirm = json!({"id": "approve-1", "questions": [
        {"id": "allow", "prompt": "Regent wants to…", "kind": "confirm"}]});
    cards.put("butler", &confirm, "");
    assert_eq!(
        cards.answer("anywhere", "yes"),
        Heard::NewTurn,
        "another caller's card"
    );
    assert_eq!(cards.answer("butler", "tell me more first"), Heard::Waits);
    let answer = taken(cards.answer("butler", "yes please"));
    assert_eq!(answer["questionnaire_id"], "approve-1");
    assert_eq!(
        answer["answers"][0],
        json!(["allow", {"kind": "confirmed", "yes": true}])
    );
    // Answered once: a second "yes" right after answers nothing, and (A7 N4)
    // starts no turn that would cut the approved action off.
    assert_eq!(cards.answer("butler", "yes"), Heard::Echo, "answered once");
    let later = Instant::now() + Duration::from_secs(10);
    assert_eq!(cards.judge("butler", "yes", true, later), Heard::NewTurn);
}

#[test]
fn regent_heard_asking_never_answers_his_own_card() {
    let cards = PendingCards::default();
    let card = json!({"id": "approve-2", "questions": [{"id": "allow", "kind": "confirm",
        "prompt": "Regent wants to use terminal: echo yes. Allow it?"}]});
    cards.put("butler", &card, "");
    // The tail of the spoken prompt, back through the mic.
    assert_eq!(cards.answer("butler", "Allow it?"), Heard::Echo);
    assert_eq!(cards.answer("butler", "echo yes"), Heard::Echo);
    // A7 round 2: the word that decides it must be the owner's, and Regent
    // just said "yes" in the prompt. The owner's own "yeah please" answers.
    assert_eq!(cards.answer("butler", "yes please"), Heard::Waits);
    let answer = taken(cards.answer("butler", "yeah please"));
    assert_eq!(answer["answers"][0][1]["yes"], true);
}

#[test]
fn punctuation_only_text_is_still_an_answer() {
    let cards = PendingCards::default();
    cards.put(
        "typed",
        &json!({"id":"q", "questions":[{"id":"a", "prompt":"Which operator?", "kind":"text"}]}),
        "",
    );
    let answer = taken(cards.answer("typed", "++"));
    assert_eq!(answer["answers"][0][1], json!({"kind":"text", "text":"++"}));
}

/// A7: a long request during a card is a new turn; a short reply that is
/// neither yes nor no leaves the card waiting.
#[test]
fn only_a_long_request_takes_over_a_yes_or_no_card() {
    let cards = PendingCards::default();
    cards.put(
        "butler",
        &json!({"id": "approve-3", "questions": [
        {"id": "allow", "prompt": "Regent wants to press shift+n. Allow it?", "kind": "confirm"}]}),
        "",
    );
    assert_eq!(cards.answer("butler", "hmm wait what"), Heard::Waits);
    assert_eq!(cards.answer("butler", "no, yes, allow it"), Heard::Waits);
    let request = "skip this one and play the next album instead please";
    assert_eq!(cards.answer("butler", request), Heard::NewTurn);
    assert_eq!(
        taken(cards.answer("butler", "go ahead"))["answers"][0][1]["yes"],
        true
    );
}

/// The deacon drops an unanswered card after `CARD_LIFE`; after that, words
/// are a new turn, never held for a card that is gone.
#[test]
fn a_card_past_its_life_no_longer_waits() {
    let cards = PendingCards::default();
    cards.put(
        "butler",
        &json!({"id": "approve-4", "questions": [
        {"id": "allow", "prompt": "Allow it?", "kind": "confirm"}]}),
        "",
    );
    let later = Instant::now() + CARD_LIFE;
    assert_eq!(cards.judge("butler", "hmm", true, later), Heard::NewTurn);
    assert_eq!(
        cards.answer("butler", "yes"),
        Heard::NewTurn,
        "and forgotten"
    );
}
