//! Composition helpers: explicit manifests of which executors back which
//! definitions. Registration is deliberate — never an import side effect.

use crate::application::catalog::ToolCatalog;
use crate::domain::contracts::TerminalBackend;
use crate::infra::backends::{LocalBackend, terminal_backend_from_env};
use crate::infra::{
    apply_patch, camera, code_map, computer_use, control_app, create_document, everyday, file_edit,
    files, glob, ls, open_url, play, read_document, search, show_media, terminal, time_tool,
    video_analyze, vision_analyze, web_search,
};
use regent_kernel::RegentError;
use std::sync::Arc;

/// The default core toolset (the "narrow waist" — every entry here is paid
/// for on every API call, so additions go up the Footprint Ladder first).
///
/// Uses the host `local` terminal backend; composition roots that serve
/// untrusted input should prefer [`core_catalog_from_env`] so
/// `REGENT_TERMINAL_BACKEND`/`REGENT_SANDBOX` take effect.
#[must_use]
pub fn core_catalog() -> ToolCatalog {
    core_catalog_with_terminal(Arc::new(LocalBackend))
}

/// Core toolset with the terminal backend selected from the environment
/// (`REGENT_TERMINAL_BACKEND`), enforcing `REGENT_SANDBOX` (which forbids the
/// host `local` backend). This is the wiring that makes the docker/ssh/sandbox
/// backends actually reachable.
pub fn core_catalog_from_env() -> Result<ToolCatalog, RegentError> {
    Ok(core_catalog_with_terminal(terminal_backend_from_env()?))
}

/// Core toolset with a chosen terminal backend (docker/ssh sandboxes).
#[must_use]
pub fn core_catalog_with_terminal(backend: Arc<dyn TerminalBackend>) -> ToolCatalog {
    let mut catalog = ToolCatalog::new();
    // Registration of built-ins cannot collide; expect() documents that.
    catalog
        .register(
            terminal::definition(),
            Arc::new(terminal::TerminalTool::with_backend(Arc::clone(&backend))),
        )
        .expect("core tool 'terminal' registers once");
    catalog
        .register(files::read_definition(), Arc::new(files::ReadFileTool))
        .expect("core tool 'read_file' registers once");
    read_document::register_read_document_tool(&mut catalog)
        .expect("core tool 'read_document' registers once");
    catalog
        .register(files::write_definition(), Arc::new(files::WriteFileTool))
        .expect("core tool 'write_file' registers once");
    catalog
        .register(file_edit::definition(), Arc::new(file_edit::FileEditTool))
        .expect("core tool 'file_edit' registers once");
    catalog
        .register(
            apply_patch::definition(),
            Arc::new(apply_patch::ApplyPatchTool),
        )
        .expect("core tool 'apply_patch' registers once");
    catalog
        .register(search::definition(), Arc::new(search::SearchFilesTool))
        .expect("core tool 'search_files' registers once");
    catalog
        .register(glob::definition(), Arc::new(glob::GlobTool))
        .expect("core tool 'glob' registers once");
    catalog
        .register(
            code_map::definition(),
            Arc::new(code_map::CodeMapTool::default()),
        )
        .expect("core tool 'code_map' registers once");
    catalog
        .register(ls::definition(), Arc::new(ls::LsTool))
        .expect("core tool 'ls' registers once");
    catalog
        .register(
            time_tool::definition(),
            Arc::new(time_tool::CurrentTimeTool),
        )
        .expect("core tool 'current_time' registers once");
    catalog
        .register(
            web_search::search_definition(),
            Arc::new(web_search::WebSearchTool),
        )
        .expect("core tool 'web_search' registers once");
    catalog
        .register(
            web_search::fetch_definition(),
            Arc::new(web_search::WebFetchTool),
        )
        .expect("core tool 'web_fetch' registers once");
    catalog
        .register(
            vision_analyze::definition(),
            Arc::new(vision_analyze::VisionAnalyzeTool),
        )
        .expect("core tool 'vision_analyze' registers once");
    camera::register_camera_tool(&mut catalog).expect("core tool 'camera_capture' registers once");
    crate::infra::screen::register_point_tool(&mut catalog)
        .expect("core tool 'point_at' registers once");
    crate::infra::generation::register_generation_tools(&mut catalog)
        .expect("the generation tools register once");
    catalog
        .register(
            video_analyze::definition(),
            Arc::new(video_analyze::VideoAnalyzeTool),
        )
        .expect("core tool 'video_analyze' registers once");
    // High-privilege desktop control — only present when explicitly enabled
    // (REGENT_COMPUTER_USE=1); every mutating action is approval-gated.
    if computer_use::is_enabled() {
        catalog
            .register(
                computer_use::definition(),
                Arc::new(computer_use::ComputerUseTool::new(
                    computer_use::default_backend(),
                    Arc::new(crate::infra::screen::DesktopEyes),
                )),
            )
            .expect("core tool 'computer_use' registers once");
    }
    catalog
        .register(
            control_app::definition(),
            Arc::new(control_app::ControlAppTool),
        )
        .expect("core tool 'control_app' registers once");
    catalog
        .register(play::definition(), Arc::new(play::PlayTool))
        .expect("core tool 'play' registers once");
    catalog
        .register(
            show_media::definition(),
            Arc::new(show_media::ShowMediaTool),
        )
        .expect("core tool 'show_media' registers once");
    catalog
        .register(open_url::definition(), Arc::new(open_url::OpenUrlTool))
        .expect("core tool 'open_url' registers once");
    // Document generation + the everyday toolset. Both ship in the deacon's
    // default `tools.deferred` list (narrow-waist discipline: their schemas
    // cost nothing until `load_tools` pulls one in).
    create_document::register_create_document_tool(&mut catalog)
        .expect("tool 'create_document' registers once");
    everyday::register_everyday_tools(&mut catalog).expect("everyday tools register once");
    // Approval-gated install of the REA CLI; deferred in the deacon like the
    // rest of the rarely-used tools.
    crate::infra::rea_setup::register_rea_setup_tool(&mut catalog)
        .expect("tool 'setup_rea' registers once");
    // Render and edit video through regent-media; deferred in the deacon.
    crate::infra::video::register_video_tools(&mut catalog).expect("video tools register once");
    // Look at a 3D file from all sides; deferred too.
    crate::infra::try_page::register(&mut catalog, backend)
        .expect("tool 'try_page' registers once");
    crate::infra::review_3d::register(&mut catalog).expect("tool 'review_3d' registers once");
    // Make and export Regent Create projects; deferred in the deacon too.
    crate::infra::create::register_create_tools(&mut catalog).expect("create tools register once");
    catalog
}
