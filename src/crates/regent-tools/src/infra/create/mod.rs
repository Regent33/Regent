//! `create_project`, `export_project`, `find_sounds` and `setup_sounds`: the
//! model-facing side of Regent Create. All are deferred by default; the
//! `/create` command loads the first two.

mod export_tool;
mod intake;
mod project_tool;
mod sounds;
mod sounds_setup;

use crate::application::catalog::ToolCatalog;
use crate::domain::entities::ToolContext;
use regent_kernel::RegentError;
use std::path::PathBuf;
use std::sync::Arc;

/// Registers the Create tools on the catalog.
pub fn register_create_tools(catalog: &mut ToolCatalog) -> Result<(), RegentError> {
    catalog.register(
        project_tool::definition(),
        Arc::new(project_tool::CreateProjectTool),
    )?;
    catalog.register(
        export_tool::definition(),
        Arc::new(export_tool::ExportProjectTool),
    )?;
    catalog.register(sounds::definition(), Arc::new(sounds::FindSoundsTool))?;
    catalog.register(
        sounds_setup::definition(),
        Arc::new(sounds_setup::SetupSoundsTool::real()),
    )
}

/// The session's project store: `create/` in its artifacts area, so the
/// owner's sessions use `artifacts/create` and a chat platform's use
/// `artifacts/chat/create` (critic I1). A bare test context has no artifacts
/// area and uses `<cwd>/artifacts/create`.
fn store_root(ctx: &ToolContext) -> PathBuf {
    ctx.artifacts_dir
        .clone()
        .unwrap_or_else(|| ctx.cwd.join("artifacts"))
        .join("create")
}

#[cfg(test)]
#[path = "../tests/create_chat.rs"]
mod chat_tests;
#[cfg(test)]
#[path = "../tests/create_intake.rs"]
mod intake_tests;
#[cfg(test)]
#[path = "../tests/create_poster.rs"]
mod poster_tests;
#[cfg(test)]
#[path = "../tests/create_sounds_setup.rs"]
mod sounds_setup_tests;
#[cfg(test)]
#[path = "../tests/create_sounds.rs"]
mod sounds_tests;
#[cfg(test)]
#[path = "../tests/create_tools.rs"]
mod tests;
