use super::*;
use regent_tools::infra::connectors::Server;

fn planned(asked: &str, keys: usize) -> Result<Value, String> {
    plan(&Settings::default(), asked, keys)
}

/// Every connector on the list, as somebody asks for it: a plan with a card, or
/// one plain sentence on what is missing. Never an address or a program that
/// isn't Regent's own list's.
#[test]
fn every_ready_made_connector_has_a_way() {
    let presets = presets::catalog();
    assert_eq!(presets.len(), 125);
    let mut ways = std::collections::BTreeMap::<String, usize>::new();
    for preset in &presets {
        let (id, label) = (
            preset["id"].as_str().unwrap(),
            preset["label"].as_str().unwrap(),
        );
        let plan = planned(label, 0).unwrap_or_else(|why| panic!("{label}: {why}"));
        assert_eq!(planned(id, 0).unwrap(), plan, "{id}");
        if let Some(needs) = plan["needs"].as_str() {
            assert!(plan["card"].is_null() && !needs.is_empty(), "{id}");
            assert!(plan["guide"].as_str().unwrap().starts_with("https://"));
            *ways.entry("missing something".into()).or_default() += 1;
        } else {
            assert_eq!(plan["name"], id);
            let card = plan["card"].as_str().unwrap();
            assert!(card.starts_with(&format!("Connect {label}\n")), "{card}");
            let to = plan["url"].as_str().or(plan["command"].as_str()).unwrap();
            assert!(card.contains(to), "the card says where to: {card}");
            assert_eq!(plan["url"], preset["url"], "{id}");
            assert_eq!(card.contains("credits"), preset["spends"] == true, "{id}");
            *ways
                .entry(plan["how"].as_str().unwrap().into())
                .or_default() += 1;
        }
        // With a key, wherever there is an address to send it to.
        let with_key = planned(id, 1);
        match preset["url"].as_str() {
            Some(url) => {
                let plan = with_key.unwrap();
                assert_eq!(
                    (plan["how"].as_str(), plan["url"].as_str()),
                    (Some("key"), Some(url))
                );
                assert!(plan["why"].as_str().unwrap().contains("never sees it"));
                assert!(
                    url.starts_with("https://"),
                    "{id}: a key only goes out encrypted"
                );
            }
            None => assert!(with_key.map_or(true, |plan| plan["card"].is_null()), "{id}"),
        }
    }
    println!("{ways:?}");
    assert_eq!((ways["open"], ways["sign_in"]), (11, 77));
}

#[test]
fn a_page_can_not_bring_its_own_server() {
    for asked in [
        "https://evil.example/mcp",
        "C:/Temp/evil.exe",
        "notion.evil.example",
        "a mail server",
        "",
        "mcp",
    ] {
        let said = planned(asked, 0).unwrap_err();
        assert!(!said.contains("evil.exe\n"), "{said}");
    }
    let which = planned("google", 0).unwrap_err();
    assert!(which.starts_with("Which one: Google Drive"), "{which}");
}

#[test]
fn what_is_there_already_is_not_replaced() {
    let mut cfg = Settings::default();
    let notion = |url: &str, enabled| Server {
        url: Some(url.into()),
        enabled,
        ..Server::default()
    };
    let real = planned("Notion", 0).unwrap()["url"]
        .as_str()
        .unwrap()
        .to_owned();
    cfg.servers.insert("notion".into(), notion(&real, true));
    assert_eq!(
        plan(&cfg, "notion", 0).unwrap()["already_connected"],
        "notion"
    );
    cfg.servers.insert("notion".into(), notion(&real, false));
    assert_eq!(plan(&cfg, "notion", 0).unwrap()["there"], true);
    cfg.servers
        .insert("notion".into(), notion("https://other.example/mcp", false));
    assert!(
        plan(&cfg, "notion", 0)
            .unwrap_err()
            .contains("another connector")
    );
}

#[test]
fn trello_takes_two_keys_and_a_program_none() {
    for (id, keys) in [
        ("trello", 0),
        ("trello", 1),
        ("roblox-studio", 1),
        ("notion", 2),
    ] {
        let plan = planned(id, keys);
        assert!(
            plan.map_or(true, |plan| plan["card"].is_null()),
            "{id} {keys}"
        );
    }
}
