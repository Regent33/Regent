//! The other clicks and a drag, aimed by name.
use super::*;
use crate::domain::contracts::AllowAll;
use crate::infra::computer_use::ClickKind;
use crate::infra::computer_use::fakes::{FakeEyes, RecBackend, next_button};
use crate::infra::computer_use::rig::CALM;
use std::sync::Arc;

#[tokio::test]
async fn a_right_click_stays_one_and_a_drag_finds_both_ends() {
    let (eyes, backend, ctx) = (
        FakeEyes {
            found: next_button(),
            ..FakeEyes::new()
        },
        RecBackend::default(),
        ToolContext::new(std::env::temp_dir(), Arc::new(AllowAll)),
    );
    let kind = ClickKind::RIGHT;
    let go = async |action: Action, to: Option<&str>| {
        let aim = Aim {
            target: "Next".into(),
            name: None,
            to: to.map(str::to_owned),
            placed: false,
        };
        let label = aim.label(&action);
        let aimed = Aimed {
            backend: &backend,
            eyes: &eyes,
            front: &CALM,
            ctx: &ctx,
            aim,
            stops_at: None,
            sure: false,
            short: false,
        };
        aimed.act(&action).await.unwrap();
        (label, backend.last.lock().unwrap().clone().unwrap())
    };
    assert_eq!(
        go(Action::Click { x: 0, y: 0, kind }, None).await,
        (
            "right-click \"Next\"".into(),
            Action::Click {
                x: 2000,
                y: 900,
                kind
            }
        )
    );
    let (from, to) = ((0, 0), (0, 0));
    assert_eq!(
        go(
            Action::Drag {
                from,
                to,
                kind: ClickKind::LEFT
            },
            Some("Next")
        )
        .await,
        (
            "drag \"Next\" to \"Next\"".into(),
            Action::Drag {
                from: (2000, 900),
                to: (2000, 900),
                kind: ClickKind::LEFT,
            }
        )
    );
}
