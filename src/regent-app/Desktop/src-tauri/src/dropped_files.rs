//! OS-selected files only; this is not a general filesystem-read command.
mod store;

use std::{path::PathBuf, sync::Mutex, time::Instant};
use store::{read_bounded, DropGrants};
use tauri::{DragDropEvent, Emitter, Manager, State, WebviewWindow, Window, WindowEvent};

#[derive(Default)]
pub struct DroppedFiles(Mutex<DropGrants>);

pub fn on_window_event(window: &Window, event: &WindowEvent) {
    if window.label() != "main" {
        return;
    }
    let WindowEvent::DragDrop(event) = event else {
        return;
    };
    let payload = match event {
        DragDropEvent::Enter { .. } => serde_json::json!({ "type": "enter" }),
        DragDropEvent::Over { .. } => serde_json::json!({ "type": "over" }),
        DragDropEvent::Leave => serde_json::json!({ "type": "leave" }),
        DragDropEvent::Drop { paths, .. } => {
            let state = window.state::<DroppedFiles>();
            let Ok(mut grants) = state.0.lock() else {
                return;
            };
            grants.record(paths, Instant::now());
            serde_json::json!({ "type": "drop", "paths": paths })
        }
        _ => return,
    };
    // Emit only after the OS paths are authorized, to this window alone.
    let _ = window.emit_to(window.label(), "chat-file-drop", payload);
}

#[tauri::command]
pub async fn read_dropped_file(
    window: WebviewWindow,
    state: State<'_, DroppedFiles>,
    path: PathBuf,
) -> Result<tauri::ipc::Response, String> {
    if window.label() != "main" {
        return Err("Files may only be attached in the main window".into());
    }
    let file = state
        .0
        .lock()
        .map_err(|_| "File drop is unavailable")?
        .take(&path, Instant::now())?;
    let bytes = tauri::async_runtime::spawn_blocking(move || read_bounded(file))
        .await
        .map_err(|_| "Could not read dropped file")??;
    Ok(tauri::ipc::Response::new(bytes))
}
