//! Asked of the real desktop. The rules for what a name means are in
//! `domain::named`; finding things in real windows is `tests/computer_use_names.rs`.
use super::*;

/// Windows' taskbar always has a "Start" button. Needs an interactive
/// desktop, like the capture test.
#[tokio::test]
#[ignore = "needs an interactive Windows desktop"]
async fn the_live_search_finds_the_start_button() {
    let found = find_named("Start").await;
    assert!(
        found.iter().any(|c| c.name.eq_ignore_ascii_case("start")),
        "{found:?}"
    );
}

#[tokio::test]
async fn nothing_is_searched_for_a_target_without_a_name() {
    assert!(find_named("  ").await.is_empty());
    assert_eq!(the_one(" ").await, crate::domain::named::Sight::Nothing);
}
