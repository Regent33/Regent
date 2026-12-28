use super::*;
use crate::domain::ahead::{first_request, may_open};
use crate::domain::apps::App;
use crate::domain::instant::{opening, opening_early};

fn site(said: &str) -> Option<&'static str> {
    asked_to_visit(said).map(|(_, site)| site)
}

#[test]
fn an_everyday_site_is_known_by_its_name_and_by_its_address() {
    for (said, there) in [
        ("open youtube", "youtube.com"),
        ("go to youtube", "youtube.com"),
        ("go to youtube.com", "youtube.com"),
        ("go to www.youtube.com", "youtube.com"),
        ("open youtube dot com", "youtube.com"),
        ("pull up google docs", "docs.google.com"),
        ("take me to reddit website", "reddit.com"),
        ("visit wikipedia", "wikipedia.org"),
    ] {
        assert_eq!(site(said), Some(there), "{said:?}");
    }
}

#[test]
fn any_other_address_is_left_to_the_model() {
    for said in [
        "open youtube.co",
        "go to youtube.com.example.net",
        "go to example.com",
        "open my youtube channel",
        "go to my gmail",
        "go to settings",
        "go to",
        "youtube",
        "close youtube",
        "what is youtube",
    ] {
        assert_eq!(site(said), None, "{said:?}");
    }
}

#[test]
fn it_opens_before_the_sentence_ends() {
    let said = "Go to YouTube and search for";
    for so_far in ["Go", "Go to", "Take me", said] {
        assert!(may_open(so_far), "{so_far:?}");
    }
    let first = first_request(said).unwrap();
    let command = opening_early(&first, &[]).unwrap();
    assert_eq!(command.tool, "open_url");
    assert_eq!(command.args["target"], "https://youtube.com");
    assert_eq!(command.said, "Opening YouTube.");
    // They changed their mind, or have not finished naming it.
    assert!(first_request("Go to YouTube, no, open Gmail").is_none());
    assert!(first_request("Go to YouTube").is_none());
}

#[test]
fn an_installed_app_of_that_name_comes_first_but_not_a_different_one() {
    let apps: Vec<App> = [("Netflix", "netflix"), ("Maps", "windows-maps")]
        .iter()
        .filter_map(|(name, id)| App::listed(name, id))
        .collect();
    let netflix = opening("open Netflix", &apps).unwrap();
    assert_eq!(netflix.tool, "computer_use");
    // An app's maker is dropped from its name: the Windows Maps app isn't it.
    let maps = opening("open Google Maps", &apps).unwrap();
    assert_eq!(maps.args["target"], "https://maps.google.com");
}
