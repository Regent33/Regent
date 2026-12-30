//! Unit tests for `look` (file-size rule; #[path]).
use super::{Look, look_question};

#[test]
fn the_question_places_the_pointer_as_a_share_of_the_screen() {
    let look = Look {
        x: 1280.0,
        y: 240.0,
        width: 1707.0,
        height: 1067.0,
    };
    let q = look_question(&look);
    assert!(q.contains("75% across and 22% down"), "{q}");
    assert!(q.contains("exact visible text"));
    // A zero-sized overlay never divides by zero.
    let none = Look {
        x: 5.0,
        y: 5.0,
        width: 0.0,
        height: 0.0,
    };
    assert!(look_question(&none).contains("50% across and 50% down"));
}
