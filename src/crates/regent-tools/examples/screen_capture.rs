//! Runnable proof for Butler Point's capture: saves one JPEG per monitor and
//! prints where each monitor sits on the virtual desktop.
//!
//!   cargo run -p regent-tools --example screen_capture -- <out-dir>

use regent_tools::infra::screen::capture::capture_monitors;

fn main() {
    let out = std::env::args().nth(1).unwrap_or_else(|| ".".into());
    let shots = capture_monitors(1366).unwrap_or_else(|e| {
        eprintln!("capture failed: {e}");
        std::process::exit(1);
    });
    for shot in shots {
        let path = std::path::Path::new(&out).join(format!("screen{}.jpg", shot.index));
        std::fs::write(&path, &shot.jpeg).expect("write the screenshot");
        println!(
            "screen{} {}x{} at ({},{}) -> {}x{} image{} {}",
            shot.index,
            shot.bounds.width,
            shot.bounds.height,
            shot.bounds.x,
            shot.bounds.y,
            shot.width,
            shot.height,
            if shot.is_cursor_screen {
                " [cursor]"
            } else {
                ""
            },
            path.display()
        );
    }
}
