//! The live sync test's helpers: the test window, its log, UI Automation, and
//! the owner's vision route.

use regent_deacon::{ProviderKind, export_vision_route, load_config};
use regent_tools::domain::contracts::ToolExecutor;
use regent_tools::domain::entities::ToolContext;
use regent_tools::infra::computer_use::ComputerUseTool;
use regent_tools::infra::screen::DesktopEyes;
use regent_tools::infra::screen::point_at::Eyes;
use serde_json::Value;
use std::path::{Path, PathBuf};
use std::process::Child;
use std::time::Duration;

#[link(name = "user32")]
unsafe extern "system" {
    fn GetForegroundWindow() -> isize;
    fn GetWindowTextW(hwnd: isize, buf: *mut u16, max: i32) -> i32;
}

/// The title of the window in front.
pub fn front_title() -> String {
    let mut buf = [0u16; 256];
    // SAFETY: plain Win32 call with an owned buffer.
    let n = unsafe { GetWindowTextW(GetForegroundWindow(), buf.as_mut_ptr(), 256) };
    String::from_utf16_lossy(&buf[..n.max(0) as usize])
}

/// The test window's process, killed when the test ends however it ends.
pub struct Fixture(pub Child);
impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = self.0.kill();
    }
}

pub fn words(log: &Path) -> Vec<String> {
    std::fs::read_to_string(log)
        .unwrap_or_default()
        .lines()
        .map(|l| l.trim().to_owned())
        .filter(|l| !l.is_empty())
        .collect()
}

/// Waits for the log to hold more than `before` words; the newest one.
pub async fn next_word(log: &Path, before: usize) -> Option<String> {
    for _ in 0..30 {
        let all = words(log);
        if all.len() > before {
            return all.last().cloned();
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    None
}

/// The window's `left top width height`, once the fixture has shown it.
pub async fn window_bounds(log: &Path) -> [i32; 4] {
    let geom = PathBuf::from(format!("{}.geom", log.display()));
    for _ in 0..100 {
        if let Ok(text) = std::fs::read_to_string(&geom) {
            let n: Vec<i32> = text
                .split_whitespace()
                .filter_map(|v| v.parse().ok())
                .collect();
            if let Ok(rect) = <[i32; 4]>::try_from(n) {
                return rect;
            }
        }
        tokio::time::sleep(Duration::from_millis(150)).await;
    }
    panic!("the test window never reported where it is");
}

/// The centre of the "Next" button as UI Automation sees it, in the test
/// window only: another app's "Next" is never clicked.
pub async fn button_centre(eyes: &DesktopEyes, [l, t, w, h]: [i32; 4]) -> (i32, i32) {
    let found = eyes.find("Next").await;
    let hit = found
        .iter()
        .find(|c| {
            let (x, y) = (c.rect.x + c.rect.width / 2, c.rect.y + c.rect.height / 2);
            (l..l + w).contains(&x) && (t..t + h).contains(&y)
        })
        .expect("UI Automation found no Next button in the test window");
    (
        hit.rect.x + hit.rect.width / 2,
        hit.rect.y + hit.rect.height / 2,
    )
}

pub async fn call(tool: &ComputerUseTool, ctx: &ToolContext, args: Value) -> Value {
    let raw = tool.execute(args, ctx).await.expect("the tool answers");
    serde_json::from_str(&raw).unwrap_or(Value::String(raw))
}

pub fn percentile(sorted: &[u128], p: f64) -> u128 {
    let at = ((sorted.len() as f64 - 1.0) * p).round() as usize;
    sorted.get(at).copied().unwrap_or(0)
}

/// Exports the owner's vision route the way the deacon does at boot, without
/// touching their home: config.yaml is copied into `temp` before the loader
/// reads it (it can write a migrated file), keys are merged from the real
/// home, and `REGENT_HOME` then points at `temp` for the rest of the run.
/// Only the model and the endpoint are ever printed, never a key.
pub fn export_owner_vision_route(temp: &Path) {
    let real = std::env::var_os("REGENT_HOME")
        .map(PathBuf::from)
        .or_else(|| {
            let home = std::env::var_os("USERPROFILE").or_else(|| std::env::var_os("HOME"))?;
            Some(PathBuf::from(home).join(".regent"))
        })
        .expect("REGENT_HOME, USERPROFILE or HOME");
    std::fs::copy(real.join("config.yaml"), temp.join("config.yaml"))
        .expect("the owner's config.yaml");
    // SAFETY: called first, before any task or thread reads the environment.
    // The merge reads the real home's env file; everything after it uses the
    // temp home.
    unsafe { std::env::set_var("REGENT_HOME", &real) };
    let merged = regent_tools::reload_credentials_from_dotenv();
    unsafe { std::env::set_var("REGENT_HOME", temp) };
    let cfg = load_config(temp).expect("config.yaml loads");
    let kind = ProviderKind::from_env_or(cfg.model.provider);
    let base_url = std::env::var("REGENT_BASE_URL")
        .ok()
        .or_else(|| cfg.model.base_url.clone());
    export_vision_route(
        kind,
        base_url.as_deref(),
        cfg.agents_defaults.primary.as_ref(),
        &cfg,
    );
    let set = |var: &str| std::env::var(var).ok().filter(|v| !v.trim().is_empty());
    let (Some(base), Some(model)) = (set("REGENT_VISION_BASE_URL"), set("REGENT_VISION_MODEL"))
    else {
        panic!(
            "the owner's config gives no vision route (REGENT_VISION_BASE_URL / \
             REGENT_VISION_MODEL): set agents_defaults.primary or speech.vision"
        );
    };
    println!(
        "vision route: {model} at {base}; key {}; env vars merged: {merged}",
        if set("REGENT_VISION_API_KEY").is_some() {
            "set"
        } else {
            "absent (keyless provider, or its variable is missing)"
        }
    );
}
