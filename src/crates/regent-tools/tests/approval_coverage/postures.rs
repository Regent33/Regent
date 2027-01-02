//! Every core tool's approval posture, the table `approval_coverage` checks
//! against what `core_catalog()` registers. Split out of that file (file-size
//! rule); no behaviour change.

/// Every tool `core_catalog()` registers, classified by whether it consults the
/// approval gate. A tool added or renamed without a decision fails this test —
/// that is the entire point. `false` is not an accusation; it records that the
/// tool runs unprompted, which is a choice someone has to have made on purpose.
pub(crate) const GATED: &[&str] = &[
    "terminal",      // only when detect_dangerous_command matches
    "control_app",   // every action
    "computer_use",  // mutating actions (registered only with REGENT_COMPUTER_USE=1)
    "setup_rea",     // every install or upgrade, naming the exact version first
    "setup_ffmpeg",  // every download, naming the URL, version and hash first
    "setup_matting", // the cut-out model: URL, size, hash and licence first
    "setup_sounds",  // the CC0 sound pack: URL, size, hash and licence first
    // Every paid request, naming provider, model and cost; Auto mode never answers.
    // A free one, on the owner's own computer, asks the ordinary way.
    "image_generation",
    "video_generation",
    "audio_generation",
];

pub(crate) const UNGATED: &[&str] = &[
    // Read-only.
    "read_file",
    "read_document",
    "search_files",
    "code_map",
    "glob",
    "ls",
    "current_time",
    "web_search",
    "web_fetch",
    "vision_analyze",
    "video_analyze",
    "find_sounds", // searches the installed sound pack
    "camera_capture",
    // Reads the screen only while the owner shares it (Butler's Share
    // screen marker); never in a chat-platform session. Moves nothing.
    "point_at",
    "show_media", // a public search; opens a window only in the owner's own App
    // Everyday toolset — pure computation or a read-only third-party lookup.
    "calc",
    "convert",
    "date_calc",
    "dictionary",
    "qr_code",
    "random_gen",
    "reminder",
    "sun_moon",
    "weather",
    "world_time",
    // MUTATING AND UNGATED. Each of these writes to the workspace or acts
    // outward without ever reaching the approval handler.
    "write_file",
    "file_edit",
    "apply_patch",
    "create_document",
    // New files only (artifacts/video), reads through the path jail.
    "render_video",
    "edit_video",
    // Reads a .blend through the jail, in a Blender of its own; writes one picture beside it.
    "review_3d",
    // Starts its server through the terminal tool, with all that one asks about.
    "try_page",
    // Projects in the session's own store (the owner's artifacts/create, a chat
    // platform's artifacts/chat/create); an edit keeps what it replaces.
    "create_project",
    "export_project",
    "open_url",
    "play",
];
