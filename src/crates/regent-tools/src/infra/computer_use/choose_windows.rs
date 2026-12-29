//! Words selected in a text box by what they say. A model that had to do it
//! with the mouse or a guessed shortcut lost a full stop once and wrote into
//! the wrong place the next time (2026-12-27).

use super::foreground::named::takes_text;
use super::native;
use super::set::{is_text_box, select as select_letters};
use crate::infra::screen::uia::{LIMIT, ask, element};
use windows::Win32::System::Variant::VARIANT;
use windows::Win32::UI::Accessibility::{self as uia, IUIAutomation, IUIAutomationElement};
use windows::Win32::UI::Accessibility::{
    IUIAutomationTextPattern, IUIAutomationTextRange, IUIAutomationValuePattern,
};
use windows::core::{BSTR, Result};

/// More boxes than this in one window, and it isn't a form any more.
const BOXES: i32 = 40;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Found {
    Nowhere,
    Selected,
    /// In more than one place: which one isn't for this to guess.
    Often,
}

/// Where the words are in a box.
enum Place {
    Range(IUIAutomationTextRange),
    /// From and to, in a box that only knows the classic messages.
    Letters(usize, usize),
}

/// The box with the keyboard comes first, then every other in the window.
pub(super) async fn choose(words: &str) -> std::result::Result<(), String> {
    let (front, wanted) = (native::front(), words.to_owned());
    match ask(LIMIT, move |ui| select(ui, front, &wanted)).await {
        Some(Found::Selected) => Ok(()),
        Some(Found::Often) => Err(format!(
            "nothing was typed: {words:?} is there more than once. Put more of the words around \
             it in replace, and in text as well"
        )),
        Some(Found::Nowhere) | None => Err(format!(
            "nothing was typed: no text box here is known to say {words:?}. Look at how it is \
             written, or select it yourself (double_click a word) and type over it"
        )),
    }
}

fn select(ui: &IUIAutomation, front: isize, words: &str) -> Result<Found> {
    // SAFETY: plain calls on interfaces the calls just returned.
    unsafe {
        let own = ui.GetFocusedElement();
        if let Ok(own) = &own {
            let found = one(own, words)?;
            if let Some((place, again)) = found {
                return if again {
                    Ok(Found::Often)
                } else {
                    take(own, &place)
                };
            }
        }
        let kind = |kind: uia::UIA_CONTROLTYPE_ID| {
            ui.CreatePropertyCondition(uia::UIA_ControlTypePropertyId, &VARIANT::from(kind.0))
        };
        let boxes = ui.CreateOrCondition(
            &kind(uia::UIA_EditControlTypeId)?,
            &kind(uia::UIA_DocumentControlTypeId)?,
        )?;
        let boxes = element(ui, front)?.FindAll(uia::TreeScope_Descendants, &boxes)?;
        let mut only = None;
        for i in 0..boxes.Length()?.min(BOXES) {
            let next = boxes.GetElement(i)?;
            let Some((place, again)) = one(&next, words)? else {
                continue;
            };
            if again || only.is_some() {
                return Ok(Found::Often);
            }
            only = Some((next, place));
        }
        match only {
            Some((next, place)) => take(&next, &place),
            None => Ok(Found::Nowhere),
        }
    }
}

/// Where `words` are in this box, and whether they are there again.
fn one(text_box: &IUIAutomationElement, words: &str) -> Result<Option<(Place, bool)>> {
    // SAFETY: as in `select`. What isn't found is an error of its own.
    unsafe {
        if !takes_text(text_box)? || text_box.CurrentIsPassword()?.as_bool() {
            return Ok(None);
        }
        let pattern =
            text_box.GetCurrentPatternAs::<IUIAutomationTextPattern>(uia::UIA_TextPatternId);
        let Ok(rest) = pattern.and_then(|text| text.DocumentRange()) else {
            return Ok(letters(text_box, words));
        };
        let words = BSTR::from(words);
        let Ok(found) = rest.FindText(&words, false, false) else {
            return Ok(None);
        };
        rest.MoveEndpointByRange(
            uia::TextPatternRangeEndpoint_Start,
            &found,
            uia::TextPatternRangeEndpoint_End,
        )?;
        let again = rest.FindText(&words, false, false).is_ok();
        Ok(Some((Place::Range(found), again)))
    }
}

/// The same from what a classic box says it holds.
fn letters(text_box: &IUIAutomationElement, words: &str) -> Option<(Place, bool)> {
    if !is_text_box(text_box) {
        return None;
    }
    // SAFETY: as in `select`.
    let text = unsafe {
        let value =
            text_box.GetCurrentPatternAs::<IUIAutomationValuePattern>(uia::UIA_ValuePatternId);
        value.ok()?.CurrentValue().ok()?.to_string()
    };
    let at = text.find(words)?;
    let units = |part: &str| part.encode_utf16().count();
    let from = units(&text[..at]);
    let again = text[at + words.len()..].contains(words);
    Some((Place::Letters(from, from + units(words)), again))
}

fn take(text_box: &IUIAutomationElement, place: &Place) -> Result<Found> {
    // SAFETY: as in `select`.
    unsafe {
        if !text_box.CurrentHasKeyboardFocus()?.as_bool() {
            text_box.SetFocus()?;
        }
        match place {
            Place::Range(range) => range.Select()?,
            Place::Letters(from, to) => select_letters(text_box, *from, *to as isize),
        }
    }
    Ok(Found::Selected)
}
