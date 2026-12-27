//! Regent's own voice heard back while a card waits, or just after it is
//! answered (A7 round 2). Split from `spoken_answer_tests.rs` (file-size rule).
use super::*;

/// A real permission prompt (regent-deacon `approval_question`).
const KEYS: &str = "Regent wants to use computer use: press ctrl+shift+tab. Allow it?";
/// What Regent said before asking: his reply sentence, then a filler.
const SAID: &str = "Sure, doing it now. Okay, hold on.";

fn card_up() -> PendingCards {
    let cards = PendingCards::default();
    cards.put(
        "anywhere",
        &json!({"id": "approve-1", "questions": [
            {"id": "allow", "kind": "confirm", "prompt": KEYS}]}),
        SAID,
    );
    cards
}

fn yes() -> Value {
    json!(["allow", {"kind": "confirmed", "yes": true}])
}

#[test]
fn a_misheard_echo_of_the_prompt_waits_and_never_approves() {
    let cards = card_up();
    // "ctrl+shift+tab" heard as words: "allow" decides it, and Regent said it.
    assert_eq!(
        cards.answer("anywhere", "control shift tab. Allow it?"),
        Heard::Waits
    );
    let answer = cards.answer("anywhere", "yes");
    assert_eq!(
        answer,
        Heard::Answer(json!({"questionnaire_id": "approve-1",
        "answers": [yes()], "cancelled": false}))
    );
}

#[test]
fn regents_own_reply_heard_back_never_approves() {
    let cards = card_up();
    assert_eq!(cards.answer("anywhere", "Sure, doing it now."), Heard::Echo);
}

#[test]
fn a_filler_heard_back_never_approves() {
    let cards = card_up();
    assert_eq!(cards.answer("anywhere", "Okay, hold on."), Heard::Echo);
}

/// More than six words, one of them misheard: still Regent, so no new turn
/// and no `turn.interrupt` (the A7 loop).
#[test]
fn the_whole_prompt_misheard_is_echo_not_a_new_turn() {
    let cards = card_up();
    let misheard = "Reagent wants to use computer use: press ctrl+shift+tab. Allow it?";
    assert_eq!(cards.answer("anywhere", misheard), Heard::Echo);
}

/// The word that decides it must be the owner's: Regent said "sure".
#[test]
fn a_yes_word_regent_just_said_does_not_decide() {
    let cards = card_up();
    assert_eq!(cards.answer("anywhere", "sure thing man"), Heard::Waits);
}

#[test]
fn the_owners_plain_yes_approves() {
    let cards = card_up();
    let Heard::Answer(answer) = cards.answer("anywhere", "yes") else {
        panic!("the owner's yes must approve");
    };
    assert_eq!(answer["answers"][0], yes());
}

/// Answered while the prompt still plays: the rest of it, heard after,
/// starts nothing. Ten seconds on, the card's words are no longer held.
#[test]
fn the_prompt_heard_after_its_answer_starts_nothing() {
    let cards = card_up();
    assert!(matches!(cards.answer("anywhere", "yes"), Heard::Answer(_)));
    assert_eq!(cards.answer("anywhere", "Allow it?"), Heard::Echo);
    let later = Instant::now() + Duration::from_secs(10);
    assert_eq!(
        cards.judge("anywhere", "Allow it?", true, later),
        Heard::NewTurn
    );
}

/// After a card about something else, the owner's own words are a request.
#[test]
fn a_real_request_after_a_card_is_a_new_turn() {
    let cards = card_up();
    assert!(matches!(cards.answer("anywhere", "yes"), Heard::Answer(_)));
    assert_eq!(
        cards.answer("anywhere", "pull up the other window please"),
        Heard::NewTurn
    );
}

/// A7 N2: the echo tail never outlives the turn. Once the card's turn has
/// ended, the owner's request built from its words is a request.
#[test]
fn a_request_after_the_cards_turn_ends_is_a_new_turn() {
    let cards = Arc::new(card_up());
    drop(cards.guard("anywhere")); // the turn that asked it ended
    assert_eq!(cards.answer("anywhere", "press it again"), Heard::NewTurn);
}

/// A7 N4: the owner's yes again right after the card took one (or ASR
/// splitting one reply in two) must not cut off the action it approved. A
/// "no" or "stop" still starts a turn, so it can stop that action.
#[test]
fn a_second_yes_right_after_the_answer_starts_nothing() {
    let cards = card_up();
    assert!(matches!(cards.answer("anywhere", "yes"), Heard::Answer(_)));
    assert_eq!(cards.answer("anywhere", "Yes."), Heard::Echo);
    assert_eq!(cards.answer("anywhere", "stop"), Heard::NewTurn);
    // Tapped, it was answered too.
    let cards = card_up();
    cards.clear("anywhere");
    assert_eq!(cards.answer("anywhere", "yes"), Heard::Echo);
    // A card that timed out was never answered: a late yes is a new turn.
    let cards = card_up();
    let late = Instant::now() + CARD_LIFE;
    assert_eq!(cards.judge("anywhere", "yes", true, late), Heard::NewTurn);
}

/// A7 N1: another form of Regent's own deciding word, heard back ("Allow
/// it" run together into "allowed it"), is still his word and decides
/// nothing. The owner's own "yes" still approves.
#[test]
fn a_form_of_regents_own_yes_word_waits() {
    for (prompt, heard) in [
        (KEYS, "Allowed it?"),
        ("Regent wants to use terminal: ls. Okay?", "OK."),
        (
            "Regent wants you to approve the payment. Allow it?",
            "Approved",
        ),
    ] {
        let cards = PendingCards::default();
        cards.put(
            "anywhere",
            &json!({"id": "approve-1", "questions": [
                {"id": "allow", "kind": "confirm", "prompt": prompt}]}),
            "",
        );
        assert_eq!(cards.answer("anywhere", heard), Heard::Waits, "{heard}");
        let owner = cards.answer("anywhere", "yes");
        assert!(matches!(owner, Heard::Answer(_)), "{prompt}: {owner:?}");
    }
}
