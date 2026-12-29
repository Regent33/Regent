//! A target that comes with the place where the model saw it.

use super::tests::ctx;
use super::*;
use crate::domain::named::{Kind, Named};
use crate::domain::pointing::Rect;
use crate::domain::reading::Word;
use crate::infra::computer_use::ClickKind;
use crate::infra::computer_use::fakes::{FakeEyes, RecBackend, next_button};
use crate::infra::computer_use::foreground::Thing;
use crate::infra::computer_use::rig::Desk;

/// Six dropdowns are called Size: the one next to Dark roast is the one at the
/// place it was seen, and nobody else is asked (2026-12-28).
#[tokio::test]
async fn a_name_and_a_place_that_fit_each_other_are_certain() {
    let desk = Desk::default();
    *desk.thing.lock().unwrap() = Some(Thing {
        name: "Size".into(),
        pressed: true,
    });
    let elsewhere = FakeEyes {
        grounds: Ok("[POINT:800,500:Size]".into()),
        ..FakeEyes::new()
    };
    let click = async |eyes: &FakeEyes, target: &str| {
        let (backend, ctx) = (RecBackend::default(), ctx());
        let aimed = Aimed {
            backend: &backend,
            eyes,
            front: &desk,
            ctx: &ctx,
            aim: Aim {
                target: target.into(),
                name: None,
                to: None,
                placed: true,
            },
            stops_at: None,
            sure: false,
            short: false,
        };
        let (x, y, kind) = (700, 290, ClickKind::LEFT);
        aimed.act(&Action::Click { x, y, kind }).await.unwrap();
        match backend.last.lock().unwrap().take() {
            Some(Action::Click { x, y, .. }) => (x, y),
            other => panic!("{other:?}"),
        }
    };
    assert_eq!(
        click(&elsewhere, "Size dropdown next to Dark roast").await,
        (700, 290)
    );
    // Something else is there by now: the name goes before the place.
    let named = FakeEyes {
        one: Some(Named {
            name: "Next".into(),
            rect: next_button()[0].rect,
            kind: Kind::Control,
            enabled: true,
        }),
        ..FakeEyes::new()
    };
    assert_eq!(click(&named, "Next").await, (2000, 900));
    // Nothing is called that: it is what was seen there.
    assert_eq!(click(&elsewhere, "the blue arrow").await, (700, 290));
}

/// The field To was sought while a notification was in front. Its text had a
/// "to" in it, that was clicked, and Windows Security opened (2026-12-28).
#[tokio::test]
async fn a_word_in_a_text_is_not_the_field_of_that_name() {
    let word = |text: &str, x| Word {
        text: text.into(),
        rect: Rect {
            x,
            y: 10,
            width: 30,
            height: 12,
        },
        line: 0,
        front: true,
    };
    let eyes = FakeEyes {
        words: vec![word("to", 400)],
        grounds: Err("no vision".into()),
        ..FakeEyes::new()
    };
    let (backend, ctx) = (RecBackend::default(), ctx());
    let aimed = Aimed {
        backend: &backend,
        eyes: &eyes,
        front: &Desk::default(),
        ctx: &ctx,
        aim: Aim {
            target: "To".into(),
            name: None,
            to: None,
            placed: false,
        },
        stops_at: None,
        sure: false,
        short: false,
    };
    let (x, y, kind) = (0, 0, ClickKind::LEFT);
    assert!(aimed.act(&Action::Click { x, y, kind }).await.is_err());
    assert!(backend.all.lock().unwrap().is_empty(), "nothing is clicked");
}
