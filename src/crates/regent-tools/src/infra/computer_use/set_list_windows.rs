//! One choice of a drop-down list, by its name.

use super::*;
use windows::Win32::System::Variant::VARIANT;

/// A list opens within this, or never says what is in it.
const OPENS: Duration = Duration::from_millis(300);

pub(super) fn choose(ui: &IUIAutomation, front: isize, list: &Element, value: &str) -> Told<Left> {
    let now = || says(list);
    if now().is_some_and(|now| same(&now) == same(value)) {
        return Ok(Ok(Left::Nothing(format!("{value:?}, as it was"))));
    }
    let opens =
        pattern::<IUIAutomationExpandCollapsePattern>(list, uia::UIA_ExpandCollapsePatternId);
    // SAFETY: plain calls on live interfaces.
    unsafe {
        // Opening what is open is an error (Chrome, 2026-12-28).
        let open = uia::ExpandCollapseState_Expanded;
        if let Some(opens) = &opens
            && opens.CurrentExpandCollapseState()? != open
        {
            opens.Expand()?;
        }
        let began = Instant::now();
        let (mut names, mut found) = (Vec::new(), None);
        while found.is_none() && began.elapsed() < OPENS {
            let choices = choices(ui, front, list)?;
            names = choices.iter().map(|(name, _)| name.clone()).collect();
            names.dedup();
            // The one of that name, or the only one with it in its name.
            let meant = meant(&names, value).cloned();
            found = meant.and_then(|m| choices.into_iter().find(|(name, _)| *name == m));
            if found.is_none() {
                std::thread::sleep(AGAIN);
            }
        }
        let shut = || opens.as_ref().map(|opens| opens.Collapse());
        let Some((name, choice)) = found else {
            shut();
            // What is only offered to who writes there can be left: a new name
            // for a file, in the box that lists the old ones.
            let edit = VARIANT::from(uia::UIA_EditControlTypeId.0);
            let edit = ui.CreatePropertyCondition(uia::UIA_ControlTypePropertyId, &edit)?;
            let within = list.FindFirst(uia::TreeScope_Descendants, &edit).ok();
            for text_box in [Some(list.clone()), within].into_iter().flatten() {
                if let Some(left) = write_in(&text_box)? {
                    return Ok(Ok(left));
                }
            }
            if !names.is_empty() {
                names.truncate(SHOWN);
                let names = names.join(", ");
                return Ok(Err(format!("it has no {value:?}. It has: {names}")));
            }
            // It only says that it is a list: it goes to what is typed.
            list.SetFocus()?;
            return Ok(Ok(Left::Letters));
        };
        let item =
            pattern::<IUIAutomationSelectionItemPattern>(&choice, uia::UIA_SelectionItemPatternId);
        let press = pattern::<IUIAutomationInvokePattern>(&choice, uia::UIA_InvokePatternId);
        // Some only light up when they are selected, and are taken when pressed.
        let was = now();
        let taken = |now: String| {
            // "Ben Cruz, ben@example.com" may leave the address alone there.
            let kept = !same(&now).is_empty() && same(&name).contains(&same(&now));
            same(&now) == same(&name) || (kept && Some(&now) != was.as_ref())
        };
        let ways: [&dyn Fn() -> Option<Result<()>>; 2] =
            [&|| item.as_ref().map(|item| item.Select()), &|| {
                press.as_ref().map(|press| press.Invoke())
            }];
        for way in ways {
            let Some(done) = way() else { continue };
            done?;
            if soon(|| now().is_some_and(taken)) {
                shut();
                return Ok(Ok(Left::Nothing(format!("{name:?}"))));
            }
        }
        shut();
        Ok(Err(format!(
            "{name:?} was chosen, but it reads {:?}",
            now().unwrap_or_default()
        )))
    }
}

fn meant<'a>(names: &'a [String], value: &str) -> Option<&'a String> {
    let exact = names.iter().find(|name| same(name) == same(value));
    exact.or_else(|| {
        let mut close = names.iter().filter(|name| in_whole_words(name, value));
        close.next().filter(|_| close.next().is_none())
    })
}

/// In the list itself, or in one that opened beside it.
fn choices(ui: &IUIAutomation, front: isize, list: &Element) -> Result<Vec<(String, Element)>> {
    // SAFETY: plain calls on live interfaces.
    unsafe {
        let kind = VARIANT::from(uia::UIA_ListItemControlTypeId.0);
        let kind = ui.CreatePropertyCondition(uia::UIA_ControlTypePropertyId, &kind)?;
        let mut all = Vec::new();
        let within = [list.clone()].into_iter().chain(
            popups_of(front)
                .into_iter()
                .chain([front])
                .filter_map(|w| element(ui, w).ok()),
        );
        for place in within {
            let found = place.FindAll(uia::TreeScope_Descendants, &kind)?;
            for i in 0..found.Length()? {
                let one = found.GetElement(i)?;
                all.push((one.CurrentName()?.to_string(), one));
            }
            if !all.is_empty() {
                break;
            }
        }
        Ok(all)
    }
}
