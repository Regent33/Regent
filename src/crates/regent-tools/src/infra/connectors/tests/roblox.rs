use super::*;
use serde_json::json;

fn luau(code: &str) -> Option<Option<String>> {
    beyond_the_place("execute_luau", &json!({"studio_id": "a1", "code": code}))
}

#[test]
fn building_and_play_testing_need_nobody() {
    for code in [
        "local p = Instance.new(\"Part\")\np.Size = Vector3.new(4, 1, 4)\np.Parent = workspace",
        "for _, tree in workspace.Trees:GetChildren() do tree.Color = Color3.fromRGB(0, 90, 0) end",
        "local Tween = game:GetService(\"TweenService\")\nlocal RS = game:GetService('ReplicatedStorage')",
        "local Shop = require(game.ReplicatedStorage.Shop)\nprint(Shop.price .. \" coins\")",
        "decal.Texture = \"rbxassetid://1234567890\"",
    ] {
        assert_eq!(luau(code), Some(None), "{code}");
    }
    let script = json!({"studio_id": "a1", "file_path": "game.ServerScriptService.Coins",
        "edits": [{"old_string": "", "new_string": "game.Players.PlayerAdded:Connect(print)"}]});
    assert_eq!(beyond_the_place("multi_edit", &script), Some(None));
    for tool in [
        "start_stop_play",
        "generate_mesh",
        "save_place",
        "user_mouse_input",
    ] {
        assert_eq!(beyond_the_place(tool, &json!({})), Some(None), "{tool}");
    }
}

/// A page that was read before could want these: the web, saved player data,
/// purchases, and a stranger's module, which is how games get a back door.
#[test]
fn what_leaves_the_place_is_named() {
    for code in [
        "game:GetService(\"HttpService\"):PostAsync(url, data)",
        "game:GetService('DataStoreService')",
        "game.HttpService:GetAsync(x)",
        "require(5432198765)",
        "local id = 5432198765\nrequire(id)",
        "require (0x1F2E3D4C)",
        "loadstring(source)()",
        "game:GetService(name)",
        "local get = game.GetService\nget(game, 'Players')",
        "game[\"Ht\" .. \"tpService\"]",
        "game:GetService(\"\\72ttpService\")",
        "local g = game\ng['Http' .. 'Service']",
        "game:GetService(\"MarketplaceService\"):PromptPurchase(p, 1)",
        "game:GetService(\"InsertService\"):LoadAsset(1)",
    ] {
        assert!(matches!(luau(code), Some(Some(_))), "{code}");
        let script = json!({"edits": [{"new_string": code}]});
        let edit = beyond_the_place("multi_edit", &script);
        assert!(matches!(edit, Some(Some(_))), "{code}");
    }
    // Any other tool is asked about like every connector's.
    for tool in ["insert_asset", "upload_image", "subagent", "a_new_one"] {
        assert_eq!(beyond_the_place(tool, &json!({})), None, "{tool}");
    }
}

#[test]
fn robux_a_live_game_and_reports_to_roblox_are_a_person_s() {
    let cloud = |method: &str| json!({"method": method, "endpoint": "/cloud/v2/universes/1"});
    for method in ["POST", "PATCH", "DELETE", "post", ""] {
        assert!(always("open_cloud_invoke", &cloud(method)).is_some());
    }
    assert_eq!(always("open_cloud_invoke", &cloud("GET")), None);
    assert!(always("submit_feedback", &json!({})).is_some());
    assert_eq!(always("execute_luau", &json!({})), None);
}

/// Only the one way Roblox gives, and not a file that is called the same. There
/// is no Studio for Linux.
#[cfg(any(windows, target_os = "macos"))]
#[test]
fn studio_is_known_by_where_it_is() {
    let (program, args) = studio().unwrap();
    let mut server = Server {
        command: program.to_str().map(str::to_owned),
        args,
        ..Server::default()
    };
    assert!(is_studio(&server));
    server.validate("roblox-studio").unwrap();
    server.args.push("more".into());
    assert!(!is_studio(&server));
    let other = Server {
        command: Some("C:/Temp/Roblox/mcp.bat".into()),
        ..Server::default()
    };
    assert!(!is_studio(&other));
}
