//! The rules for what a name means are in `domain::windows`; closing and
//! resizing real windows is `tests/computer_use_names.rs`.
use super::*;
use crate::domain::pointing::Rect;

#[tokio::test(start_paused = true)]
async fn waiting_for_a_window_ends_with_it_or_with_the_time() {
    let mut looks = 0;
    let gone = until(Duration::from_secs(1), || {
        looks += 1;
        looks == 3
    });
    assert!(gone.await);
    let began = Instant::now();
    assert!(!until(Duration::from_secs(1), || false).await);
    assert_eq!(began.elapsed().as_secs(), 1);
}

#[test]
fn a_window_that_is_not_listed_is_never_closed_or_resized() {
    let mail = Window {
        id: 7,
        owner: 7,
        program: "mail".into(),
        about: String::new(),
        title: "Inbox".into(),
        rect: Rect {
            x: 0,
            y: 0,
            width: 9,
            height: 9,
        },
        solid: true,
    };
    // Regent's is never in the list (`hidden::shown`).
    let open = [mail];
    assert!(listed(&open, 7).is_ok());
    assert!(listed(&open, 8).is_err());
}

#[tokio::test]
async fn a_window_that_is_gone_is_said_to_be() {
    let why = close(1).await.unwrap_err();
    assert!(why.contains("window"), "{why}");
    assert!(resize(1, true).await.is_err());
}
