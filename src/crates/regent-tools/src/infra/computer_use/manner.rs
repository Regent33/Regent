//! How Regent acts on the screen: for real or as practice, and how fast its
//! own cursor flies. The owner's settings (`tools.practice`,
//! `tools.pointer_speed`), for open sessions too.

use super::contract::{ActOutput, Action, ComputerBackend};
use super::{hand, native};
use async_trait::async_trait;
use regent_kernel::RegentError;
use serde::{Deserialize, Serialize};
use std::sync::atomic::{AtomicBool, AtomicU8, Ordering};
use std::time::Duration;

/// How fast Regent's cursor flies to where it points or clicks. The numbers
/// are shared with the App's `hand.rs`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
#[repr(u8)]
pub enum PointerSpeed {
    #[default]
    Normal = 0,
    Slow = 1,
    Fast = 2,
}

static PRACTICE: AtomicBool = AtomicBool::new(false);
static SPEED: AtomicU8 = AtomicU8::new(PointerSpeed::Normal as u8);

/// Act this way from now on.
pub fn behave(practice: bool, speed: PointerSpeed) {
    PRACTICE.store(practice, Ordering::Relaxed);
    SPEED.store(speed as u8, Ordering::Relaxed);
}

/// Whether Regent only shows what it would do on the screen.
pub(crate) fn practice() -> bool {
    PRACTICE.load(Ordering::Relaxed)
}

pub(crate) fn pointer_speed() -> PointerSpeed {
    match SPEED.load(Ordering::Relaxed) {
        1 => PointerSpeed::Slow,
        2 => PointerSpeed::Fast,
        _ => PointerSpeed::Normal,
    }
}

/// What the model is told of an action that was only shown.
pub(super) const SHOWN: &str = "Practice mode is on: they saw your cursor do this and nothing \
     was touched, so the screen has not changed. Go on to the next step without checking, then \
     say what you would have done. Only they can turn practice off (Settings, Safety).";

/// The next step waits this long, so that each can be followed.
const FOLLOW: Duration = Duration::from_millis(600);

/// Stands in for the computer: Regent's cursor goes there and presses, and
/// nothing gets the click or the key.
pub(super) struct Rehearsal;

#[async_trait]
impl ComputerBackend for Rehearsal {
    async fn act(&self, action: &Action) -> Result<ActOutput, RegentError> {
        let flight = hand::show(action, native::middle(native::front()));
        tokio::time::sleep(flight + FOLLOW).await;
        Ok(ActOutput {
            note: format!("shown, not done: {}", action.label()),
            image_path: None,
        })
    }
}
