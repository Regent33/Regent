//! Microphone, camera and clipboard for Regent's own UI.
//!
//! Nobody answered for the page, so a `getUserMedia` call fell
//! through to WebView2's built-in prompt. That prompt remembers a "Block" per
//! origin, inside the app's WebView2 profile, and nothing in the app can show it
//! again. One mis-click and Butler and dictation were dead for good, while
//! Windows' privacy page said access was allowed.
//!
//! The same prompt came up at the first right-click and Paste: answering it took
//! the text box its place, and nothing was pasted (owner, 2026-12-29).
//!
//! The shell now allows exactly three permission kinds, microphone, camera and
//! reading the clipboard, and only for Regent's own origin. Every other kind, and every other origin
//! (the YouTube embed included), keeps WebView2's default. Windows' own privacy
//! switches still apply on top; the UI links to them when they block.

/// Whether `uri` is Regent's own UI. Tauri serves it from `http://tauri.localhost`
/// on Windows (`https://` with `useHttpsScheme`); a debug build loads the dev
/// server. Compared on the exact origin, so `tauri.localhost@evil.example` and
/// `tauri.localhost.evil.example` are not it.
pub fn is_app_origin(uri: &str, dev: bool) -> bool {
    let Some((scheme, rest)) = uri.split_once("://") else {
        return false;
    };
    let authority = rest.split(['/', '?', '#']).next().unwrap_or_default();
    let origin = format!(
        "{}://{}",
        scheme.to_ascii_lowercase(),
        authority.to_ascii_lowercase()
    );
    match origin.as_str() {
        "http://tauri.localhost" | "https://tauri.localhost" | "tauri://localhost" => true,
        "http://localhost:3000" => dev,
        _ => false,
    }
}

/// Registers the handler on the main window's WebView2.
#[cfg(windows)]
pub fn allow_own_media(window: &tauri::WebviewWindow) {
    use webview2_com::Microsoft::Web::WebView2::Win32::{
        COREWEBVIEW2_PERMISSION_KIND, COREWEBVIEW2_PERMISSION_KIND_CAMERA,
        COREWEBVIEW2_PERMISSION_KIND_CLIPBOARD_READ, COREWEBVIEW2_PERMISSION_KIND_MICROPHONE, COREWEBVIEW2_PERMISSION_STATE_ALLOW,
    };
    use webview2_com::{take_pwstr, PermissionRequestedEventHandler};

    let registered = window.with_webview(|webview| unsafe {
        let Ok(core) = webview.controller().CoreWebView2() else {
            eprintln!("regent-desktop: no WebView2 core; mic/camera use the default prompt");
            return;
        };
        let handler = PermissionRequestedEventHandler::create(Box::new(|_, args| {
            let Some(args) = args else { return Ok(()) };
            let mut kind = COREWEBVIEW2_PERMISSION_KIND::default();
            args.PermissionKind(&mut kind)?;
            if kind != COREWEBVIEW2_PERMISSION_KIND_MICROPHONE
                && kind != COREWEBVIEW2_PERMISSION_KIND_CAMERA
                && kind != COREWEBVIEW2_PERMISSION_KIND_CLIPBOARD_READ
            {
                return Ok(());
            }
            let mut uri = Default::default();
            args.Uri(&mut uri)?;
            if is_app_origin(&take_pwstr(uri), cfg!(debug_assertions)) {
                args.SetState(COREWEBVIEW2_PERMISSION_STATE_ALLOW)?;
            }
            Ok(())
        }));
        let mut token = Default::default();
        if let Err(e) = core.add_PermissionRequested(&handler, &mut token) {
            eprintln!("regent-desktop: mic/camera handler not registered: {e}");
        }
    });
    if let Err(e) = registered {
        eprintln!("regent-desktop: mic/camera handler not registered: {e}");
    }
}

/// Other platforms ask their own OS-level question; nothing to bridge.
#[cfg(not(windows))]
pub fn allow_own_media(_window: &tauri::WebviewWindow) {}

#[cfg(test)]
#[path = "tests/media_permissions.rs"]
mod tests;
