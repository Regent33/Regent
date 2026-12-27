//! A folder is a single attachment. Only publish a complete, fresh layout.
use super::sanitize_component;
use base64::{Engine, engine::general_purpose::STANDARD};
use std::collections::HashSet;
use std::io::Write;
use std::path::{Path, PathBuf};

const MAX_FILES: usize = 200;
const MAX_BYTES: usize = 10 * 1024 * 1024;

#[derive(serde::Deserialize)]
struct Bundle {
    files: Vec<Entry>,
}

#[derive(serde::Deserialize)]
struct Entry {
    path: String,
    data_base64: String,
}

pub(super) fn unpack_folder(dest: &Path, bundle: &[u8]) -> Result<usize, String> {
    let bad = || "not a folder bundle".to_string();
    let parsed: Bundle = serde_json::from_slice(bundle).map_err(|_| bad())?;
    if !(1..=MAX_FILES).contains(&parsed.files.len()) {
        return Err(format!("a folder must contain 1 to {MAX_FILES} files"));
    }
    let mut paths = HashSet::new();
    let mut staged = Vec::new();
    let mut bytes = 0;
    for entry in parsed.files {
        let mut path = PathBuf::new();
        for part in entry.path.split('/') {
            if sanitize_component(part).as_deref() != Some(part) {
                return Err("unsafe path in folder".into());
            }
            path.push(part);
        }
        if !paths.insert(path.clone()) {
            return Err("duplicate path in folder".into());
        }
        let data = STANDARD.decode(entry.data_base64).map_err(|_| bad())?;
        bytes += data.len();
        if bytes > MAX_BYTES {
            return Err("a folder cannot exceed 10 MB".into());
        }
        staged.push((path, data));
    }
    if paths
        .iter()
        .any(|p| p.ancestors().skip(1).any(|a| paths.contains(a)))
    {
        return Err("a folder path is also a file".into());
    }
    // Never follow an existing folder or merge two uploads. On failure
    // remove only the directory this call just created.
    std::fs::create_dir(dest).map_err(|e| e.to_string())?;
    for (rel, data) in &staged {
        let path = dest.join(rel);
        let result = std::fs::create_dir_all(path.parent().unwrap())
            .and_then(|()| std::fs::File::create_new(&path))
            .and_then(|mut f| f.write_all(data));
        if let Err(error) = result {
            let _ = std::fs::remove_dir_all(dest);
            return Err(error.to_string());
        }
    }
    Ok(staged.len())
}
