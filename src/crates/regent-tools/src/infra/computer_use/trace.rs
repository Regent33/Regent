//! A drag along a path, as mouse events.

use super::contract::ClickKind;
use super::plan::{Event, held};
use crate::domain::strokes::Stroke;

/// One batch for each moment: the button goes down at the start of a stroke
/// and comes up at its end.
pub(super) fn trace(strokes: &[Stroke], kind: &ClickKind) -> Vec<Vec<Event>> {
    let button = |down| Event::Button {
        button: kind.button,
        down,
    };
    let (hold, let_go) = held(kind);
    let mut batches = Vec::new();
    for stroke in strokes {
        for (i, moment) in stroke.iter().enumerate() {
            let mut batch: Vec<Event> = moment.iter().map(|&(x, y)| Event::Move { x, y }).collect();
            if i == 0 {
                batch.extend(&hold);
                batch.push(button(true));
            }
            batches.push(batch);
        }
        batches.push([vec![button(false)], let_go.clone()].concat());
    }
    batches
}

#[cfg(test)]
#[path = "tests/trace.rs"]
mod tests;
