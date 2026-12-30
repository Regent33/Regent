//! Showing the owner how to do something, one step at a time: Regent marks a
//! step on their screen and says it, and the next one waits here until they
//! have clicked it. Nothing is clicked for them. If they say "next" or
//! anything else, that ends the answer, and with it the wait.

use super::point_answer::Located;
use crate::domain::entities::ToolContext;
use crate::domain::pointing::Rect;
use crate::domain::steps::Followed;
use crate::infra::computer_use::human;
use serde_json::json;
use std::time::Duration;

/// The longest one step is waited for.
const LIMIT: Duration = Duration::from_secs(120);
/// Clicking this near a thing is clicking it: a mark is drawn around it.
const SLACK: i32 = 14;
/// The size of something only its middle is known of.
const UNSIZED: i32 = 60;
/// What a click opens (a menu, a page) needs this long before it is looked at.
const OPENS: Duration = Duration::from_millis(600);

/// `found`, as a step the owner does themselves, marked just now.
pub(super) fn step(found: &Located, target: &str) -> Followed {
    let (w, h) = found.size.unwrap_or((UNSIZED, UNSIZED));
    Followed {
        area: Rect {
            x: found.at.0 - w / 2 - SLACK,
            y: found.at.1 - h / 2 - SLACK,
            width: w + 2 * SLACK,
            height: h + 2 * SLACK,
        },
        name: found.label.clone().unwrap_or_else(|| target.to_owned()),
        shown_ms: human::now_ms(),
    }
}

/// Waits for the owner to do the step before this one, if they are on one.
/// The result to give instead of pointing when they don't.
pub(super) async fn held(ctx: &ToolContext) -> Option<String> {
    let steps = ctx.steps()?;
    let before = steps.followed()?;
    if done(&before).await {
        steps.follow(None);
        return None;
    }
    let not_yet = format!(
        "they haven't clicked {} yet. Ask briefly whether they want help with it, or to go on.",
        before.name
    );
    Some(json!({ "not_done": not_yet }).to_string())
}

/// `false`: they haven't clicked it in time.
async fn done(step: &Followed) -> bool {
    // Only Windows tells where they clicked. Elsewhere every step goes up at
    // once, numbered.
    if !cfg!(any(windows, test)) {
        return true;
    }
    human::start();
    let clicked = tokio::time::timeout(LIMIT, async {
        while !human::click_after(step.shown_ms).is_some_and(|at| holds(&step.area, at)) {
            tokio::time::sleep(Duration::from_millis(40)).await;
        }
        tokio::time::sleep(OPENS).await;
    });
    clicked.await.is_ok()
}

fn holds(area: &Rect, (x, y): (i32, i32)) -> bool {
    (area.x..area.x + area.width).contains(&x) && (area.y..area.y + area.height).contains(&y)
}

#[cfg(test)]
#[path = "tests/follow.rs"]
mod tests;
