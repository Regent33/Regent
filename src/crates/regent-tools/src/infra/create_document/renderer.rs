//! Bridge to the Bun renderer sidecar (`regent __render`). We send one JSON job
//! on the child's stdin and read one JSON result — `{"ok":true,"bytes":"<b64>"}`
//! or `{"ok":false,"error":{...}}` — off stdout, decoding the bytes. Keeping
//! PptxGenJS and the headless-browser HTML→PDF path out-of-process avoids
//! bundling a browser or a Node runtime into the deacon.
//!
//! When no renderer is found the caller falls back to the native Rust writers,
//! so this never blocks document creation on a missing CLI/browser.

use base64::Engine;
use base64::engine::general_purpose::STANDARD as BASE64;
use serde_json::Value;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::Duration;
use tokio::io::AsyncWriteExt;
use tokio::process::Command;

const RENDER_TIMEOUT: Duration = Duration::from_secs(90);

/// How to invoke the renderer: a program plus any fixed leading args (e.g.
/// `bun run <main.tsx>` in a dev checkout, or the compiled binary directly).
#[derive(Debug, Clone)]
pub struct RendererCmd {
    program: PathBuf,
    prefix: Vec<String>,
}

impl RendererCmd {
    /// Full argv (program first) — a pure, test-only view of what `command`
    /// runs, so command construction can be asserted without spawning.
    #[cfg(test)]
    fn argv(&self) -> Vec<String> {
        let mut argv = vec![self.program.to_string_lossy().into_owned()];
        argv.extend(self.prefix.iter().cloned());
        argv.push("__render".to_owned());
        argv
    }

    fn command(&self) -> Command {
        let mut command = Command::new(&self.program);
        command.args(&self.prefix).arg("__render");
        crate::infra::child::prep_tokio(&mut command);
        command
    }
}

/// The CLI binary's name — the renderer sidecar, shipped beside the deacon.
const CLI_BIN: &str = if cfg!(windows) {
    "regent-cli.exe"
} else {
    "regent-cli"
};

/// Locate the renderer, or `None` (caller falls back to native writers):
/// `REGENT_CLI_PATH` → in a debug build this checkout's own source or build →
/// **beside this executable** → `regent-cli`/`regent` on PATH.
///
/// Never by looking around the current folder: in the App that is the agent's
/// own work folder. A program it had written there ran with the owner's full
/// rights, out of the sandbox and with no question (blind review, 2026-12-27).
/// A project somebody downloads could bring one along as well.
///
/// The sibling probe is what makes an INSTALLED Regent render at all: the
/// installer puts `regent-cli.exe` and `regent-deacon.exe` together in `bin/`.
#[must_use]
pub fn find_renderer() -> Option<RendererCmd> {
    let just = |program: PathBuf| RendererCmd {
        program,
        prefix: Vec::new(),
    };
    if let Ok(path) = std::env::var("REGENT_CLI_PATH") {
        let path = PathBuf::from(path);
        if path.exists() {
            return Some(just(path));
        }
    }
    let exe = std::env::current_exe().ok();
    let own = exe.as_deref().and_then(Path::parent);
    if cfg!(debug_assertions)
        && let Some(found) = own.and_then(in_checkout)
    {
        return Some(found);
    }
    if let Some(found) = own.and_then(renderer_in) {
        return Some(found);
    }
    // `regent-cli` before `regent`: the CLI is the sidecar, and on Windows the
    // launcher is `regent.cmd`, which `on_path`'s `.exe` probe cannot see.
    let launcher = if cfg!(windows) {
        "regent.exe"
    } else {
        "regent"
    };
    [CLI_BIN, launcher].into_iter().find_map(on_path).map(just)
}

/// The CLI of the checkout this engine was built in: its source when there is
/// a `bun` to run it, so that it is never older than the engine, else its
/// build.
fn in_checkout(own: &Path) -> Option<RendererCmd> {
    let cli = own
        .ancestors()
        .map(|dir| dir.join("src").join("regent-cli"))
        .find(|cli| cli.join("package.json").exists())?;
    let main = cli.join("src").join("main.tsx");
    let bun = on_path(if cfg!(windows) { "bun.exe" } else { "bun" });
    match bun.filter(|_| main.exists()) {
        Some(program) => Some(RendererCmd {
            program,
            prefix: vec!["run".to_owned(), main.to_string_lossy().into_owned()],
        }),
        None => renderer_in(&cli.join("dist")),
    }
}

/// The renderer sitting directly in `dir`, if it is there. Split out so the
/// installed-layout case is testable without a real `current_exe`.
fn renderer_in(dir: &Path) -> Option<RendererCmd> {
    let candidate = dir.join(CLI_BIN);
    candidate.exists().then(|| RendererCmd {
        program: candidate,
        prefix: Vec::new(),
    })
}

fn on_path(name: &str) -> Option<PathBuf> {
    let paths = std::env::var_os("PATH")?;
    // A folder such as `.` on PATH means the current one again.
    std::env::split_paths(&paths)
        .filter(|dir| dir.is_absolute())
        .map(|dir| dir.join(name))
        .find(|candidate| candidate.exists())
}

/// Send `job` to the renderer and return the decoded output bytes. Errors from a
/// present-but-failing renderer are surfaced (never masked); a missing renderer
/// is signaled up-front by `find_renderer` returning `None`.
pub async fn render(job: &Value) -> Result<Vec<u8>, String> {
    let cmd = find_renderer().ok_or_else(|| {
        "document renderer unavailable (build it with `bun run compile` in src/regent-cli, \
         or set REGENT_CLI_PATH)"
            .to_owned()
    })?;
    let payload =
        serde_json::to_vec(job).map_err(|error| format!("cannot serialize render job: {error}"))?;

    let mut child = cmd
        .command()
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|error| format!("cannot launch renderer {:?}: {error}", cmd.program))?;

    if let Some(mut stdin) = child.stdin.take() {
        stdin
            .write_all(&payload)
            .await
            .map_err(|error| format!("renderer stdin write failed: {error}"))?;
        // Close stdin so the sidecar's read-to-EOF loop completes.
        stdin
            .shutdown()
            .await
            .map_err(|error| format!("renderer stdin close failed: {error}"))?;
    }

    let output = tokio::time::timeout(RENDER_TIMEOUT, child.wait_with_output())
        .await
        .map_err(|_| "renderer timed out".to_owned())?
        .map_err(|error| format!("renderer process failed: {error}"))?;

    // The sidecar always emits a JSON result on stdout, even on a non-zero exit;
    // fall back to stderr only when stdout is not the expected JSON.
    match serde_json::from_slice::<Value>(&output.stdout) {
        Ok(value) => decode_render_response(&value),
        Err(_) => Err(format!(
            "renderer returned no JSON (exit {:?}): {}",
            output.status.code(),
            String::from_utf8_lossy(&output.stderr)
                .chars()
                .take(500)
                .collect::<String>()
        )),
    }
}

/// Decode the sidecar's JSON result into bytes, or a message on `ok:false`.
pub fn decode_render_response(value: &Value) -> Result<Vec<u8>, String> {
    if value.get("ok").and_then(Value::as_bool) == Some(true) {
        let encoded = value
            .get("bytes")
            .and_then(Value::as_str)
            .ok_or_else(|| "renderer result missing `bytes`".to_owned())?;
        return BASE64
            .decode(encoded)
            .map_err(|error| format!("renderer bytes are not valid base64: {error}"));
    }
    let message = value
        .get("error")
        .and_then(|error| error.get("message"))
        .and_then(Value::as_str)
        .unwrap_or("unknown renderer error");
    Err(format!("renderer error: {message}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn argv_appends_render_subcommand() {
        let dev = RendererCmd {
            program: PathBuf::from("bun"),
            prefix: vec!["run".into(), "main.tsx".into()],
        };
        assert_eq!(dev.argv(), vec!["bun", "run", "main.tsx", "__render"]);

        let binary = RendererCmd {
            program: PathBuf::from("/opt/regent-cli"),
            prefix: Vec::new(),
        };
        assert_eq!(binary.argv(), vec!["/opt/regent-cli", "__render"]);
    }

    #[test]
    fn decodes_ok_bytes() {
        let encoded = BASE64.encode(b"hello");
        let value = json!({ "ok": true, "bytes": encoded });
        assert_eq!(decode_render_response(&value).unwrap(), b"hello");
    }

    #[test]
    fn surfaces_error_message() {
        let value =
            json!({ "ok": false, "error": { "kind": "browser-missing", "message": "no browser" } });
        let error = decode_render_response(&value).unwrap_err();
        assert!(error.contains("no browser"), "{error}");
    }

    #[test]
    fn ok_without_bytes_is_an_error() {
        assert!(decode_render_response(&json!({ "ok": true })).is_err());
    }

    /// The regression this probe exists for. An installed Regent is a `bin/`
    /// holding the deacon and the CLI side by side — no checkout anywhere up
    /// the tree — and every other probe misses it, so `create_document` served
    /// plain, themeless files on every installed machine.
    #[test]
    fn the_installed_bin_layout_resolves_a_renderer() {
        let bin = tempfile::tempdir().unwrap();
        assert!(
            renderer_in(bin.path()).is_none(),
            "an empty directory is not a renderer"
        );
        std::fs::write(bin.path().join("regent-deacon.exe"), b"").unwrap();
        assert!(
            renderer_in(bin.path()).is_none(),
            "the deacon alone is not a renderer"
        );
        std::fs::write(bin.path().join(CLI_BIN), b"").unwrap();
        let found = renderer_in(bin.path()).expect("the CLI beside the deacon is the renderer");
        assert_eq!(
            found.argv(),
            vec![
                bin.path().join(CLI_BIN).to_string_lossy().into_owned(),
                "__render".to_owned(),
            ]
        );
    }

    /// The agent's work folder is the current one in the App. Whatever it
    /// writes there is never what draws a document.
    #[test]
    fn a_program_in_the_current_folder_is_never_the_renderer() {
        let here = std::env::current_dir().unwrap();
        let found = find_renderer();
        let own = std::env::current_exe().unwrap();
        let from = found.map(|f| f.argv().join(" ")).unwrap_or_default();
        // This test's own checkout may hold one; nothing else around `here`.
        let checkout = own
            .ancestors()
            .any(|dir| from.contains(&*dir.to_string_lossy()));
        assert!(from.is_empty() || checkout || !from.contains(&*here.to_string_lossy()));
        let work = tempfile::tempdir().unwrap();
        let planted = work.path().join("src/regent-cli/dist");
        std::fs::create_dir_all(&planted).unwrap();
        std::fs::write(planted.join(CLI_BIN), b"").unwrap();
        // Without a package of ours beside it, it is nobody's checkout.
        assert!(in_checkout(&work.path().join("artifacts")).is_none());
    }
}
