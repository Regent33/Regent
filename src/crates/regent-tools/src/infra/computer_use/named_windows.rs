//! What a thing on the screen is called and where keys go, asked of Windows
//! UI Automation in this process: a few milliseconds, no model, no picture.

use super::Thing;
use crate::domain::irreversible::Focus;
use crate::infra::screen::uia::{LIMIT, ask};
use std::time::Duration;
use windows::Win32::Foundation::POINT;
use windows::Win32::UI::Accessibility::{self as uia, IUIAutomation, IUIAutomationElement};
use windows::Win32::UI::Accessibility::{IUIAutomationTextPattern, IUIAutomationValuePattern};
use windows::core::Result;

/// A browser starts describing its page only once somebody asks: until then
/// the page is one nameless pane.
const TRIES: u32 = 4;
const AGAIN: Duration = Duration::from_millis(80);
/// How far up from the letters or the picture on a button the button is.
const CLIMB: usize = 4;

const PRESSED: &[uia::UIA_CONTROLTYPE_ID] = &[
    uia::UIA_ButtonControlTypeId,
    uia::UIA_SplitButtonControlTypeId,
    uia::UIA_MenuItemControlTypeId,
    uia::UIA_HyperlinkControlTypeId,
];
/// Places and contents: a file called "Send this", a tab, the page itself.
const HOLDS: &[uia::UIA_CONTROLTYPE_ID] = &[
    uia::UIA_ListItemControlTypeId,
    uia::UIA_TreeItemControlTypeId,
    uia::UIA_TabItemControlTypeId,
    uia::UIA_DataItemControlTypeId,
    uia::UIA_EditControlTypeId,
    uia::UIA_DocumentControlTypeId,
    uia::UIA_PaneControlTypeId,
    uia::UIA_WindowControlTypeId,
];
const BLANK: &[uia::UIA_CONTROLTYPE_ID] = &[
    uia::UIA_DocumentControlTypeId,
    uia::UIA_PaneControlTypeId,
    uia::UIA_WindowControlTypeId,
];

pub(super) async fn thing_at(x: i32, y: i32) -> Option<Thing> {
    ask(LIMIT, move |ui| at(ui, POINT { x, y })).await.flatten()
}

pub(in super::super) async fn focus() -> Option<Focus> {
    ask(LIMIT, focused).await
}

pub(in super::super) async fn written(most: usize) -> Option<String> {
    let most = i32::try_from(most).unwrap_or(i32::MAX);
    ask(LIMIT, move |ui| before_caret(ui, most)).await.flatten()
}

fn before_caret(ui: &IUIAutomation, most: i32) -> Result<Option<String>> {
    // SAFETY: as in `at`; every range is one the calls just returned.
    unsafe {
        let element = ui.GetFocusedElement()?;
        if element.CurrentIsPassword()?.as_bool() {
            return Ok(None);
        }
        let text = element.GetCurrentPatternAs::<IUIAutomationTextPattern>(uia::UIA_TextPatternId);
        if let Ok(chosen) = text.and_then(|text| text.GetSelection())
            && chosen.Length()? > 0
        {
            let range = chosen.GetElement(0)?;
            let (start, end) = (
                uia::TextPatternRangeEndpoint_Start,
                uia::TextPatternRangeEndpoint_End,
            );
            range.MoveEndpointByRange(start, &range, end)?;
            range.MoveEndpointByUnit(start, uia::TextUnit_Character, -most)?;
            return Ok(Some(range.GetText(most)?.to_string()));
        }
        let value =
            element.GetCurrentPatternAs::<IUIAutomationValuePattern>(uia::UIA_ValuePatternId)?;
        Ok(Some(value.CurrentValue()?.to_string()))
    }
}

/// A page can be a document too, but not one to write in.
unsafe fn writable(element: &IUIAutomationElement) -> bool {
    // SAFETY: as in `at`.
    let value = unsafe {
        element.GetCurrentPatternAs::<IUIAutomationValuePattern>(uia::UIA_ValuePatternId)
    };
    value.is_ok_and(|value| unsafe { value.CurrentIsReadOnly() }.is_ok_and(|no| !no.as_bool()))
}

fn at(ui: &IUIAutomation, point: POINT) -> Result<Option<Thing>> {
    // SAFETY: reads properties of elements the calls just returned.
    unsafe {
        let mut found = ui.ElementFromPoint(point)?;
        for _ in 1..TRIES {
            if !BLANK.contains(&found.CurrentControlType()?) {
                break;
            }
            std::thread::sleep(AGAIN);
            found = ui.ElementFromPoint(point)?;
        }
        let own = found.CurrentName()?.to_string();
        let walker = ui.ControlViewWalker()?;
        let mut up = Some(found);
        for _ in 0..CLIMB {
            let Some(element) = up else { break };
            let kind = element.CurrentControlType()?;
            let pressed = PRESSED.contains(&kind);
            if pressed || HOLDS.contains(&kind) {
                let name = element.CurrentName()?.to_string();
                return Ok(Some(Thing { name, pressed }));
            }
            up = walker.GetParentElement(&element).ok();
        }
        // Words a page made clickable: a button in all but name.
        Ok((!own.is_empty()).then_some(Thing {
            name: own,
            pressed: true,
        }))
    }
}

fn focused(ui: &IUIAutomation) -> Result<Focus> {
    // SAFETY: as in `at`.
    unsafe {
        let element = ui.GetFocusedElement()?;
        let kind = element.CurrentControlType()?;
        let button = PRESSED.contains(&kind).then(|| element.CurrentName());
        Ok(Focus {
            button: button.transpose()?.map(|name| name.to_string()),
            text: [uia::UIA_EditControlTypeId, uia::UIA_ComboBoxControlTypeId].contains(&kind)
                || kind == uia::UIA_DocumentControlTypeId && writable(&element),
            password: element.CurrentIsPassword()?.as_bool(),
        })
    }
}
