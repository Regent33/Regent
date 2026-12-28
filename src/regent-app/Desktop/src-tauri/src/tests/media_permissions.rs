//! The origin check behind the mic/camera auto-allow.

use super::is_app_origin;

#[test]
fn regents_own_origins_are_allowed() {
    for uri in [
        "http://tauri.localhost/",
        "http://tauri.localhost",
        "https://tauri.localhost/settings?tab=voice",
        "tauri://localhost/index.html",
        "HTTP://TAURI.LOCALHOST/",
    ] {
        assert!(is_app_origin(uri, false), "{uri}");
    }
}

#[test]
fn the_dev_server_counts_only_in_a_debug_build() {
    assert!(is_app_origin("http://localhost:3000/", true));
    assert!(!is_app_origin("http://localhost:3000/", false));
}

#[test]
fn look_alikes_and_other_origins_are_not_allowed() {
    for uri in [
        "https://www.youtube-nocookie.com/embed/x",
        "http://tauri.localhost@evil.example/",
        "http://tauri.localhost.evil.example/",
        "http://evil.example/?u=http://tauri.localhost",
        "http://tauri.localhost:8080/",
        "http://localhost:3001/",
        "tauri.localhost",
        "",
    ] {
        assert!(!is_app_origin(uri, true), "{uri}");
    }
}
