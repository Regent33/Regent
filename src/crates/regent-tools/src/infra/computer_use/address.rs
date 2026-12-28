//! Where an action goes that doesn't say so itself: the window in front, the
//! one that is named, or where the user's own mouse is.

use super::foreground::Front;
use super::parse::{click_target, tab_target};
use super::windows::For;
use serde_json::Value;

/// Fills in the window of an action that names none: the one called `name`,
/// else the one in front. The model then needs no `list_windows` first, and
/// what the user calls "this window" is told apart by the computer.
pub(super) fn addressed(mut args: Value, front: &dyn Front) -> Result<Value, String> {
    at_the_mouse(&mut args, front)?;
    let action = args["action"].as_str().unwrap_or_default().to_owned();
    let what = match action.as_str() {
        "focus_window" => For::Front,
        "close_window" | "maximize" | "minimize" | "place" => For::Change,
        "select_tab" => For::NamedTab,
        "close_tab" if tab_target(&args, "close_tab").is_ok() => For::NamedTab,
        "list_tabs" | "close_tab" => For::ThisTab,
        _ => return Ok(args),
    };
    if args["window_id"].as_i64().is_some_and(|id| id != 0) {
        return Ok(args);
    }
    let name = args["name"].as_str().map(str::trim);
    let name = name.filter(|n| !n.is_empty()).map(str::to_owned);
    if name.is_none() && what == For::Front {
        return Err("focus_window needs 'name' (an open app) or window_id".into());
    }
    let of_a_tab = matches!(action.as_str(), "select_tab" | "close_tab");
    let untitled = of_a_tab && tab_target(&args, &action).is_err();
    if untitled && action == "select_tab" {
        args["target"] = name.clone().into();
    }
    let found = match front.find_window(name.as_deref(), what) {
        // Not the app the tab is in, so what the tab is called.
        Err(_) if of_a_tab && name.is_some() => {
            if untitled {
                args["target"] = name.clone().into();
            }
            front.find_window(None, For::NamedTab)?
        }
        found => found?,
    };
    if found.page && action == "close_window" {
        args["action"] = "close_tab".into();
        args["target"] = name.into();
    }
    args["window_id"] = found.id.into();
    Ok(args)
}

/// "Middle click", said while pointing with their own mouse: where that is.
/// Only for the user's own words; a model has to say where.
fn at_the_mouse(args: &mut Value, front: &dyn Front) -> Result<(), String> {
    let placed = args.get("x").is_some() || click_target(args).is_some();
    if args["action"] != "click" || placed || !super::proof::sure(args) {
        return Ok(());
    }
    let (x, y) = front.mouse().ok_or("where the mouse is can't be told")?;
    if front.holds_point(x, y) == Some(false) {
        return Err("the mouse is not over the window in front".into());
    }
    (args["x"], args["y"]) = (x.into(), y.into());
    Ok(())
}

#[cfg(test)]
#[path = "tests/address.rs"]
mod tests;
