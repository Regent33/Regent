//! The strip of tabs in a window: finding it, and switching one on.

use super::open_os;
use crate::infra::screen::uia::element;
use std::collections::VecDeque;
use windows::Win32::UI::Accessibility::{self as uia, IUIAutomation, IUIAutomationElement};
use windows::core::Result;

/// Parts of a window looked through for its tabs: a browser's own are near
/// the top, and the page itself is never searched.
const MOST: usize = 500;
/// What the class of a classic program's tab strip has in its name.
const CLASSIC: &str = "SysTabControl32";

pub(super) struct Tab {
    pub(super) name: String,
    pub(super) current: bool,
    pub(super) element: IUIAutomationElement,
    /// In a classic program's strip: that control, and its place there.
    classic: Option<(isize, usize)>,
}

/// The tabs of the first strip in the window, left to right.
pub(super) fn strip(ui: &IUIAutomation, window: isize) -> Result<Vec<Tab>> {
    // SAFETY: plain calls on live interfaces; the cached properties are the
    // ones asked for here.
    unsafe {
        let kept = ui.CreateCacheRequest()?;
        for property in [
            uia::UIA_NamePropertyId,
            uia::UIA_ControlTypePropertyId,
            uia::UIA_SelectionItemIsSelectedPropertyId,
        ] {
            kept.AddProperty(property)?;
        }
        let any = ui.ControlViewCondition()?;
        let mut rest = VecDeque::from([element(ui, window)?]);
        let mut looked = 0;
        while let Some(part) = rest.pop_front() {
            let Ok(children) = part.FindAllBuildCache(uia::TreeScope_Children, &any, &kept) else {
                continue;
            };
            let mut tabs = Vec::new();
            for i in 0..children.Length()? {
                let child = children.GetElement(i)?;
                let kind = child.CachedControlType()?;
                if kind == uia::UIA_TabItemControlTypeId {
                    let chosen = uia::UIA_SelectionItemIsSelectedPropertyId;
                    let chosen = child.GetCachedPropertyValue(chosen)?;
                    tabs.push(Tab {
                        name: child.CachedName()?.to_string(),
                        current: bool::try_from(&chosen).unwrap_or(false),
                        element: child,
                        classic: None,
                    });
                } else if kind != uia::UIA_DocumentControlTypeId {
                    rest.push_back(child);
                }
            }
            if !tabs.is_empty() && part.CurrentClassName()?.to_string().contains(CLASSIC) {
                let strip = part.CurrentNativeWindowHandle()?.0 as isize;
                for (nth, tab) in tabs.iter_mut().enumerate() {
                    tab.classic = Some((strip, nth));
                }
            }
            tabs.retain(|t| !t.name.is_empty());
            looked += 1;
            if !tabs.is_empty() || looked >= MOST {
                return Ok(tabs);
            }
        }
        Ok(Vec::new())
    }
}

/// Switches to `tab`, without its window coming forward.
pub(super) fn choose(tab: &Tab) -> Result<()> {
    if let Some((strip, nth)) = tab.classic {
        open_os::choose_tab(strip, nth);
        return Ok(());
    }
    // SAFETY: a plain call; a tab without the pattern is an error.
    unsafe {
        tab.element
            .GetCurrentPatternAs::<uia::IUIAutomationSelectionItemPattern>(
                uia::UIA_SelectionItemPatternId,
            )?
            .Select()
    }
}
