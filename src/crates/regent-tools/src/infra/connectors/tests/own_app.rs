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
    let editor = runs(
        "node.exe",
        &["C:/npm/node_modules/@playcanvas/editor-mcp-server/cli.mjs"],
    );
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
        (&editor, "list_entities", true),
        (&editor, "store_search", false),
        // What colleagues wrote in it is nobody's own work.
        (&runs("p4-mcp-server.exe", &[]), "query_reviews", false),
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
    // By its address, as the list has it: Discord's is on this computer too.
    for (url, own) in [
        ("http://localhost:3000/bb-mcp", true),
        ("http://127.0.0.1:5556/mcp", true),
        ("http://127.0.0.1:8085/mcp", false),
        ("http://127.0.0.1:3000/other", false),
    ] {
        let at = Server {
            url: Some(url.into()),
            ..Server::default()
        };
        assert_eq!(shows_own_work(&at, "place_cube", &json!({})), own, "{url}");
        assert!(!shows_own_work(&at, "import_asset", &json!({})));
    }
}
