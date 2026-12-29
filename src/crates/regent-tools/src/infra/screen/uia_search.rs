//! Finding things in a window by the name UI Automation gives them.

use super::imp::element;
use crate::domain::named::{Kind, Named, Sight, the_one};
use crate::domain::pointing::{Candidate, Rect};
use crate::infra::computer_use::{app_windows, owner_of, popups_of, window_at};
use std::time::{Duration, Instant};
use windows::Win32::Foundation::POINT;
use windows::Win32::System::Variant::VARIANT;
use windows::Win32::UI::Accessibility::{self as uia, IUIAutomation};
use windows::Win32::UI::Accessibility::{IUIAutomationCondition, IUIAutomationElement};
use windows::core::{BSTR, Result};

/// A search of every window starts no new one after this long.
const SCAN: Duration = Duration::from_millis(700);
/// So many things of one name are not a name to go by.
const MOST: i32 = 300;

/// To press, choose or write in.
pub(super) const CONTROLS: &[uia::UIA_CONTROLTYPE_ID] = &[
    uia::UIA_ButtonControlTypeId,
    uia::UIA_CheckBoxControlTypeId,
    uia::UIA_ComboBoxControlTypeId,
    uia::UIA_DataItemControlTypeId,
    uia::UIA_EditControlTypeId,
    uia::UIA_HyperlinkControlTypeId,
    uia::UIA_ListItemControlTypeId,
    uia::UIA_MenuItemControlTypeId,
    uia::UIA_RadioButtonControlTypeId,
    uia::UIA_SliderControlTypeId,
    uia::UIA_SplitButtonControlTypeId,
    uia::UIA_TabItemControlTypeId,
    uia::UIA_TreeItemControlTypeId,
];

/// What a name search finds under `root`: visible things whose name has
/// `part` in it, whatever its case; and whether that is all of them.
pub(crate) fn with_name(
    ui: &IUIAutomation,
    root: &IUIAutomationElement,
    part: &str,
) -> Result<(Vec<(Named, IUIAutomationElement)>, bool)> {
    // SAFETY: plain calls on live interfaces; the cached properties are the
    // ones asked for here.
    unsafe {
        let has = uia::PropertyConditionFlags(
            uia::PropertyConditionFlags_IgnoreCase.0 | uia::PropertyConditionFlags_MatchSubstring.0,
        );
        let part = VARIANT::from(BSTR::from(part));
        let called = ui.CreatePropertyConditionEx(uia::UIA_NamePropertyId, &part, has)?;
        let shown = VARIANT::from(false);
        let shown = ui.CreatePropertyCondition(uia::UIA_IsOffscreenPropertyId, &shown)?;
        let both: IUIAutomationCondition = ui.CreateAndCondition(&called, &shown)?;
        let kept = ui.CreateCacheRequest()?;
        for property in [
            uia::UIA_NamePropertyId,
            uia::UIA_ControlTypePropertyId,
            uia::UIA_BoundingRectanglePropertyId,
            uia::UIA_IsEnabledPropertyId,
        ] {
            kept.AddProperty(property)?;
        }
        let found = root.FindAllBuildCache(uia::TreeScope_Descendants, &both, &kept)?;
        let mut all = Vec::new();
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
            let kind = match CONTROLS.contains(&one.CachedControlType()?) {
                true => Kind::Control,
                false => Kind::Other,
            };
            let named = Named {
                name: one.CachedName()?.to_string(),
                rect,
                kind,
                enabled: one.CachedIsEnabled()?.as_bool(),
            };
            all.push((named, one));
        }
        Ok((all, found.Length()? <= MOST))
    }
}

/// Everything visible that is named like `target`, for `rank_candidates`: any
/// thing of exactly that name, and controls with it in their name ("Adobe
/// After Effects 2026 pinned" on the taskbar). The window in front goes first
/// and then the taskbar; an exact name ends the search, a partial one only
/// when both are done.
pub(super) fn candidates(ui: &IUIAutomation, target: &str, skip: &[isize]) -> Vec<Candidate> {
    let began = Instant::now();
    let mut out = Vec::new();
    let mut exact = false;
    for (seen, window) in app_windows().into_iter().enumerate() {
        if exact || (seen >= 2 && !out.is_empty()) || began.elapsed() > SCAN {
            break;
        }
        if skip.contains(&window) {
            continue;
        }
        let found = element(ui, window).and_then(|root| with_name(ui, &root, target));
        let (found, _) = found.unwrap_or_default();
        for (named, _) in found {
            let is_it = named.name.trim().to_lowercase() == target.to_lowercase();
            exact |= is_it;
            if is_it || named.kind == Kind::Control {
                out.push(Candidate {
                    name: named.name,
                    rect: named.rect,
                });
            }
        }
    }
    out
}

/// The one thing in `front` that is called one of `names`, seen and not
/// covered. A menu that is open over the window comes first.
pub(super) fn only(ui: &IUIAutomation, front: isize, names: Vec<String>) -> Result<Sight<Named>> {
    // The last name is part of those before it.
    let Some(part) = names.last() else {
        return Ok(Sight::Nothing);
    };
    for window in popups_of(front).into_iter().chain([front]) {
        let (found, all) = with_name(ui, &element(ui, window)?, part)?;
        if !all {
            return Ok(Sight::Unclear);
        }
        let (things, elements): (Vec<Named>, Vec<_>) = found.into_iter().unzip();
        let shows = |thing: &Named| {
            let i = things.iter().position(|t| std::ptr::eq(t, thing));
            i.is_some_and(|i| reached(ui, window, thing, &elements[i]).unwrap_or(false))
        };
        match the_one(&names, &things, shows) {
            Sight::One(one) => return Ok(Sight::One(one.clone())),
            Sight::Unclear => return Ok(Sight::Unclear),
            Sight::Nothing => {}
        }
    }
    Ok(Sight::Nothing)
}

/// Whether a click in the middle of `thing` reaches it: its window is the one
/// there, and so is it, or what it is made of, or what it is a part of.
fn reached(
    ui: &IUIAutomation,
    window: isize,
    thing: &Named,
    element: &IUIAutomationElement,
) -> Result<bool> {
    let r = thing.rect;
    let (x, y) = (r.x + r.width / 2, r.y + r.height / 2);
    if owner_of(window_at(x, y)) != owner_of(window) {
        return Ok(false);
    }
    // SAFETY: plain calls on live interfaces; walking up ends at the root.
    unsafe {
        let there = ui.ElementFromPoint(POINT { x, y })?;
        let walker = ui.RawViewWalker()?;
        let within = |inner: &IUIAutomationElement, outer: &IUIAutomationElement, up: usize| {
            let mut at = Some(inner.clone());
            for _ in 0..up {
                let Some(one) = at else { return false };
                if ui
                    .CompareElements(&one, outer)
                    .is_ok_and(|same| same.as_bool())
                {
                    return true;
                }
                at = walker.GetParentElement(&one).ok();
            }
            false
        };
        Ok(within(&there, element, 6) || within(element, &there, 4))
    }
}
