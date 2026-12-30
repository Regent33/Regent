//! `open` with a file or a folder in place of an app: "open the Blender file of
//! that building" had no tool that could (owner, 2026-12-30). Only what the
//! session may read, and only kinds that show something: a program, a script or
//! a document with macros never starts this way.

use crate::domain::entities::ToolContext;
use std::path::{Path, PathBuf};

const SHOWS: &str = "\
    blend obj fbx glb gltf stl usd usdz psd psb ai aep prproj kra xcf svg png jpg jpeg gif webp \
    bmp tif tiff heic ico pdf docx pptx xlsx odt ods odp rtf txt md csv json log epub mp4 mov mkv \
    webm avi mp3 wav m4a flac ogg srt html htm";
/// These run code of their own in the browser.
const PAGES: &str = "html htm svg";

fn among(list: &str, kind: &str) -> bool {
    list.split_whitespace().any(|one| one == kind)
}

fn kind(path: &Path) -> String {
    let kind = path.extension().unwrap_or_default();
    kind.to_string_lossy().to_lowercase()
}

/// `None`: `name` is an app's. Else where the file lies, or why it stays closed.
pub(in super::super) async fn in_place_of_an_app(
    name: &str,
    ctx: &ToolContext,
) -> Option<Result<PathBuf, String>> {
    if !Path::new(name).is_absolute() && !among(SHOWS, &kind(Path::new(name))) {
        return None;
    }
    let path = match checked(name, ctx) {
        Ok(path) => path,
        Err(why) => return Some(Err(why)),
    };
    // A page of its own making could carry off what the chat knows.
    if among(PAGES, &kind(&path))
        && let Some(from) = ctx.outside().programs_wait()
    {
        let reason = format!("Regent read {from}, and this page can run code in your browser.");
        let shown = path.display().to_string();
        let answer = ctx.ask_person("computer_use", &shown, &reason).await;
        if answer.denied() {
            let why = answer.feedback().unwrap_or("the user said no").to_owned();
            return Some(Err(why));
        }
    }
    Some(Ok(path))
}

fn checked(name: &str, ctx: &ToolContext) -> Result<PathBuf, String> {
    if ctx.is_untrusted() || regent_kernel::paths::on_another_computer(name) {
        return Err("only the user's own files on this computer can be opened".to_owned());
    }
    let path = ctx.resolve(name).map_err(|error| error.to_string())?;
    // Links are followed first: the kind of what really opens counts.
    let path = (path.canonicalize()).map_err(|_| format!("there is no file {name}"))?;
    let text = path.to_string_lossy();
    let path = PathBuf::from(text.strip_prefix(r"\\?\").unwrap_or(&text));
    // `x.exe:y.png` is a stream of a program.
    let whole = path
        .file_name()
        .is_some_and(|n| !n.to_string_lossy().contains(':'));
    match whole && (path.is_dir() || among(SHOWS, &kind(&path))) {
        true => Ok(path),
        false => Err(format!(
            "{name} isn't a document, picture, model, video or folder: a program or a script \
             isn't opened this way"
        )),
    }
}

#[cfg(test)]
#[path = "tests/open_file.rs"]
mod tests;
