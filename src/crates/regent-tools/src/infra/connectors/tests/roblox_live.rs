//! Against the Roblox Studio that is open on this computer, with "Enable Studio as
//! MCP server" on. It builds in a new, unsaved place and closes nothing:
//! `cargo test -p regent-tools --lib roblox_live -- --ignored --nocapture`

use super::*;
use crate::AllowAll;
use std::time::Instant;

async fn connected(home: &Path) -> Settings {
    let program = roblox_studio().expect("Roblox Studio is installed");
    let mut server = Server {
        command: program.to_str().map(str::to_owned),
        ..Server::default()
    };
    let (key, tools, notes) = discover(home, "roblox-studio", &server).await.unwrap();
    println!("{} tools, left out: {notes:?}", tools.len());
    assert!(notes.is_empty(), "{notes:?}");
    (server.catalog, server.enabled) = (Some(key), true);
    Settings {
        servers: [("roblox-studio".to_owned(), server)].into(),
    }
}

#[tokio::test]
#[ignore = "needs an open Roblox Studio"]
async fn builds_a_hut_and_sees_it() {
    let home = tempfile::tempdir().unwrap();
    let settings = connected(home.path()).await;
    let mut tools = ToolCatalog::new();
    let names = register(
        &mut tools,
        home.path(),
        false,
        Arc::new(move || Some(settings.clone())),
    );
    println!("{} registered", names.len());
    let ctx = ToolContext::new(home.path().to_owned(), Arc::new(AllowAll));
    // As on a call: their screen was seen.
    ctx.outside().read("the screen", "Roblox Studio");
    let call = async |tool: &str, args: Value| {
        let start = Instant::now();
        let name = format!("roblox-studio__{tool}");
        let said = tools.dispatch(&name, &args.to_string(), &ctx).await;
        let shown: String = said.chars().take(260).collect();
        println!("{:>5} ms {tool}: {shown}", start.elapsed().as_millis());
        said
    };
    let studios = call("list_roblox_studios", json!({})).await;
    let id = regex::Regex::new("[0-9a-f]{8}-[0-9a-f-]{27}").unwrap();
    let id = id.find(&studios).expect("an open Studio").as_str();
    let state = call("get_studio_state", json!({"studio_id": id})).await;
    if state.contains("not open") {
        let ask = json!({"studio_id": id, "source": "templates", "query": "Baseplate"});
        let found = call("list_place", ask).await;
        let place = regex::Regex::new(r#"place_?[iI]d\\*":\s*(\d+)"#).unwrap();
        let place = place.captures(&found).expect("the empty template")[1].parse::<u64>();
        call(
            "open_place",
            json!({"studio_id": id, "place_id": place.unwrap()}),
        )
        .await;
    }
    call("list_roblox_skills", json!({"studio_id": id})).await;
    // Roblox's own guides are orders to a model all through: none may be withheld.
    let guides = tools
        .dispatch(
            "roblox-studio__list_roblox_skills",
            &json!({"studio_id": id}).to_string(),
            &ctx,
        )
        .await;
    let named = regex::Regex::new(r"<name>([\w-]+)</name>").unwrap();
    let mut withheld = Vec::new();
    for guide in named
        .captures_iter(&guides)
        .map(|found| found[1].to_owned())
    {
        let ask = json!({"studio_id": id, "skill_name": guide}).to_string();
        let said = tools
            .dispatch("roblox-studio__get_roblox_skill", &ask, &ctx)
            .await;
        if said.contains("\"error\"") {
            withheld.push(format!(
                "{guide}: {}",
                said.chars().take(160).collect::<String>()
            ));
        }
    }
    println!("guides withheld: {withheld:#?}");
    let build = "local hut = Instance.new('Model') hut.Name = 'RegentHut'\n\
        local function part(size, at, color, material)\n\
        local p = Instance.new('Part') p.Anchored = true p.Size = size p.Position = at\n\
        p.Color = color p.Material = material p.Parent = hut end\n\
        part(Vector3.new(16, 10, 12), Vector3.new(0, 5, -30), Color3.fromRGB(181, 134, 84), Enum.Material.WoodPlanks)\n\
        part(Vector3.new(20, 2, 16), Vector3.new(0, 11, -30), Color3.fromRGB(150, 45, 40), Enum.Material.Slate)\n\
        part(Vector3.new(4, 7, 1), Vector3.new(0, 3.5, -23.8), Color3.fromRGB(70, 45, 25), Enum.Material.Wood)\n\
        hut.Parent = workspace return #hut:GetChildren()";
    let luau = |code: &str| json!({"studio_id": id, "datamodel_type": "Edit", "code": code});
    assert!(call("execute_luau", luau(build)).await.contains('3'));
    // What is wrong has to come back.
    let wrong = call("execute_luau", luau("return workspace.NoSuchThing.Name")).await;
    assert!(wrong.contains("NoSuchThing"), "{wrong}");
    let look = json!({"studio_id": id, "datamodel_type": "Edit", "capture_id": "Hut_1",
        "camera_position": [22, 16, 6], "look_at_position": [0, 5, -30]});
    call("screen_capture", look).await;
    let picture = ctx.outside().take_picture().expect("a picture");
    println!("picture: {picture:?}");
    let file = std::env::temp_dir().join("regent-roblox.b64");
    std::fs::write(file, &picture.base64).unwrap();
    call(
        "search_game_tree",
        json!({"studio_id": id, "datamodel_type": "Edit", "keywords": "RegentHut", "max_depth": 3}),
    )
    .await;
}
