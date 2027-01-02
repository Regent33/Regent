//! `render_video`, `edit_video`, `setup_ffmpeg` and `setup_matting`: the
//! model-facing side of the `regent-media` engine. All are deferred by
//! default in the deacon.

mod download;
mod edit_tool;
mod ffmpeg_setup;
mod matting_setup;
pub(crate) mod paths;
mod pinned;
mod render_tool;
mod sound;

use crate::application::catalog::ToolCatalog;
use regent_kernel::RegentError;
use std::sync::Arc;

pub(crate) use download::{Fetcher, Http, stream_to};
pub use ffmpeg_setup::{FFMPEG_SHA256, FFMPEG_VERSION};
pub(crate) use pinned::{Pin, fetch_pinned, refuse_untrusted};
pub(crate) use sound::add_sound;

/// A file's SHA-256, upper-case hex, for tests that pin a fixture.
#[cfg(test)]
pub(crate) fn sha256_of(path: &std::path::Path) -> String {
    ffmpeg_setup::sha256_hex(path).expect("a readable file")
}

/// Registers the video tools on the catalog.
pub fn register_video_tools(catalog: &mut ToolCatalog) -> Result<(), RegentError> {
    catalog.register(
        render_tool::definition(),
        Arc::new(render_tool::RenderVideoTool),
    )?;
    catalog.register(edit_tool::definition(), Arc::new(edit_tool::EditVideoTool))?;
    catalog.register(
        ffmpeg_setup::definition(),
        Arc::new(ffmpeg_setup::SetupFfmpegTool::real()),
    )?;
    catalog.register(
        matting_setup::definition(),
        Arc::new(matting_setup::SetupMattingTool::real()),
    )
}

#[cfg(test)]
#[path = "../tests/matting_setup.rs"]
mod matting_tests;
#[cfg(test)]
#[path = "../tests/ffmpeg_setup.rs"]
mod setup_tests;
#[cfg(test)]
#[path = "../tests/video_tools.rs"]
mod tests;
