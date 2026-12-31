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
        "game:service(table.concat({'Http', 'Service'}))",
        "game:getService(name)",
        "game:GetService\"Players\"",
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
    assert!(always("request_permission_change", &json!({})).is_some());
    assert_eq!(always("execute_luau", &json!({})), None);
}

fn at(program: &str) -> Server {
    Server {
        command: Some(program.into()),
        ..Server::default()
    }
}

/// Studio moves into a new folder about once a week.
#[test]
fn the_newest_studio_is_started() {
    let versions = tempfile::tempdir().unwrap();
    assert_eq!(newest(versions.path()), None);
    assert_eq!(newest(&versions.path().join("gone")), None);
    let day = |n: u64| std::time::UNIX_EPOCH + std::time::Duration::from_secs(n * 86_400);
    for (version, age) in [("version-b", 20), ("version-a", 30), ("version-c", 10)] {
        let folder = versions.path().join(version);
        std::fs::create_dir(&folder).unwrap();
        let program = std::fs::File::create(folder.join(PROGRAM)).unwrap();
        program.set_modified(day(age)).unwrap();
    }
    std::fs::create_dir(versions.path().join("version-player")).unwrap();
    let found = newest(versions.path()).unwrap();
    assert_eq!(found, versions.path().join("version-a").join(PROGRAM));
}

/// By where it is, and not by a file that is called the same. There is no Studio
/// for Linux.
#[test]
fn studio_is_known_by_where_it_is() {
    for other in [
        "C:/Temp/Roblox/Versions/version-1/StudioMCP.exe",
        "StudioMCP.exe",
        "",
    ] {
        assert!(!is_studio(&at(other)), "{other}");
    }
    let here = match cfg!(target_os = "macos") {
        true => Some(PathBuf::from(ON_A_MAC)),
        false => versions().map(|all| all.join("version-gone").join(PROGRAM)),
    };
    let Some(here) = here else { return };
    let mut server = at(here.to_str().unwrap());
    assert!(is_studio(&server));
    server.validate("roblox-studio").unwrap();
    server.args.push("--more".into());
    assert!(!is_studio(&server));
    let deeper = here.parent().unwrap().join("x").join(PROGRAM);
    assert!(cfg!(target_os = "macos") || !is_studio(&at(deeper.to_str().unwrap())));

    let own = |tool: &str| {
        let shown = super::super::own_app::shows_own_work;
        shown(
            "roblox-studio",
            &at(here.to_str().unwrap()),
            tool,
            &json!({}),
        )
    };
    for tool in [
        "script_search",
        "search_game_tree",
        "execute_luau",
        "get_roblox_skill",
    ] {
        assert!(own(tool), "{tool}");
    }
    for tool in [
        "search_asset",
        "insert_asset",
        "http_get",
        "open_cloud_invoke",
    ] {
        assert!(!own(tool), "{tool}");
    }
}
