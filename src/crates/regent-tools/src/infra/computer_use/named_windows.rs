//! What a thing on the screen is called and where keys go, asked of Windows
//! UI Automation in this process: a few milliseconds, no model, no picture.

use super::Thing;
use crate::domain::irreversible::Focus;
use crate::domain::pointing::Rect;
use crate::domain::within;
use crate::infra::screen::uia::{LIMIT, ask};
use std::time::Duration;
use windows::Win32::Foundation::POINT;
use windows::Win32::UI::Accessibility::{self as uia, IUIAutomation, IUIAutomationElement};
use windows::Win32::UI::Accessibility::{
    IUIAutomationExpandCollapsePattern, IUIAutomationTextPattern, IUIAutomationValuePattern,
};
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

/// Only what drops a menu or a list: a folder in a tree is chosen by a click.
const DROPS: &[uia::UIA_CONTROLTYPE_ID] = &[
    uia::UIA_ButtonControlTypeId,
    uia::UIA_MenuItemControlTypeId,
    uia::UIA_ComboBoxControlTypeId,
];

pub(super) async fn is_open(x: i32, y: i32) -> bool {
    let open = move |ui: &IUIAutomation| {
        // SAFETY: as in `at`.
        unsafe {
            let walker = ui.ControlViewWalker()?;
            let mut up = ui.ElementFromPoint(POINT { x, y }).ok();
            for _ in 0..CLIMB {
                let Some(element) = up else { break };
                if DROPS.contains(&element.CurrentControlType()?) {
                    let drops = element.GetCurrentPatternAs::<IUIAutomationExpandCollapsePattern>(
                        uia::UIA_ExpandCollapsePatternId,
                    )?;
                    let state = drops.CurrentExpandCollapseState()?;
                    return Ok(state == uia::ExpandCollapseState_Expanded);
                }
                up = walker.GetParentElement(&element).ok();
            }
            Ok(false)
        }
    };
    ask(LIMIT, open).await.unwrap_or(false)
}

pub(in super::super) async fn focus() -> Option<Focus> {
    ask(LIMIT, focused).await
}

pub(super) async fn keyboard() -> Option<(String, Rect)> {
    let has = |ui: &IUIAutomation| {
        // SAFETY: as in `at`.
        unsafe {
            let element = ui.GetFocusedElement()?;
            let r = element.CurrentBoundingRectangle()?;
            let place = Rect {
                x: r.left,
                y: r.top,
                width: r.right - r.left,
                height: r.bottom - r.top,
            };
            Ok((element.CurrentName()?.to_string(), place))
        }
    };
    ask(LIMIT, has).await
}

pub(in super::super) async fn written(most: usize) -> Option<String> {
    let most = i32::try_from(most).unwrap_or(i32::MAX);
    ask(LIMIT, move |ui| before_caret(ui, most)).await.flatten()
}

/// More than this isn't a word somebody double clicked.
const A_WORD: i32 = 60;

pub(super) async fn chosen() -> Option<(String, String)> {
    ask(LIMIT, selection).await.flatten()
}

/// What is selected, and what stands right behind it.
fn selection(ui: &IUIAutomation) -> Result<Option<(String, String)>> {
    const BEHIND: i32 = 12;
    // SAFETY: as in `at`; every range is one the calls just returned.
    unsafe {
        let element = ui.GetFocusedElement()?;
        if element.CurrentIsPassword()?.as_bool() {
            return Ok(None);
        }
        let text =
            element.GetCurrentPatternAs::<IUIAutomationTextPattern>(uia::UIA_TextPatternId)?;
        let chosen = text.GetSelection()?;
        if chosen.Length()? == 0 {
            return Ok(None);
        }
        let range = chosen.GetElement(0)?;
        let words = range.GetText(A_WORD + 1)?.to_string();
        if words.is_empty() || words.chars().count() > A_WORD as usize {
            return Ok(None);
        }
        let (start, end) = (
            uia::TextPatternRangeEndpoint_Start,
            uia::TextPatternRangeEndpoint_End,
        );
        range.MoveEndpointByRange(start, &range, end)?;
        range.MoveEndpointByUnit(end, uia::TextUnit_Character, BEHIND)?;
        Ok(Some((words, range.GetText(BEHIND)?.to_string())))
    }
}

fn before_caret(ui: &IUIAutomation, most: i32) -> Result<Option<String>> {
    // SAFETY: as in `at`; every range is one the calls just returned.
    unsafe {
        let element = ui.GetFocusedElement()?;
        if element.CurrentIsPassword()?.as_bool() {
            return Ok(None);
        }
        let value = || -> Result<String> {
            let value = element
                .GetCurrentPatternAs::<IUIAutomationValuePattern>(uia::UIA_ValuePatternId)?;
            Ok(value.CurrentValue()?.to_string())
        };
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
            let before = range.GetText(most)?.to_string();
            // A browser goes on into the page above the box. What the box says
            // it holds is right then, whole as it is.
            let whole = value().ok().filter(|whole| !within(&before, whole));
            return Ok(Some(whole.unwrap_or(before)));
        }
        value().map(Some)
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

/// Whether what is typed there is written.
pub(in super::super) fn takes_text(element: &IUIAutomationElement) -> Result<bool> {
    // SAFETY: as in `at`.
    let kind = unsafe { element.CurrentControlType() }?;
    Ok(
        [uia::UIA_EditControlTypeId, uia::UIA_ComboBoxControlTypeId].contains(&kind)
            || kind == uia::UIA_DocumentControlTypeId && unsafe { writable(element) },
    )
}

fn focused(ui: &IUIAutomation) -> Result<Focus> {
    // SAFETY: as in `at`.
    unsafe {
        let element = ui.GetFocusedElement()?;
        let kind = element.CurrentControlType()?;
        let button = PRESSED.contains(&kind).then(|| element.CurrentName());
        Ok(Focus {
            button: button.transpose()?.map(|name| name.to_string()),
            text: takes_text(&element)?,
            password: element.CurrentIsPassword()?.as_bool(),
        })
    }
}
