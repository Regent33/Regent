//! The CC0 sound pack: ids that stay inside it, and search by name and tag.
//! Packs are local fixtures built here; the installer's tests are in
//! `create_sounds_setup.rs`.

use super::sounds::{FindSoundsTool, find, load, resolve};
use crate::domain::contracts::{DenyAll, ToolExecutor};
use crate::domain::entities::ToolContext;
use serde_json::{Value, json};
use std::path::Path;
use std::sync::Arc;

const INDEX: &str = r#"{"version":1,"sounds":[
  {"id":"ui/click-soft","file":"ui/click-soft.ogg","tags":["click","button","ui"],"seconds":0.2},
  {"id":"whoosh/swish_fast","file":"whoosh/swish_fast.ogg","tags":["whoosh","transition"],"seconds":0.6},
  {"id":"whoosh/air-long","file":"whoosh/air-long.ogg","tags":["whoosh","wind"],"seconds":1.4},
  {"id":"jingle/win","file":"jingle/win.ogg","tags":["jingle","success"],"seconds":2.1},
  {"id":"bad/escape","file":"../../secret.txt","tags":["whoosh"],"seconds":1}
]}"#;

/// The pack's files: `index.json`, the licence, credits and the sounds.
pub(super) fn pack_files(licence: bool) -> Vec<(&'static str, &'static [u8])> {
    let mut files: Vec<(&str, &[u8])> = vec![
        ("index.json", INDEX.as_bytes()),
        ("CREDITS.txt", b"Kenney.nl"),
        ("ui/click-soft.ogg", b"ogg1"),
        ("whoosh/swish_fast.ogg", b"ogg2"),
        ("whoosh/air-long.ogg", b"ogg3"),
        ("jingle/win.ogg", b"ogg4"),
    ];
    if licence {
        files.push(("LICENSE.txt", b"CC0 1.0 Universal"));
    }
    files
}

fn write_pack(dir: &Path) {
    for (name, bytes) in pack_files(true) {
        let file = dir.join(name);
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(file, bytes).unwrap();
    }
}

#[test]
fn a_sound_id_cannot_climb_out() {
    let dir = tempfile::tempdir().unwrap();
    write_pack(dir.path());
    std::fs::write(dir.path().parent().unwrap().join("secret.txt"), "no").ok();
    let sounds = load(dir.path()).unwrap();
    let ok = resolve(dir.path(), &sounds, "ui/click-soft").unwrap();
    assert!(ok.starts_with(dir.path().canonicalize().unwrap()) && ok.ends_with("click-soft.ogg"));
    for bad in [
        "../x",
        "ui/../../x",
        "UI/click-soft",
        "ui/click-soft.ogg",
        "ui\\click-soft",
        "a/b/c",
        "bad/escape",
        "ui/nope",
        "",
    ] {
        assert!(resolve(dir.path(), &sounds, bad).is_err(), "{bad}");
    }
    // An index row whose file is not `<id>.<ext>` never loads.
    assert!(sounds.iter().all(|s| s.id != "bad/escape"));
}

#[tokio::test]
async fn find_sounds_matches_tags_and_names() {
    let dir = tempfile::tempdir().unwrap();
    write_pack(dir.path());
    let sounds = load(dir.path()).unwrap();
    let ids = |q: &str, n: usize| {
        find(&sounds, q, n)
            .iter()
            .map(|s| s.id.clone())
            .collect::<Vec<_>>()
    };
    assert_eq!(ids("whoosh", 8), ["whoosh/swish_fast", "whoosh/air-long"]);
    assert_eq!(
        ids("fast whoosh", 8)[0],
        "whoosh/swish_fast",
        "more words first"
    );
    assert_eq!(ids("Button", 8), ["ui/click-soft"], "any case, tags count");
    assert_eq!(ids("whoosh", 1).len(), 1);
    assert!(ids("thunder", 8).is_empty());
    // Through the tool: the pack in Regent's home, limits checked.
    let home = tempfile::tempdir().unwrap();
    write_pack(&home.path().join("media/sounds/v1"));
    let ctx = ToolContext::new(home.path().to_path_buf(), Arc::new(DenyAll))
        .with_regent_home(home.path().to_path_buf());
    let v = run(&FindSoundsTool, json!({"query": "jingle"}), &ctx).await;
    assert_eq!(v["sounds"][0]["id"], "jingle/win", "{v}");
    assert_eq!(v["sounds"][0]["seconds"], 2.1);
    let v = run(&FindSoundsTool, json!({"query": "x", "limit": 50}), &ctx).await;
    assert!(v["error"].as_str().unwrap().contains("1 to 20"), "{v}");
    let empty = tempfile::tempdir().unwrap();
    let none = ToolContext::new(empty.path().to_path_buf(), Arc::new(DenyAll))
        .with_regent_home(empty.path().to_path_buf());
    let v = run(&FindSoundsTool, json!({"query": "x"}), &none).await;
    assert!(v["error"].as_str().unwrap().contains("setup_sounds"), "{v}");
}

pub(super) async fn run(tool: &dyn ToolExecutor, args: Value, ctx: &ToolContext) -> Value {
    serde_json::from_str(&tool.execute(args, ctx).await.unwrap()).unwrap()
}
