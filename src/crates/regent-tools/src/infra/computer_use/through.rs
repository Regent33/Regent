//! An action planned from a picture, for the screen the picture shows.

use super::Action;
use crate::domain::placing::Place;
use crate::domain::view::View;

pub(super) fn through(action: Action, view: &View) -> Action {
    let at = |place| view.on_screen(place);
    match action {
        Action::Show { x, y } => {
            let (x, y) = at((x, y));
            Action::Show { x, y }
        }
        Action::Click { x, y, kind } => {
            let (x, y) = at((x, y));
            Action::Click { x, y, kind }
        }
        Action::Scroll {
            at: place,
            across,
            notches,
        } => Action::Scroll {
            at: place.map(at),
            across,
            notches,
        },
        Action::Drag { from, to, kind } => Action::Drag {
            from: at(from),
            to: at(to),
            kind,
        },
        Action::Trace { mut lines, kind } => {
            for place in lines.iter_mut().flatten() {
                *place = view.fine(*place);
            }
            Action::Trace { lines, kind }
        }
        Action::Set {
            target,
            at: place,
            value,
            html,
        } => Action::Set {
            target,
            at: place.map(at),
            value,
            html,
        },
        Action::Place {
            window_id,
            to: Place::At { at: place, size },
        } => Action::Place {
            window_id,
            to: Place::At {
                at: place.map(at),
                size,
            },
        },
        // These go by a name, or to whatever has the keyboard.
        Action::Screenshot
        | Action::ListWindows
        | Action::Open { .. }
        | Action::FocusWindow { .. }
        | Action::CloseWindow { .. }
        | Action::Resize { .. }
        | Action::Place { .. }
        | Action::Level { .. }
        | Action::ListTabs { .. }
        | Action::SelectTab { .. }
        | Action::CloseTab { .. }
        | Action::Type { .. }
        | Action::Key { .. } => action,
    }
}
