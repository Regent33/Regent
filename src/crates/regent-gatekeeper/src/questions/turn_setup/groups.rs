//! The deferred intent groups turn setup asks about. Split from
//! `turn_setup.rs` (file-size rule).

/// The deferred intent groups (plan §4.1) and the tools each would preload. A
/// deacon test holds this against `tools.deferred`: no deferred tool ungrouped.
pub const GROUPS: &[(&str, &str, &[&str])] = &[
    (
        "documents",
        "needs reading or creating a Word, PowerPoint, Excel, or PDF file",
        &["read_document", "create_document"],
    ),
    (
        "media",
        "needs generating or analyzing an image or a video, making or editing a video file, \
        or making music or finding sounds",
        &[
            "image_generation",
            "video_generation",
            "audio_generation",
            "video_analyze",
            "render_video",
            "edit_video",
            "review_3d",
            "create_project",
            "export_project",
            "find_sounds",
        ],
    ),
    (
        "everyday",
        "needs a calculator, unit or date math, weather, sun or moon times, \
        world time, a dictionary, a QR code, or a random pick",
        &[
            "calc",
            "convert",
            "date_calc",
            "dictionary",
            "qr_code",
            "random_gen",
            "sun_moon",
            "weather",
            "world_time",
        ],
    ),
    (
        "delivery",
        "asks to send a file or a message somewhere",
        &["send_file", "send_message"],
    ),
    (
        "app_control",
        "asks to control an app (play, pause, open, switch, or close it), or to see a picture, \
        GIF, video or 3D model of something",
        // Together because calls always list both: nothing to load there.
        &["control_app", "show_media"],
    ),
    (
        "planning",
        "asks to track tasks, set a reminder, do something later or again and again, or hand work to \
        a helper agent",
        &["kanban", "reminder", "schedule_task", "delegate_task"],
    ),
    (
        "code",
        "asks to build, change, check or explain code: a program, a web page or a web app",
        &["code_map", "try_page"],
    ),
    (
        "settings",
        "asks to change Regent's own keys, persona, or skills, or to set up a developer tool",
        &[
            "manage_keys",
            "update_persona",
            "read_persona",
            "skill_manage",
            "setup_rea",
            "setup_ffmpeg",
            "setup_matting",
            "setup_sounds",
        ],
    ),
];
