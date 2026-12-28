//! The Regent CC0 sound pack (curated from Kenney.nl, CC0 1.0): its index,
//! the ids that name a sound (`category/name`, never a path), search by
//! name and tag (`find_sounds`), and `create_project`'s `from: "sound:<id>"`.
//! The pack lives in `$REGENT_HOME/media/sounds/v1`, put there by
//! `setup_sounds`.

use crate::domain::contracts::ToolExecutor;
use crate::domain::entities::ToolContext;
use async_trait::async_trait;
use regent_kernel::{RegentError, ToolDefinition, tool_error_json};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::path::{Path, PathBuf};

/// Where the pack is installed, under `$REGENT_HOME`.
pub(crate) const PACK_DIR: &str = "media/sounds/v1";
const EXTS: [&str; 3] = ["ogg", "wav", "mp3"];

#[derive(Debug, Clone, Deserialize, Serialize)]
pub(crate) struct Sound {
    pub id: String,
    #[serde(skip_serializing)]
    pub file: String,
    pub tags: Vec<String>,
    pub seconds: f64,
}

#[derive(Deserialize)]
struct Index {
    sounds: Vec<Sound>,
}

/// `category/name`: a-z, 0-9 and `-` in the category, `_` too in the name.
pub(crate) fn valid_id(id: &str) -> bool {
    let word = |s: &str, extra: &[u8]| {
        !s.is_empty()
            && s.bytes().all(|b| {
                b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-' || extra.contains(&b)
            })
    };
    matches!(id.split_once('/'), Some((cat, name)) if word(cat, b"") && word(name, b"_"))
}

/// A row is kept only when its file is exactly `<id>.<ogg|wav|mp3>`.
fn sound_ok(s: &Sound) -> bool {
    valid_id(&s.id)
        && s.file
            .strip_prefix(&s.id)
            .and_then(|rest| rest.strip_prefix('.'))
            .is_some_and(|ext| EXTS.contains(&ext))
}

/// The pack's sounds from `dir/index.json`; rows that could name anything
/// outside the pack are dropped.
pub(crate) fn load(dir: &Path) -> Result<Vec<Sound>, String> {
    let text = std::fs::read(dir.join("index.json")).map_err(|_| {
        "the Regent sound pack is not installed; run setup_sounds (it asks the user first), \
         or bring your own sound files in with create_project assets {path, from}"
            .to_owned()
    })?;
    let index: Index =
        serde_json::from_slice(&text).map_err(|e| format!("the sound pack's index.json: {e}"))?;
    Ok(index.sounds.into_iter().filter(sound_ok).collect())
}

/// The file for `id`, inside the pack and nowhere else.
pub(crate) fn resolve(dir: &Path, sounds: &[Sound], id: &str) -> Result<PathBuf, String> {
    let unknown = || format!("there is no sound '{id}' in the pack; find_sounds lists them");
    if !valid_id(id) {
        return Err(unknown());
    }
    let sound = sounds.iter().find(|s| s.id == id).ok_or_else(unknown)?;
    let root = dir.canonicalize().map_err(|e| e.to_string())?;
    let file = root
        .join(&sound.file)
        .canonicalize()
        .map_err(|_| unknown())?;
    if !file.starts_with(&root) || !file.is_file() {
        return Err(unknown());
    }
    Ok(file)
}

/// The best `limit` matches for `query`: one point for each query word found
/// in a sound's id or tags, ties in index order.
pub(crate) fn find<'a>(sounds: &'a [Sound], query: &str, limit: usize) -> Vec<&'a Sound> {
    let words: Vec<String> = query.split_whitespace().map(str::to_lowercase).collect();
    let score = |s: &Sound| {
        words
            .iter()
            .filter(|w| {
                s.id.contains(w.as_str())
                    || s.tags.iter().any(|t| t.to_lowercase().contains(w.as_str()))
            })
            .count()
    };
    let mut hits: Vec<(usize, usize, &Sound)> = sounds
        .iter()
        .enumerate()
        .map(|(i, s)| (score(s), i, s))
        .filter(|(n, _, _)| *n > 0)
        .collect();
    hits.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
    hits.into_iter().take(limit).map(|(_, _, s)| s).collect()
}

/// The installed pack's folder for this session, if a home is known.
pub(crate) fn pack_dir(ctx: &ToolContext) -> Option<PathBuf> {
    ctx.regent_home().map(|h| h.join(PACK_DIR))
}

pub(super) fn definition() -> ToolDefinition {
    ToolDefinition {
        name: "find_sounds".into(),
        description: "Find sound effects and jingles in the Regent CC0 sound pack by words \
            (\"whoosh\", \"click\", \"success jingle\"). Returns {sounds: [{id, tags, \
            seconds}]}; bring one into a Create project with create_project assets \
            [{path: \"assets/whoosh.ogg\", from: \"sound:<id>\"}]. If the pack is not \
            installed, setup_sounds installs it after the user approves."
            .into(),
        parameters: json!({
            "type": "object",
            "properties": {
                "query": {"type": "string"},
                "limit": {"type": "integer", "minimum": 1, "maximum": 20}
            },
            "required": ["query"]
        }),
        toolset: "media".into(),
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Args {
    query: String,
    limit: Option<usize>,
}

pub(super) struct FindSoundsTool;

#[async_trait]
impl ToolExecutor for FindSoundsTool {
    async fn execute(&self, args: Value, ctx: &ToolContext) -> Result<String, RegentError> {
        let found = (|| {
            let a: Args = serde_json::from_value(args)
                .map_err(|e| format!("invalid find_sounds arguments: {e}"))?;
            let limit = a.limit.unwrap_or(8);
            if !(1..=20).contains(&limit) {
                return Err(format!("limit {limit} must be 1 to 20"));
            }
            let dir = pack_dir(ctx).ok_or("no Regent home folder is known")?;
            let sounds = load(&dir)?;
            Ok(json!({"sounds": find(&sounds, &a.query, limit)}).to_string())
        })();
        Ok(found.unwrap_or_else(tool_error_json))
    }
}
