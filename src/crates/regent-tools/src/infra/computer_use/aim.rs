//! A click or a drag aimed at visible labels, located when it is made.

use super::confirm::{opens_or_shows, pressed_at};
use super::foreground::{self, Front};
use super::{ActOutput, Action, ComputerBackend};
use crate::domain::entities::ToolContext;
use crate::domain::irreversible::Final;
use crate::domain::named::speaks_of;
use crate::domain::pointing::quoted;
use crate::infra::screen::point_at::Eyes;
use crate::infra::screen::{Located, locate_surely, locate_where};
use async_trait::async_trait;
use regent_kernel::RegentError;
use std::sync::OnceLock;

/// Why a `target` click is refused on a backend with its own coordinates.
pub(super) const NEEDS_NATIVE: &str = "a `target` needs the native backend; this backend \
     uses its own coordinates. Take a look and use x/y coordinates from it instead.";

/// What to click or drag: its visible label, its exact text when it has some,
/// and for a drag the label of where to let go.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Aim {
    pub(super) target: String,
    pub(super) name: Option<String>,
    pub(super) to: Option<String>,
    /// The action also says where it was seen.
    pub(super) placed: bool,
}

impl Aim {
    /// What the user is asked to approve: the target in quotes, on one line,
    /// cut at 60 characters. The model wrote it; it names a thing, not a place.
    pub(super) fn label(&self, action: &Action) -> String {
        let quoted = |name: &str| {
            let mut short: String = name.chars().take(60).collect();
            if name.chars().count() > 60 {
                short.push('…');
            }
            format!("{short:?}")
        };
        let target = quoted(&self.target);
        match (action, &self.to) {
            (_, Some(to)) => format!("drag {target} to {}", quoted(to)),
            (Action::Click { kind, .. }, None) => format!("{} {target}", kind.label()),
            (Action::Show { .. }, None) => format!("show {target}"),
            _ => format!("use {target}"),
        }
    }
}

/// A backend that finds the target first, on a fresh look, in the moment of
/// the click: a position read seconds ago may be stale by now.
pub(super) struct Aimed<'a> {
    pub(super) backend: &'a dyn ComputerBackend,
    pub(super) eyes: &'a dyn Eyes,
    pub(super) front: &'a dyn Front,
    pub(super) ctx: &'a ToolContext,
    pub(super) aim: Aim,
    /// Set when the click would press something that can't be undone, and
    /// nobody was asked: then it isn't made. `None`: don't check.
    pub(super) stops_at: Option<&'a OnceLock<Final>>,
    /// Only what can be no other thing, found by this computer alone.
    pub(super) sure: bool,
    /// And with a short look for it.
    pub(super) short: bool,
}

#[async_trait]
impl ComputerBackend for Aimed<'_> {
    async fn act(&self, action: &Action) -> Result<ActOutput, RegentError> {
        let shows = matches!(action, Action::Show { .. });
        let hovers = matches!(action, Action::Click { kind, .. } if kind.times == 0);
        if !shows && !matches!(action, Action::Click { .. } | Action::Drag { .. }) {
            return self.backend.act(action).await;
        }
        // The target is found in the native capture's pixels. A backend with
        // its own coordinate space (CUA, unverified) would click elsewhere on
        // a scaled display, so refuse rather than guess a mapping.
        // `run` refuses this before the approval prompt; kept for any other caller.
        if !self.backend.native_pixels() {
            return Err(RegentError::Tool {
                tool: "computer_use".into(),
                message: NEEDS_NATIVE.into(),
            });
        }
        let Aim {
            target, name, to, ..
        } = &self.aim;
        let first = async {
            match action {
                Action::Click { x, y, .. } if self.aim.placed => self.seen_at((*x, *y)).await,
                _ => self.find(target, name.as_deref()).await,
            }
        };
        let (found, end) = tokio::join!(first, async {
            match to {
                Some(to) => self.find(to, None).await.map(Some),
                None => Ok(None),
            }
        });
        let (found, end) = (found?, end?);
        let (x, y) = found.spot();
        if shows {
            return self.backend.act(&Action::Show { x, y }).await;
        }
        if found.off && !hovers {
            return Err(RegentError::Tool {
                tool: "computer_use".into(),
                message: format!("{target:?} is there but greyed out: it can't be used right now"),
            });
        }
        // The guard in `act_unless_human` ran before this search, which can
        // take seconds and covers the whole screen: ask again, right before
        // the click, and only click inside the window in front.
        let aimed = match (action, end) {
            (Action::Drag { kind, .. }, Some(end)) => Action::Drag {
                from: (x, y),
                to: end.spot(),
                kind: *kind,
            },
            (Action::Click { kind, .. }, None) => Action::Click { x, y, kind: *kind },
            (other, _) => other.clone(),
        };
        if let Some(message) = foreground::refusal(&aimed, self.front.process().as_deref()) {
            return Err(RegentError::Tool {
                tool: "computer_use".into(),
                message,
            });
        }
        if !self.in_front(x, y) {
            return Err(RegentError::Tool {
                tool: "computer_use".into(),
                message: format!(
                    "refusing: {target:?} was found at ({x}, {y}), which is not in the window in \
                     front. Call focus_window on the app you mean, then try again."
                ),
            });
        }
        if let (Some(stop), Action::Click { .. }) = (self.stops_at, &aimed)
            && !matches!(action, Action::Click { kind, .. } if opens_or_shows(kind))
            && let Some(what) = pressed_at(self.front, x, y).await
        {
            let _ = stop.set(what);
            return Err(RegentError::Tool {
                tool: "computer_use".into(),
                message: format!("{target:?}: {}", what.why()),
            });
        }
        let mut out = self.backend.act(&aimed).await?;
        if let Some(steps) = self.ctx.steps() {
            steps.clicked(Some((x, y)));
        }
        out.note = format!(
            "{target:?} at ({x}, {y}) found by {}; {}",
            found.via, out.note
        );
        Ok(out)
    }
}

impl Aimed<'_> {
    async fn find(&self, target: &str, name: Option<&str>) -> Result<Located, RegentError> {
        let name = name.or_else(|| quoted(target));
        let found = match self.sure {
            true => locate_surely(self.eyes, target, name, self.short).await,
            false => {
                let here = |x, y| self.in_front(x, y);
                locate_where(self.eyes, target, name, None, self.ctx, &here).await
            }
        };
        let message = match found {
            Ok(found) => return Ok(found),
            // What is behind the window in front is worth telling.
            Err(_) if !self.sure && !self.eyes.find(name.unwrap_or(target)).await.is_empty() => {
                format!(
                    "refusing: {target:?} is on the screen, but not in the window in front. Call \
                     focus_window on the app you mean, then try again."
                )
            }
            Err(message) => message,
        };
        Err(RegentError::Tool {
            tool: "computer_use".into(),
            message,
        })
    }

    fn in_front(&self, x: i32, y: i32) -> bool {
        self.front.holds_point(x, y) != Some(false)
    }

    /// The model saw the target at `(x, y)` of the picture it was given. When the
    /// thing there is called that, that is it: "Size dropdown next to Dark roast",
    /// one of six called Size, took a second model 2.2 s and came out as another
    /// (2026-12-28). A name that is there only once goes before the place.
    async fn seen_at(&self, (x, y): (i32, i32)) -> Result<Located, RegentError> {
        let Aim { target, name, .. } = &self.aim;
        let called = name.as_deref().unwrap_or(target);
        if !self.in_front(x, y) {
            return self.find(target, name.as_deref()).await;
        }
        if let Some(thing) = self.front.thing_at(x, y).await
            && (speaks_of(target, &thing.name) || speaks_of(called, &thing.name))
        {
            return Ok(Located::seen((x, y), Some(&thing.name)));
        }
        let named = locate_surely(self.eyes, target, name.as_deref(), false).await;
        let named = named.ok().filter(|found| {
            let (x, y) = found.spot();
            self.in_front(x, y)
        });
        Ok(named.unwrap_or_else(|| Located::seen((x, y), None)))
    }
}

#[cfg(test)]
#[path = "tests/aim_drag.rs"]
mod drag_tests;
#[cfg(test)]
#[path = "tests/aim_place.rs"]
mod place_tests;
#[cfg(test)]
#[path = "tests/aim.rs"]
mod tests;
