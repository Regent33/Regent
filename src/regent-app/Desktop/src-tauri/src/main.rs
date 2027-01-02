// Prevents an extra console window on Windows in release — the shell owns a
// hidden deacon and must never flash its own console either.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    // Setup asks once, so that a virus scanner has seen the program before you
    // open it. No window, and nothing of an App that is open.
    if std::env::args().nth(1).as_deref() == Some("--version") {
        println!("Regent {}", env!("CARGO_PKG_VERSION"));
        return;
    }
    regent_desktop_lib::run();
}
