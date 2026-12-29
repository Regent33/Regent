//! Which control is meant: the one of that name that can be set at all.

use super::*;
use crate::domain::pointing::Rect;
use crate::domain::rows::{in_row, name_and_row};

/// Whether it can be written to at all.
fn open_to(control: &Element) -> bool {
    let value = || {
        let value = value_of(control)?;
        // SAFETY: plain calls on live interfaces, here and below.
        Some(!unsafe { value.CurrentIsReadOnly() }.ok()?.as_bool())
    };
    let range = || {
        let range =
            pattern::<IUIAutomationRangeValuePattern>(control, uia::UIA_RangeValuePatternId)?;
        Some(!unsafe { range.CurrentIsReadOnly() }.ok()?.as_bool())
    };
    pattern::<IUIAutomationTogglePattern>(control, uia::UIA_TogglePatternId).is_some()
        || pattern::<IUIAutomationSelectionItemPattern>(control, uia::UIA_SelectionItemPatternId)
            .is_some()
        || is_list(control)
        || is_date(control)
        || is_slider(control)
        || range().unwrap_or(false)
        || value().unwrap_or(false)
        || takes_text(control).unwrap_or(false)
}

/// The one of several of a name that stands in the row they named with it.
fn by_row(ui: &IUIAutomation, front: isize, target: &str) -> Result<Option<Element>> {
    let window = element(ui, front)?;
    for (name, row) in name_and_row(target) {
        let (all, _) = with_name(ui, &window, &name)?;
        let ours = |(n, e): &(Named, Element)| same(&n.name) == same(&name) && open_to(e);
        let mut controls: Vec<(Named, Element)> = all.into_iter().filter(ours).collect();
        if controls.is_empty() {
            continue;
        }
        let places: Vec<Rect> = controls.iter().map(|(n, _)| n.rect).collect();
        let (texts, _) = with_name(ui, &window, &row)?;
        let exact = |n: &Named| same(&n.name) == same(&row);
        for (text, _) in texts.iter().filter(|(n, _)| exact(n)) {
            if let Some(i) = in_row(&places, &text.rect) {
                return Ok(Some(controls.swap_remove(i).1));
            }
        }
    }
    Ok(None)
}

/// A box the model can't call anything: one without a name, and the one for a
/// file's new name, which says it is the file. He looked twice more (2026-12-28).
fn keyboard_in(ui: &IUIAutomation) -> Option<String> {
    // SAFETY: plain calls on live interfaces.
    let own = unsafe { ui.GetFocusedElement() }.ok()?;
    if class(&own).contains("Rename") {
        return Some(". A file waits for its new name there: use type".into());
    }
    let shows = unsafe { own.CurrentIsPassword() }.is_ok_and(|hidden| !hidden.as_bool());
    let shows = shows && is_text_box(&own) && open_to(&own);
    let holds = shows.then(|| says(&own)).flatten()?;
    let holds: String = holds.chars().take(60).collect();
    Some(format!(
        ". The box with the keyboard holds {holds:?}: leave target out to set that one"
    ))
}

pub(super) fn find(
    ui: &IUIAutomation,
    front: isize,
    target: &str,
    at: Option<(i32, i32)>,
) -> Told<Element> {
    if let Some((x, y)) = at {
        // SAFETY: walking up ends at the root.
        unsafe {
            let walker = ui.ControlViewWalker()?;
            let mut here = ui.ElementFromPoint(POINT { x, y }).ok();
            for _ in 0..4 {
                let Some(one) = here else { break };
                if open_to(&one) {
                    return Ok(Ok(one));
                }
                here = walker.GetParentElement(&one).ok();
            }
        }
        if target.trim().is_empty() {
            return Ok(Err(format!("there is nothing to set at ({x}, {y})")));
        }
    }
    if target.trim().is_empty() {
        // The one they, or a click before this, went to.
        let own = unsafe { ui.GetFocusedElement() }?;
        return Ok(match open_to(&own) {
            true => Ok(own),
            false => Err("set needs target, the name of a control, or its x and y".into()),
        });
    }
    let names = names_in(target);
    let Some(part) = names.last().cloned() else {
        return Ok(Err(
            "set needs the name of a control as target, or its x and y".into(),
        ));
    };
    let names: Vec<String> = names.iter().map(|n| same(n)).collect();
    let began = Instant::now();
    loop {
        let mut found: Vec<(Named, Element)> = Vec::new();
        for window in popups_of(front).into_iter().chain([front]) {
            let (all, _) = with_name(ui, &element(ui, window)?, &part)?;
            let ours = all
                .into_iter()
                .filter(|(n, e)| names.contains(&same(&n.name)) && open_to(e));
            found.extend(ours);
        }
        // A number field and the box in it are one thing to set.
        let first = found.first().map(|(n, _)| n.rect);
        found
            .retain(|(n, _)| Some(n.rect) == first || !first.is_some_and(|f| overlap(&f, &n.rect)));
        match found.len() {
            1 => return Ok(Ok(found.remove(0).1)),
            0 if began.elapsed() < COMES => {
                if let Some(control) = by_row(ui, front, target)? {
                    return Ok(Ok(control));
                }
                std::thread::sleep(AGAIN);
            }
            0 => {
                return Ok(Err(format!(
                    "nothing called {target:?} can be set in this window: take the exact name \
                     from can_press, give x and y, or click it and use the keys{}",
                    keyboard_in(ui).unwrap_or_default()
                )));
            }
            n => {
                return Ok(Err(format!(
                    "{n} things are called {target:?}: give x and y of the one you mean"
                )));
            }
        }
    }
}
