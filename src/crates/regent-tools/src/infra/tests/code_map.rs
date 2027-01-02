use super::*;
use crate::DenyAll;
use std::sync::Arc;

fn project() -> (tempfile::TempDir, ToolContext) {
    let dir = tempfile::tempdir().unwrap();
    for (file, text) in [
        (
            "src/till.rs",
            "pub struct Till;\nimpl Till {\n    pub fn open(&self) {}\n}\nfn only_here() {}\n",
        ),
        (
            "src/shop.rs",
            "use crate::till::Till;\npub fn sell(t: &Till) { t.open(); t.open() }\n",
        ),
        ("src/main.rs", "fn main() { shop::sell(&Till); reopen() }\n"),
        ("web/app.ts", "export function paint() {\n  // Till\n}\n"),
        ("node_modules/x/index.js", "function Till() {}\n"),
        (".cache/y.js", "function Till() {}\n"),
        ("README.md", "Till\n"),
    ] {
        let at = dir.path().join(file);
        std::fs::create_dir_all(at.parent().unwrap()).unwrap();
        std::fs::write(at, text).unwrap();
    }
    let ctx = ToolContext::new(dir.path().canonicalize().unwrap(), Arc::new(DenyAll));
    (dir, ctx)
}

async fn ask(ctx: &ToolContext, args: Value) -> String {
    CodeMapTool::default().execute(args, ctx).await.unwrap()
}

fn first_line(said: &str) -> Value {
    serde_json::from_str(said.lines().next().unwrap()).unwrap()
}

#[tokio::test]
async fn a_name_leads_to_where_it_is_declared_and_who_uses_it() {
    let (_dir, ctx) = project();
    for name in ["Till", "crate::till::Till"] {
        let said = first_line(&ask(&ctx, json!({ "name": name })).await);
        assert_eq!(
            said["declared"],
            json!(["src/till.rs:1  pub struct Till;"]),
            "{said}"
        );
        assert_eq!(said["used_in_files"], 3, "code, and nobody else's: {said}");
    }
    // A word of its own: `reopen` isn't `open`.
    let said = first_line(&ask(&ctx, json!({ "name": "till.open()" })).await);
    assert_eq!(said["most"], json!(["src/shop.rs ×2", "src/till.rs ×1"]));
    let said = ask(&ctx, json!({ "name": "nobody" })).await;
    assert!(said.contains("error") && said.contains("4 files"), "{said}");
}

#[tokio::test]
async fn a_file_gives_its_outline_and_a_folder_its_most_used_parts() {
    let (_dir, ctx) = project();
    let file = ask(&ctx, json!({ "path": "src/till.rs" })).await;
    assert!(
        file.contains("    3  pub fn open(&self) {}") && file.contains("only_here"),
        "{file}"
    );

    let all = ask(&ctx, json!({})).await;
    let first = all.lines().nth(1).unwrap();
    assert_eq!(
        first, "src/till.rs",
        "what most others use comes first: {all}"
    );
    // Twice in Rust; the web part only names it in a note.
    assert!(all.contains("pub struct Till;  ·2"), "{all}");
    assert!(
        !all.contains("node_modules") && !all.contains(".cache"),
        "{all}"
    );
    let web = ask(&ctx, json!({ "path": "web" })).await;
    assert!(web.contains("paint") && !web.contains("sell"), "{web}");
    assert!(
        ask(&ctx, json!({ "path": "nowhere" }))
            .await
            .contains("error")
    );
}

/// What is called alike everywhere says little, and tests lean on everything.
#[tokio::test]
async fn common_names_and_tests_dont_lead_the_map() {
    let dir = tempfile::tempdir().unwrap();
    let put = |file: String, text: String| {
        let at = dir.path().join(file);
        std::fs::create_dir_all(at.parent().unwrap()).unwrap();
        std::fs::write(at, text).unwrap();
    };
    put("core/order.rs".into(), "pub struct Order;\n".into());
    // Words of a comment or a text are nobody's use of a name.
    put("core/only.rs".into(), "pub fn only() {}\n".into());
    for n in 0..30 {
        put(
            format!("parts/p{n}.rs"),
            "// only new things\nfn new() {}\nfn read() { new(); Order; say(\"only\") }\n".into(),
        );
        put(
            format!("tests/t{n}.rs"),
            "fn rig() { new(); read(); rig(); Order }\n".into(),
        );
    }
    let ctx = ToolContext::new(dir.path().canonicalize().unwrap(), Arc::new(DenyAll));
    let all = ask(&ctx, json!({})).await;
    assert_eq!(all.lines().nth(1), Some("core/order.rs"), "{all}");
    assert!(all.contains("·30") && !all.contains("rig"), "{all}");
    assert!(all.contains("pub fn only() {}  ·0"), "{all}");
    assert!(
        ask(&ctx, json!({ "path": "tests" }))
            .await
            .contains("fn rig()")
    );
}

/// Of a big project come its folders, each with what the others use of it.
#[tokio::test]
async fn a_big_project_shows_its_folders_first() {
    let dir = tempfile::tempdir().unwrap();
    for part in 0..20 {
        let folder = dir.path().join(format!("crates/c{part}/src"));
        std::fs::create_dir_all(&folder).unwrap();
        for file in 0..20 {
            let text = format!(
                "pub fn part_{part}_{file}() {{ part_{}_0() }}\n",
                (part + 1) % 20
            );
            std::fs::write(folder.join(format!("m{file}.rs")), text).unwrap();
        }
    }
    let ctx = ToolContext::new(dir.path().canonicalize().unwrap(), Arc::new(DenyAll));
    let all = ask(&ctx, json!({})).await;
    assert!(all.len() < map::MOST + 200, "{}", all.len());
    assert!(
        all.contains("crates/c7/src/  20 files  part_7_0 ·20"),
        "{all}"
    );
    assert_eq!(all.lines().count(), 21, "{all}");
    let one = ask(&ctx, json!({ "path": "crates/c7" })).await;
    assert!(one.contains("pub fn part_7_0()"), "{one}");
}

/// Which parts hang together, and as they are now: a file that was changed is
/// read again, and one that is gone is gone.
#[tokio::test]
async fn it_shows_how_parts_hang_together_as_the_files_are_now() {
    let (dir, ctx) = project();
    let tool = CodeMapTool::default();
    let ask = async |args: Value| tool.execute(args, &ctx).await.unwrap();
    let about = async |path: &str| -> Value {
        let said = ask(json!({ "path": path })).await;
        serde_json::from_str(said.lines().next().unwrap()).unwrap()
    };
    let till = about("src/till.rs").await;
    assert_eq!(till["leans_on"], json!([]), "{till}");
    assert_eq!(
        till["used_by"],
        json!(["src/main.rs ·1", "src/shop.rs ·1"]),
        "{till}"
    );
    assert_eq!(
        about("src/main.rs").await["leans_on"],
        json!(["src/till.rs ·1"])
    );

    let put = |file: &str, text: &str| std::fs::write(dir.path().join(file), text).unwrap();
    put("src/shop.rs", "pub fn sell_nothing_at_all() {}\n");
    put("src/late.rs", "fn late(t: Till) {}\n");
    std::fs::remove_file(dir.path().join("src/main.rs")).unwrap();
    assert_eq!(
        about("src/till.rs").await["used_by"],
        json!(["src/late.rs ·1"])
    );

    // A folder: what the rest of the project has to do with it.
    std::fs::create_dir(dir.path().join("bank")).unwrap();
    put("bank/count.rs", "pub fn count_up(t: &Till) {}\n");
    let bank = ask(json!({ "path": "bank" })).await;
    assert!(
        bank.contains(r#""leans_on":["src ·1"]"#) && bank.contains("count_up"),
        "{bank}"
    );
    let src = ask(json!({ "path": "src" })).await;
    assert!(src.contains(r#""used_by":["bank ·1"]"#), "{src}");
}

/// How far a change goes, and what lies between two parts.
#[tokio::test]
async fn it_knows_the_reach_of_a_change_and_the_way_between_two_parts() {
    let dir = tempfile::tempdir().unwrap();
    for (file, text) in [
        ("store.rs", "pub fn save_row() {\n    disk()\n}\n"),
        ("desk.rs", "pub fn take_order() { save_row() }\n"),
        ("page.rs", "pub fn show_page() { take_order() }\n"),
        ("help.rs", "pub fn show_help() {}\n"),
    ] {
        std::fs::write(dir.path().join(file), text).unwrap();
    }
    let ctx = ToolContext::new(dir.path().canonicalize().unwrap(), Arc::new(DenyAll));
    let said = ask(&ctx, json!({ "name": "save_row" })).await;
    let reach = &first_line(&said)["a_change_in_this_file_reaches"];
    assert_eq!(
        *reach,
        json!({ "files_directly": 1, "in_all": 2 }),
        "{said}"
    );
    assert!(said.contains("\n    disk()\n"), "its first lines: {said}");

    let down = first_line(&ask(&ctx, json!({ "name": "show_page", "to": "save_row" })).await);
    let want = [
        "page.rs —uses take_order→",
        "desk.rs —uses save_row→",
        "store.rs",
    ];
    assert_eq!(down["way"], json!(want));
    let up = first_line(&ask(&ctx, json!({ "name": "save_row", "to": "show_page" })).await);
    assert_eq!(up["way"][0], "store.rs —gives save_row→", "{up}");
    let none = ask(&ctx, json!({ "name": "show_help", "to": "save_row" })).await;
    assert!(none.contains("nothing to do with each other"), "{none}");
}
