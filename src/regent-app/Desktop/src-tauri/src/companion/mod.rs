//! Regent anywhere (plan D): hold left Ctrl + left Alt in any app to talk.
//! Emits a `companion` event ("ready", "listen", "send", …) to the App's
//! windows; the overlay page does the listening and the drawing.
mod focus;
mod hit;
mod hold;
mod hook;

use std::sync::atomic::Ordering;

pub use hit::let_through;
pub use hold::Cue;
pub use hook::start;

/// The App's setting: hold to talk on or off.
#[tauri::command]
pub fn set_companion(enabled: bool) {
    hook::ENABLED.store(enabled, Ordering::Relaxed);
}

/// Whether this App may listen for "Hey Regent": Regent anywhere is on, and
/// no other copy of Regent that is open has the keys (both would answer).
#[tauri::command]
pub fn companion_can_wake() -> bool {
    hook::ENABLED.load(Ordering::Relaxed) && hook::OWNER.load(Ordering::Relaxed)
}

/// The overlay page heard "Hey Regent": open as Ctrl + Alt does.
#[tauri::command(async)]
pub fn companion_wake(window: tauri::WebviewWindow) -> bool {
    use tauri::Manager;
    let ours = window.label() == crate::overlay::LABEL && companion_can_wake();
    if ours {
        crate::overlay::companion_cue(window.app_handle(), Cue::Wake);
    }
    ours
}

/// The pill's close button moved, appeared or went: the overlay takes
/// clicks only over it.
#[tauri::command]
pub fn companion_hit(rect: Option<hit::Rect>) {
    hit::set_rect(rect);
}

/// The typed question went, or was dropped: the keyboard goes back to the
/// app the owner was in.
#[tauri::command]
pub fn companion_typed(app: tauri::AppHandle) {
    focus::give_back(&app);
}

/// Lend the keyboard only once the overlay has rendered its text input.
/// A rejected hotkey (consent or permission card) must not steal focus.
#[tauri::command]
pub fn companion_typing(window: tauri::WebviewWindow) -> Result<(), String> {
    use tauri::Manager;
    if window.label() != crate::overlay::LABEL {
        return Err("Typing belongs to the Everywhere window".into());
    }
    focus::take(window.app_handle());
    window.set_focus().map_err(|e| e.to_string())
}
