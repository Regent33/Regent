//! Regent Desktop — the Tauri shell. It spawns `regent-deacon` (the agent
//! backend) as a hidden child and bridges its newline-delimited JSON-RPC 2.0
//! stdio to the webview via one typed `invoke` command plus `deacon-event`
//! Tauri events. No agent logic lives in the shell — it is a thin transport
//! bridge, the same protocol regent-cli and regent-voice-server already speak.

mod artifact_scheme;
mod capture_guard;
mod chat_paths;
mod commands;
mod companion;
mod create_path;
mod create_scheme;
mod deacon;
mod diagnostics;
mod dropped_files;
mod frost;
mod hand;
mod media_permissions;
mod overlay;
mod pointer;
#[cfg(windows)]
mod single_instance;
mod system;
mod update;
mod voice;
mod window_icon;

use tauri::{Manager, RunEvent};

// Waiting for Destroyed preserves the close guard for active jobs. A hidden
// pointer window must never keep a windowless primary instance alive.
fn should_exit(label: &str, event: &tauri::WindowEvent) -> bool {
    label == "main" && matches!(event, tauri::WindowEvent::Destroyed)
}

/// Build and run the desktop app.
pub fn run() {
    // Acquire before building any windows, hooks or engine processes.
    #[cfg(windows)]
    let primary = match single_instance::acquire() {
        Ok(Some(primary)) => primary,
        Ok(None) => return,
        Err(error) => {
            eprintln!("Regent could not request desktop activation: {error}");
            return;
        }
    };
    // `regent-create`: the Create page's read-only view of one project folder.
    // `regent-artifact`: the bytes of the files on the Artifacts page.
    artifact_scheme::register(create_scheme::register(tauri::Builder::default()))
        .manage(dropped_files::DroppedFiles::default())
        .manage(update::Updates::default())
        .on_window_event(|window, event| {
            dropped_files::on_window_event(window, event);
            window_icon::on_window_event(window, event);
            if should_exit(window.label(), event) {
                #[cfg(windows)]
                if let Some(listener) = window.app_handle().try_state::<single_instance::Listener>()
                {
                    listener.stop();
                }
                window.app_handle().exit(0);
            }
        })
        // The App calls over WebSocket, so no page or frame in it needs WebRTC,
        // and what Regent draws could send words out with it.
        .plugin(
            tauri::plugin::Builder::<tauri::Wry>::new("no-calls")
                .js_init_script_on_all_frames(create_scheme::NO_CALLS_JS)
                .build(),
        )
        // External links from chat markdown open in the system browser.
        .plugin(tauri_plugin_opener::init())
        // Native OS notification for a background turn completing (see
        // shared/infrastructure/notify.ts on the webview side).
        .plugin(tauri_plugin_notification::init())
        // Folder picker for the coding panel. Hands back a path string only —
        // the file/git work goes through the deacon bridge, not the webview.
        .plugin(tauri_plugin_dialog::init())
        .setup(move |app| {
            #[cfg(windows)]
            primary.listen(app.handle().clone())?;
            // Regent's own UI may use the mic and camera without WebView2's
            // per-origin prompt, whose remembered "Block" nothing could undo.
            if let Some(window) = app.get_webview_window("main") {
                media_permissions::allow_own_media(&window);
                // The taskbar icon at this display's own size, not one stretched image.
                window_icon::apply(&window);
                // The frosted glass, also in full screen and behind the Start menu.
                frost::keep(&window);
            }
            // Manage an unstarted bridge, then prime the deacon OFF the UI
            // thread. `block_on(spawn_deacon)` used to run here — but spawn now
            // health-probes each candidate (the multi-candidate backend-recovery
            // pass), a real round-trip that boots the deacon before returning.
            // Blocking the setup hook on it held the event loop, so the webview
            // could not even begin loading until the deacon was fully ready —
            // seconds on a cold, AV-scanned first spawn. Priming in a detached
            // task lets the window paint immediately (the BootSplash covers the
            // gap) while the deacon boots in parallel with the frontend bundle.
            // The webview's first `status.get` single-flights with this prime
            // through the state mutex, so the deacon is spawned exactly once.
            app.manage(deacon::DeaconState::unstarted());
            app.manage(pointer::PointerState::default());
            // Built now (hidden) so its page is listening before the first
            // Ctrl + Alt hold; a failure only costs the overlay.
            if let Err(e) = overlay::window(app.handle()) {
                eprintln!("[overlay] not built: {e}");
            }
            companion::start(app.handle().clone());
            update::tidy(app.handle());
            // The overlay shows in screen recordings; Regent's own captures
            // ask this to hide it while they run.
            capture_guard::start();
            hand::start(app.handle().clone());
            let handle = app.handle().clone();
            tauri::async_runtime::spawn(async move {
                let state = handle.state::<deacon::DeaconState>();
                if let Err(e) = state.client_or_respawn(&handle).await {
                    eprintln!("regent-desktop: deacon unavailable: {e}");
                }
            });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::deacon_request,
            commands::save_report,
            chat_paths::stat_chat_paths,
            chat_paths::open_chat_path,
            dropped_files::read_dropped_file,
            voice::voice_spawn,
            voice::voice_restart,
            voice::voice_call_token,
            voice::call_ducking_off,
            update::update_download,
            update::update_cancel,
            update::update_open,
            pointer::show_pointer,
            pointer::pointer_pending,
            companion::set_companion,
            companion::companion_can_wake,
            companion::companion_wake,
            companion::companion_hit,
            companion::companion_typing,
            companion::companion_typed
        ])
        .build(tauri::generate_context!())
        .expect("failed to build the Regent desktop app")
        .run(|app, event| {
            // On exit, drain the deacon (stdin EOF → bounded learning flush → kill) so a stuck
            // backend never leaves an orphaned process or hangs shutdown.
            if let RunEvent::Exit = event {
                voice::end_own();
                if let Some(state) = app.try_state::<deacon::DeaconState>() {
                    tauri::async_runtime::block_on(deacon::shutdown(&state));
                }
            }
        });
}

#[test]
fn losing_the_main_window_releases_the_activation_listener() {
    let destroyed = tauri::WindowEvent::Destroyed;
    assert!(should_exit("main", &destroyed));
    assert!(!should_exit("pointer", &destroyed));
    assert!(!should_exit("main", &tauri::WindowEvent::Focused(false)));
}
