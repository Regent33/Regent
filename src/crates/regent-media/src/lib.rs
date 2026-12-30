//! `regent-media`: compositions (a folder with `index.html` and
//! `composition.json`), the headless browser that renders them, the encoder
//! and ffprobe. `regent-tools` wraps this in `render_video` / `edit_video`.
//!
//! Layers: `domain` is pure (models, limits, encoder arguments); `infra`
//! touches the machine (ffmpeg lookup, the browser, ffprobe).

pub mod application;
pub mod domain;
pub mod infra;

pub use domain::composition::{AudioTrack, Composition, Kind};
pub use domain::error::MediaError;
pub use infra::ffmpeg_path::{install_hint, resolve_ffmpeg, resolve_ffprobe};
