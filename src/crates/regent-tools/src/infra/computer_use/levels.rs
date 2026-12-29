//! Sets the volume or the brightness and tells what it is then: read before,
//! and read again after, so what is said is what the computer says.

use crate::domain::levels::{Change, Dial, Level, told};
use async_trait::async_trait;

/// Something with a level: the speakers in use, or one screen.
#[async_trait]
pub(super) trait Device: Send + Sync {
    /// Changes it; the level before and after.
    async fn turn(&self, change: Change) -> Result<(Level, Level), String>;
}

pub(super) async fn turn(dial: Dial, change: Change) -> Result<String, String> {
    match dial {
        Dial::Volume => one(imp::speakers().as_ref(), change).await,
        Dial::Brightness => all(&imp::screens().await, change).await,
    }
}

async fn one(speakers: &dyn Device, change: Change) -> Result<String, String> {
    let (was, now) = speakers.turn(change).await?;
    let wanted = change.of(was);
    // Some sound cards have steps of 2 or 3 %.
    if now.muted != wanted.muted || now.percent.abs_diff(wanted.percent) > 3 {
        return Err(format!(
            "the volume did not change as asked: it is at {} %",
            now.percent
        ));
    }
    Ok(told(Dial::Volume, was, now))
}

/// Every screen that can: which one they mean can't be told.
async fn all(screens: &[Box<dyn Device>], change: Change) -> Result<String, String> {
    let mut done = Vec::new();
    for screen in screens {
        done.extend(screen.turn(change).await.ok());
    }
    let Some((was, now)) = done.first() else {
        return Err(
            "the brightness of this screen can't be changed from the computer; use the buttons on \
             the screen"
                .into(),
        );
    };
    let mut said = told(Dial::Brightness, *was, *now);
    if done.len() < screens.len() {
        said.push_str(&format!(
            " {} of {} screens can't be changed from the computer.",
            screens.len() - done.len(),
            screens.len()
        ));
    }
    Ok(said)
}

#[cfg_attr(windows, path = "levels_windows.rs")]
#[cfg_attr(not(windows), path = "levels_other.rs")]
mod imp;

#[cfg(test)]
#[path = "tests/levels.rs"]
mod tests;
