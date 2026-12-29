//! The Create kit: base styles and small animation helpers that every project
//! gets as `kit/regent.css` and `kit/regent.js`. A page links them like any
//! local file, so they work offline and are inlined by the HTML export. They
//! are Regent's own (MIT), plus the Archivo font under its own SIL OFL 1.1.

use std::path::Path;

pub const CSS: &str = include_str!("kit/regent.css");
pub const JS: &str = include_str!("kit/regent.js");
/// The default face (Archivo, SIL OFL 1.1) and its licence, which travels with it.
const FONT: &[u8] = include_bytes!("kit/archivo.woff2");
const FONT_LICENCE: &str = include_str!("kit/OFL-archivo.txt");

/// Writes (or refreshes) the kit inside a project folder.
pub fn install(project_dir: &Path) -> std::io::Result<()> {
    let kit = project_dir.join("kit");
    std::fs::create_dir_all(&kit)?;
    std::fs::write(kit.join("regent.css"), CSS)?;
    std::fs::write(kit.join("archivo.woff2"), FONT)?;
    std::fs::write(kit.join("OFL-archivo.txt"), FONT_LICENCE)?;
    std::fs::write(kit.join("regent.js"), JS)
}
