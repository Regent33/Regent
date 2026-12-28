//! Moving and resizing a real window, and where a hand can take hold of its
//! edge. A window of the test's own, on a desktop of its own.
//!
//! `#[ignore]`d, and it refuses to run on the desktop someone is using:
//! `REGENT_TEST_DESKTOP=1` says it was started on its own (CreateDesktop).
#![cfg(windows)]

use regent_tools::domain::placing::{Place, edge};
use regent_tools::domain::pointing::Rect;
use regent_tools::infra::computer_use::{Action, ComputerBackend, PowerShellBackend};
use std::ffi::c_void;
use std::os::windows::process::CommandExt;
use std::process::{Child, Command};
use std::time::{Duration, Instant};

#[repr(C)]
#[derive(Debug, Default, Clone, Copy, PartialEq)]
struct Edges {
    left: i32,
    top: i32,
    right: i32,
    bottom: i32,
}

#[link(name = "user32")]
unsafe extern "system" {
    fn SetThreadDpiAwarenessContext(context: isize) -> isize;
    fn SystemParametersInfoW(what: u32, n: u32, out: *mut c_void, how: u32) -> i32;
    fn SendMessageW(window: isize, message: u32, w: usize, l: isize) -> isize;
}
#[link(name = "dwmapi")]
unsafe extern "system" {
    fn DwmGetWindowAttribute(window: isize, what: u32, out: *mut c_void, size: u32) -> i32;
}

struct Kill(Child);
impl Drop for Kill {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

fn aware<T>(look: impl FnOnce() -> T) -> T {
    // SAFETY: this thread only, and put back.
    unsafe {
        let before = SetThreadDpiAwarenessContext(-4);
        let out = look();
        SetThreadDpiAwarenessContext(before);
        out
    }
}

/// What is seen of a window, asked of Windows by the test itself.
fn seen(window: isize) -> Edges {
    let mut edges = Edges::default();
    // SAFETY: an owned out-buffer of the stated size.
    aware(|| unsafe { DwmGetWindowAttribute(window, 9, (&raw mut edges).cast(), 16) });
    edges
}

/// What a hand would take hold of at a point: 11 is the right edge, 15 the
/// bottom one, 17 the corner between them, 2 the title.
fn held_at(window: isize, x: i32, y: i32) -> isize {
    let place = (y as u16 as isize) << 16 | x as u16 as isize;
    // SAFETY: a question that carries no pointer.
    aware(|| unsafe { SendMessageW(window, 0x84, 0, place) })
}

#[tokio::test(flavor = "multi_thread")]
#[ignore = "needs a desktop of its own"]
async fn a_window_goes_where_it_is_told() {
    if std::env::var_os("REGENT_TEST_DESKTOP").is_none() {
        return;
    }
    let dir = tempfile::tempdir().unwrap();
    let script = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/test_copy.ps1");
    let child = Command::new("powershell")
        .args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-File", script])
        .args(["-Seconds", "60", "-Folder"])
        .arg(dir.path())
        .creation_flags(0x0800_0000)
        .spawn()
        .unwrap();
    let _window = Kill(child);
    let places = dir.path().join("places.json");
    while !places.exists() {
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    let places: serde_json::Value =
        serde_json::from_slice(&std::fs::read(places).unwrap()).unwrap();
    let id = places["window"].as_i64().unwrap();
    let window = id as isize;
    tokio::time::sleep(Duration::from_millis(500)).await;

    let mut work = Edges::default();
    // SAFETY: SPI_GETWORKAREA fills one rectangle.
    aware(|| unsafe { SystemParametersInfoW(0x30, 0, (&raw mut work).cast(), 0) });
    let (wide, high) = (work.right - work.left, work.bottom - work.top);
    let hand = PowerShellBackend::default();
    let place = async |words: &str| {
        let to = Place::named(words).unwrap();
        let began = Instant::now();
        let window_id = id;
        let done = hand.act(&Action::Place { window_id, to }).await;
        let ms = began.elapsed().as_millis();
        println!("{words:<14}{ms:>5} ms  {:?}", done.map(|out| out.note));
        seen(window)
    };
    let near = |a: Edges, b: Edges| {
        let pairs = [
            (a.left, b.left),
            (a.top, b.top),
            (a.right, b.right),
            (a.bottom, b.bottom),
        ];
        assert!(
            pairs.iter().all(|(a, b)| a.abs_diff(*b) <= 3),
            "{a:?} {b:?}"
        );
    };
    let first = seen(window);
    let left_half = Edges {
        right: work.left + wide / 2,
        ..work
    };
    near(place("left half").await, left_half);
    let corner = Edges {
        left: work.left + wide / 2,
        top: work.top + high / 2,
        ..work
    };
    near(place("bottom right").await, corner);
    let small = place("800x600").await;
    assert_eq!(
        (small.right - small.left, small.bottom - small.top),
        (800, 600)
    );
    let smaller = place("smaller").await;
    assert_eq!(smaller.right - smaller.left, 640);
    // From as large as the screen, and from the taskbar.
    for large in [true, false] {
        let window_id = id;
        hand.act(&Action::Resize { window_id, large })
            .await
            .unwrap();
        near(place("left half").await, left_half);
    }
    let back = Place::At {
        at: Some((first.left, first.top)),
        size: Some((first.right - first.left, first.bottom - first.top)),
    };
    let window_id = id;
    hand.act(&Action::Place {
        window_id,
        to: back,
    })
    .await
    .unwrap();
    near(seen(window), first);

    let e = seen(window);
    let (mid_x, mid_y) = ((e.left + e.right) / 2, (e.top + e.bottom) / 2);
    let across: Vec<_> = (-8..12)
        .map(|d| held_at(window, e.right + d, mid_y))
        .collect();
    let down: Vec<_> = (-8..12)
        .map(|d| held_at(window, mid_x, e.bottom + d))
        .collect();
    println!("right edge, from 8 px inside: {across:?}");
    println!("bottom edge, from 8 px inside: {down:?}");
    // Where a drag that is a few pixels off is made to start.
    let now = Rect {
        x: e.left,
        y: e.top,
        width: e.right - e.left,
        height: e.bottom - e.top,
    };
    for (at, part) in [
        ((e.right - 5, mid_y), 11),
        ((e.left + 4, mid_y), 10),
        ((mid_x, e.bottom - 4), 15),
        ((e.right - 4, e.bottom - 4), 17),
        ((e.left + 4, e.bottom - 4), 16),
    ] {
        assert!(held_at(window, at.0, at.1) < 10, "not the edge by itself");
        let (x, y) = edge(&now, at).unwrap();
        assert_eq!(held_at(window, x, y), part, "{at:?}");
    }
}
