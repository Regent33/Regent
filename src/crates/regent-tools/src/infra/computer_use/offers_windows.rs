//! What a box offers to what was typed into it: the list that dropped from it.
//! "Ben" opened one over the subject of a mail, the click on the subject went to
//! that list, and the subject into the address (2026-12-28).

use super::super::{front_to_read, popups_of};
use super::named::takes_text;
use crate::infra::screen::uia::{LIMIT, ask, element};
use windows::Win32::System::Variant::VARIANT;
use windows::Win32::UI::Accessibility::{self as uia, IUIAutomation, IUIAutomationElement};
use windows::core::{Interface, Result};

/// So many are enough to choose from.
const MOST: usize = 12;

/// `None`: the box with the keyboard is none that offers anything.
pub(in super::super) async fn offers() -> Option<Vec<String>> {
    ask(LIMIT, offered).await.flatten()
}

fn offered(ui: &IUIAutomation) -> Result<Option<Vec<String>>> {
    // SAFETY: plain calls on live interfaces, here and below.
    let own = unsafe { ui.GetFocusedElement() }?;
    let Some(list) = list_of(ui, &own)? else {
        return Ok(None);
    };
    let mut names: Vec<String> = Vec::new();
    for popup in front_to_read().map(popups_of).unwrap_or_default() {
        items(ui, &element(ui, popup)?, &mut names)?;
    }
    // One that a page draws itself says that it is open, and which it is.
    let open = unsafe { list.GetCurrentPattern(uia::UIA_ExpandCollapsePatternId) }
        .ok()
        .and_then(|p| p.cast::<uia::IUIAutomationExpandCollapsePattern>().ok())
        .and_then(|p| unsafe { p.CurrentExpandCollapseState() }.ok());
    if names.is_empty() && open == Some(uia::ExpandCollapseState_Expanded) {
        let lists = unsafe { list.CurrentControllerFor() }?;
        for i in 0..unsafe { lists.Length() }? {
            items(ui, &unsafe { lists.GetElement(i) }?, &mut names)?;
        }
        items(ui, &list, &mut names)?;
    }
    Ok(Some(names))
}

/// The box itself, or the one it is the writing part of.
fn list_of(ui: &IUIAutomation, own: &IUIAutomationElement) -> Result<Option<IUIAutomationElement>> {
    // SAFETY: as above.
    unsafe {
        // One that is lit up in the list has the keyboard, as Windows tells it.
        let kind = own.CurrentControlType()?;
        if kind == uia::UIA_ListItemControlTypeId {
            return Ok(Some(own.clone()));
        }
        // A list that nobody writes in offers nothing.
        if !takes_text(own).unwrap_or(false) {
            return Ok(None);
        }
        if kind == uia::UIA_ComboBoxControlTypeId {
            return Ok(Some(own.clone()));
        }
        let above = ui.ControlViewWalker()?.GetParentElement(own);
        Ok(above.ok().filter(|above| {
            above
                .CurrentControlType()
                .is_ok_and(|kind| kind == uia::UIA_ComboBoxControlTypeId)
        }))
    }
}

fn items(ui: &IUIAutomation, root: &IUIAutomationElement, names: &mut Vec<String>) -> Result<()> {
    // SAFETY: as above.
    unsafe {
        let kind = VARIANT::from(uia::UIA_ListItemControlTypeId.0);
        let kind = ui.CreatePropertyCondition(uia::UIA_ControlTypePropertyId, &kind)?;
        let found = root.FindAll(uia::TreeScope_Descendants, &kind)?;
        for i in 0..found.Length()? {
            let name = found.GetElement(i)?.CurrentName()?.to_string();
            let name = name.split_whitespace().collect::<Vec<_>>().join(" ");
            if names.len() < MOST && !name.is_empty() && !names.contains(&name) {
                names.push(name);
            }
        }
        Ok(())
    }
}
