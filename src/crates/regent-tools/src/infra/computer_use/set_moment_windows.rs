//! A date or a time in a browser: one small number field for each part of it,
//! told apart by how far each goes. A page only takes them from the keyboard.

use super::super::Part;
use super::*;
use crate::domain::values::{part_of, time};
use windows::Win32::System::Variant::VARIANT;

/// What is typed where, if `control` has such parts and `value` is a moment.
pub(super) fn moment(ui: &IUIAutomation, control: &Element, value: &str) -> Result<Option<Left>> {
    let (day, hour) = (date_here(value, &short_date()), time(value));
    let whole = match (day, hour) {
        (Some(day), _) => day.to_string(),
        (_, Some(hour)) => hour.format("%H:%M").to_string(),
        _ => return Ok(None),
    };
    let mut parts = Vec::new();
    // SAFETY: plain calls on live interfaces.
    unsafe {
        let kind = VARIANT::from(uia::UIA_SpinnerControlTypeId.0);
        let kind = ui.CreatePropertyCondition(uia::UIA_ControlTypePropertyId, &kind)?;
        let fields = control.FindAll(uia::TreeScope_Descendants, &kind)?;
        for i in 0..fields.Length()? {
            let field = fields.GetElement(i)?;
            let range =
                pattern::<IUIAutomationRangeValuePattern>(&field, uia::UIA_RangeValuePatternId);
            let Some(range) = range else { return Ok(None) };
            let most = range.CurrentMaximum()?;
            let Some(part) = part_of(most, day, hour) else {
                return Ok(None);
            };
            if range.CurrentValue()? as u32 == part {
                continue;
            }
            let r = field.CurrentBoundingRectangle()?;
            parts.push(Part {
                at: Some(((r.left + r.right) / 2, (r.top + r.bottom) / 2)),
                // Morning or afternoon has no number of its own.
                text: (most > 2.0).then(|| format!("{part:02}")),
            });
        }
        Ok((fields.Length()? > 0).then_some(Left::Parts(parts, whole)))
    }
}

/// Whether each part of a page's date or time says `value`. The whole of it goes
/// on saying what it was in Chrome (2026-12-28). `None`: it has no such parts.
pub(in super::super) async fn says_moment(
    target: &str,
    at: Option<(i32, i32)>,
    value: &str,
) -> Option<bool> {
    let (front, name, value) = (native::front(), target.to_owned(), value.to_owned());
    let read = move |ui: &IUIAutomation| {
        let Ok(control) = find(ui, front, &name, at)? else {
            return Ok(None);
        };
        Ok(match moment(ui, &control, &value)? {
            Some(Left::Parts(wrong, _)) => Some(wrong.is_empty()),
            _ => None,
        })
    };
    ask(LIMIT, read).await.flatten()
}
