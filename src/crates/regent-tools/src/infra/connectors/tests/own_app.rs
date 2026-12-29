use super::*;
use serde_json::json;

fn runs(command: &str, args: &[&str]) -> Server {
    Server {
        command: Some(command.into()),
        args: args.iter().map(|arg| (*arg).to_owned()).collect(),
        ..Server::default()
    }
}

#[test]
fn only_the_apps_on_this_computer_and_not_what_they_fetch() {
    let blender = runs("C:/adapters/blender-2.6.7/Scripts/mcp-for-blender.exe", &[]);
    let resolve = runs("node.exe", &["C:/adapters/desktop-1/resolve-local.cjs"]);
    let godot = "C:/adapters/node_modules/@coding-solo/godot-mcp/build/index.js";
    for (server, tool, own) in [
        (&blender, "get_scene_info", true),
        (&blender, "execute_blender_code", true),
        (&blender, "search_assets", false),
        (&blender, "import_asset", false),
        (&resolve, "timeline_item_color", true),
        (&runs("node.exe", &[godot]), "run_project", true),
        (
            &runs("npx.exe", &["my-godot-mcp-tools"]),
            "run_project",
            false,
        ),
        (&runs("npx.exe", &["slack-mcp"]), "list_messages", false),
    ] {
        assert_eq!(shows_own_work(server, tool, &json!({})), own, "{tool}");
    }
    let page = json!({"code": "get('https://a.example')"});
    assert!(!shows_own_work(&blender, "execute_blender_code", &page));
    let elsewhere = Server {
        url: Some("https://a.example/mcp".into()),
        ..blender
    };
    assert!(!shows_own_work(&elsewhere, "get_scene_info", &json!({})));
}
