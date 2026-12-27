//! Everything in a window that can be pressed, chosen or written in, asked of
//! Windows in one question.

use super::imp::element;
use super::search::CONTROLS;
use crate::domain::pointing::Rect;
use crate::domain::pressable::Thing;
use crate::infra::computer_use::popups_of;
use windows::Win32::System::Variant::VARIANT;
use windows::Win32::UI::Accessibility::{self as uia, IUIAutomation};
use windows::Win32::UI::Accessibility::{IUIAutomationCacheRequest, IUIAutomationCondition};
use windows::Win32::UI::Accessibility::{IUIAutomationElement, IUIAutomationElementArray};
use windows::core::Result;

/// What holds other things and says what they are for.
const GROUPS: &[uia::UIA_CONTROLTYPE_ID] = &[
    uia::UIA_GroupControlTypeId,
    uia::UIA_ToolBarControlTypeId,
    uia::UIA_ListControlTypeId,
    uia::UIA_TabControlTypeId,
    uia::UIA_MenuBarControlTypeId,
    uia::UIA_MenuControlTypeId,
    uia::UIA_DocumentControlTypeId,
];
/// More than this and it is a page to read.
const MOST: i32 = 400;

/// A menu that is open over `front` comes first: that is what can be pressed.
pub(super) fn all(ui: &IUIAutomation, front: isize) -> Result<Vec<Thing>> {
    let (wanted, kept) = (wanted(ui)?, kept(ui)?);
    let mut things = Vec::new();
    for window in popups_of(front).into_iter().chain([front]) {
        let Ok(root) = element(ui, window) else {
            continue;
        };
        // SAFETY: plain calls on live interfaces.
        let found = unsafe { root.FindAllBuildCache(uia::TreeScope_Descendants, &wanted, &kept) };
        things.extend(read(&found?)?);
    }
    Ok(things)
}

/// Shown, and of one of the kinds above.
fn wanted(ui: &IUIAutomation) -> Result<IUIAutomationCondition> {
    // SAFETY: plain calls on live interfaces with values that outlive them.
    unsafe {
        let shown = VARIANT::from(false);
        let shown = ui.CreatePropertyCondition(uia::UIA_IsOffscreenPropertyId, &shown)?;
        let mut kinds: Option<IUIAutomationCondition> = None;
        for kind in CONTROLS.iter().chain(GROUPS) {
            let kind = VARIANT::from(kind.0);
            let one = ui.CreatePropertyCondition(uia::UIA_ControlTypePropertyId, &kind)?;
            kinds = Some(match kinds {
                Some(others) => ui.CreateOrCondition(&others, &one)?,
                None => one,
            });
        }
        match kinds {
            Some(kinds) => ui.CreateAndCondition(&shown, &kinds),
            None => Ok(shown),
        }
    }
}

fn kept(ui: &IUIAutomation) -> Result<IUIAutomationCacheRequest> {
    // SAFETY: plain calls on a live interface.
    unsafe {
        let kept = ui.CreateCacheRequest()?;
        for property in [
            uia::UIA_NamePropertyId,
            uia::UIA_ControlTypePropertyId,
            uia::UIA_BoundingRectanglePropertyId,
            uia::UIA_IsEnabledPropertyId,
            uia::UIA_ToggleToggleStatePropertyId,
            uia::UIA_SelectionItemIsSelectedPropertyId,
        ] {
            kept.AddProperty(property)?;
        }
        Ok(kept)
    }
}

fn read(found: &IUIAutomationElementArray) -> Result<Vec<Thing>> {
    let mut things = Vec::new();
    // SAFETY: plain calls on live interfaces; what is read was cached above.
    unsafe {
        for i in 0..found.Length()?.min(MOST) {
            let one = found.GetElement(i)?;
            let r = one.CachedBoundingRectangle()?;
            let rect = Rect {
                x: r.left,
                y: r.top,
                width: r.right - r.left,
                height: r.bottom - r.top,
            };
            if rect.width <= 0 || rect.height <= 0 {
                continue;
            }
            things.push(Thing {
                name: one.CachedName()?.to_string(),
                rect,
                group: GROUPS.contains(&one.CachedControlType()?),
                enabled: one.CachedIsEnabled()?.as_bool(),
                on: on(&one),
            });
        }
    }
    Ok(things)
}

/// Pressed in, ticked or chosen. What has no such state answers with an
/// object that says so, which is neither a number nor a yes or no.
fn on(one: &IUIAutomationElement) -> Option<bool> {
    // SAFETY: plain calls on a live interface.
    let state = |property| unsafe { one.GetCachedPropertyValueEx(property, true) }.ok();
    let pressed = state(uia::UIA_ToggleToggleStatePropertyId)
        .and_then(|v| i32::try_from(&v).ok())
        .map(|v| v == uia::ToggleState_On.0);
    pressed.or_else(|| {
        let chosen = state(uia::UIA_SelectionItemIsSelectedPropertyId)?;
        bool::try_from(&chosen).ok()
    })
}
