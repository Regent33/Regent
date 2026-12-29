//! Finding a control by its name and giving it a value, through what its app
//! tells Windows it can do.

use super::super::foreground::named::takes_text;
use super::super::{native, popups_of};
use super::{Left, Part};
use crate::domain::named::{Named, in_whole_words, names_in, overlap, same};
use crate::domain::values::{date_here, holds, number, on_off, parts};
use crate::infra::screen::uia::{ask, element, with_name};
use std::time::{Duration, Instant};
use windows::Win32::Foundation::POINT;
use windows::Win32::UI::Accessibility as uia;
use windows::Win32::UI::Accessibility::{IUIAutomation, IUIAutomationElement as Element};
use windows::Win32::UI::Accessibility::{
    IUIAutomationExpandCollapsePattern, IUIAutomationInvokePattern, IUIAutomationRangeValuePattern,
    IUIAutomationSelectionItemPattern, IUIAutomationTextPattern, IUIAutomationTogglePattern,
    IUIAutomationValuePattern,
};
use windows::core::{BSTR, Interface, Result};

/// For all of it: finding, opening a list, reading back.
const LIMIT: Duration = Duration::from_millis(3000);
/// A field may only just be coming up, and a list opens a moment after it is asked.
const COMES: Duration = Duration::from_millis(700);
const AGAIN: Duration = Duration::from_millis(40);
/// Choices named when the one asked for isn't there.
const SHOWN: usize = 15;

type Told<T> = Result<std::result::Result<T, String>>;

pub(super) async fn set(
    target: &str,
    at: Option<(i32, i32)>,
    value: &str,
) -> std::result::Result<Left, String> {
    let (front, name, value) = (native::front(), target.to_owned(), value.to_owned());
    let work = move |ui: &IUIAutomation| {
        Ok(match find(ui, front, &name, at)? {
            Ok(control) => {
                give(ui, front, &control, &value)?.map_err(|why| format!("{name:?}: {why}"))
            }
            Err(why) => Err(why),
        })
    };
    let done = ask(LIMIT, work).await;
    done.unwrap_or_else(|| {
        Err(format!(
            "{target:?} can't be set from here: click it and use the keys"
        ))
    })
}

/// What a control says of itself now.
pub(super) async fn reads(target: &str, at: Option<(i32, i32)>) -> Option<String> {
    let (front, name) = (native::front(), target.to_owned());
    let read =
        move |ui: &IUIAutomation| Ok(find(ui, front, &name, at)?.ok().and_then(|c| says(&c)));
    ask(LIMIT, read).await.flatten()
}

fn pattern<P: Interface>(of: &Element, id: uia::UIA_PATTERN_ID) -> Option<P> {
    // SAFETY: a pattern it doesn't have is an error.
    unsafe { of.GetCurrentPatternAs::<P>(id) }.ok()
}

fn value_of(control: &Element) -> Option<IUIAutomationValuePattern> {
    pattern(control, uia::UIA_ValuePatternId)
}

fn is_list(control: &Element) -> bool {
    unsafe { control.CurrentControlType() }.is_ok_and(|k| k == uia::UIA_ComboBoxControlTypeId)
}

fn says(control: &Element) -> Option<String> {
    let value = value_of(control).and_then(|v| unsafe { v.CurrentValue() }.ok());
    let value = value.map(|v| v.to_string()).filter(|v| !v.is_empty());
    value.or_else(|| legacy_value(control))
}

fn give(ui: &IUIAutomation, front: isize, control: &Element, value: &str) -> Told<Left> {
    // SAFETY: plain calls on live interfaces.
    unsafe {
        if !control.CurrentIsEnabled()?.as_bool() {
            return Ok(Err("it is greyed out: it can't be used right now".into()));
        }
        if control.CurrentIsPassword()?.as_bool() {
            return Ok(Err("that is a password box: click it and use type".into()));
        }
        if let Some(toggle) = pattern(control, uia::UIA_TogglePatternId) {
            return switch(&toggle, value);
        }
        let item =
            pattern::<IUIAutomationSelectionItemPattern>(control, uia::UIA_SelectionItemPatternId);
        if let Some(item) = item {
            item.Select()?;
            let chosen = || item.CurrentIsSelected().is_ok_and(|yes| yes.as_bool());
            return Ok(match soon(chosen) {
                true => Ok(Left::Nothing("selected".into())),
                false => Err("it didn't stay selected: click it".into()),
            });
        }
        if is_list(control) {
            return choose(ui, front, control, value);
        }
        if is_slider(control) {
            return slide(control, value);
        }
        if let Some(day) = date_here(value, &short_date()).filter(|_| is_date(control)) {
            let r = control.CurrentBoundingRectangle()?;
            let first = (r.left + (r.bottom - r.top) / 3, (r.top + r.bottom) / 2);
            let parts = parts(day, &short_date()).into_iter().enumerate();
            let parts = parts.map(|(i, text)| Part {
                at: (i == 0).then_some(first),
                text: Some(text),
            });
            return Ok(Ok(Left::Parts(parts.collect(), day.to_string())));
        }
        let range =
            pattern::<IUIAutomationRangeValuePattern>(control, uia::UIA_RangeValuePatternId);
        if let Some(range) = range.filter(|r| r.CurrentIsReadOnly().is_ok_and(|no| !no.as_bool())) {
            return count(&range, value);
        }
        if let Some(left) = write_in(control)? {
            return Ok(Ok(left));
        }
        let Some(field) = value_of(control) else {
            return Ok(Err(
                "it can't be set from here: click it and use the keys".into()
            ));
        };
        if let Some(left) = moment(ui, control, value)? {
            return Ok(Ok(left));
        }
        field.SetValue(&BSTR::from(value))?;
        let there = |now: BSTR| holds(&now.to_string(), value);
        let set = soon(|| field.CurrentValue().is_ok_and(there));
        let now = field.CurrentValue()?.to_string();
        Ok(match set {
            true => Ok(Left::Nothing(now)),
            false => Err(format!("it didn't take that and reads {now:?}")),
        })
    }
}

/// A browser says it did something before the page has.
fn soon(there: impl Fn() -> bool) -> bool {
    let until = Instant::now() + COMES;
    while !there() {
        if Instant::now() >= until {
            return false;
        }
        std::thread::sleep(AGAIN);
    }
    true
}

fn count(range: &IUIAutomationRangeValuePattern, value: &str) -> Told<Left> {
    // SAFETY: plain calls on live interfaces.
    unsafe {
        let (least, most) = (range.CurrentMinimum()?, range.CurrentMaximum()?);
        let Some(number) = number(value, least, most) else {
            return Ok(Err(format!("it takes a number from {least} to {most}")));
        };
        if !(least..=most).contains(&number) {
            return Ok(Err(format!("it only goes from {least} to {most}")));
        }
        range.SetValue(number)?;
        let near = range.CurrentSmallChange()?.max(0.5);
        let there = |now: f64| (now - number).abs() <= near;
        let set = soon(|| range.CurrentValue().is_ok_and(there));
        let now = range.CurrentValue()?;
        Ok(match set {
            true => Ok(Left::Nothing(format!("{now} ({least} to {most})"))),
            false => Err(format!(
                "it stayed at {now}: click it and use the arrow keys"
            )),
        })
    }
}

/// Puts the keyboard into a text box, with all that is in it selected.
fn write_in(control: &Element) -> Result<Option<Left>> {
    if !takes_text(control).unwrap_or(false) {
        return Ok(None);
    }
    let text = pattern::<IUIAutomationTextPattern>(control, uia::UIA_TextPatternId);
    // SAFETY: plain calls on live interfaces.
    unsafe {
        match text {
            Some(text) => {
                control.SetFocus()?;
                text.DocumentRange()?.Select()?;
            }
            None if is_text_box(control) => {
                control.SetFocus()?;
                select(control, 0, -1);
            }
            None => return Ok(None),
        }
    }
    Ok(Some(Left::Text))
}

fn switch(toggle: &IUIAutomationTogglePattern, value: &str) -> Told<Left> {
    let Some(on) = on_off(value) else {
        return Ok(Err(
            "it is a tick box or a switch: set it to on or off".into()
        ));
    };
    let wanted = if on {
        uia::ToggleState_On
    } else {
        uia::ToggleState_Off
    };
    // SAFETY: plain calls; a third state is passed on the way.
    unsafe {
        for _ in 0..3 {
            if toggle.CurrentToggleState()? == wanted {
                return Ok(Ok(Left::Nothing(if on { "on" } else { "off" }.into())));
            }
            let before = toggle.CurrentToggleState()?;
            toggle.Toggle()?;
            soon(|| toggle.CurrentToggleState().is_ok_and(|now| now != before));
        }
    }
    Ok(Err("it doesn't stay that way: click it".into()))
}

#[path = "set_list_windows.rs"]
mod list;
use list::choose;
#[path = "set_find_windows.rs"]
mod finding;
use finding::find;
#[path = "set_classic_windows.rs"]
mod classic;
use classic::{class, is_date, is_slider, legacy_value, short_date, slide};
#[path = "set_moment_windows.rs"]
mod moments;
pub(in super::super) use classic::{is_text_box, select};
use moments::moment;
pub(super) use moments::says_moment;
