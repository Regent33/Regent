use super::*;

fn installed() -> Vec<App> {
    [
        ("Notepad", "np"),
        ("Google Chrome", "Chrome"),
        ("Microsoft Edge", "MSEdge"),
        ("Visual Studio Code", "Microsoft.VisualStudioCode"),
        ("Calculator", "calc"),
        ("Settings", "settings"),
        ("Camera", "cam"),
        ("Word", "word"),
        ("Paint", "paint"),
        ("Paint", "another paint"),
        ("Adobe Photoshop 2026", "ps"),
        ("Regent", "regent"),
        ("Notepad++", "npp"),
        ("Uninstall Notepad++", "bad"),
    ]
    .into_iter()
    .filter_map(|(name, id)| App::listed(name, id))
    .collect()
}

fn opens(said: &str) -> Option<String> {
    let apps = installed();
    asked_to_open(said, &apps).map(|app| app.id.clone())
}

#[test]
fn an_installed_app_is_opened_by_the_name_people_say() {
    for (said, id) in [
        ("open notepad", "np"),
        ("open chrome", "Chrome"),
        ("open google chrome", "Chrome"),
        ("launch edge", "MSEdge"),
        ("open vs code", "Microsoft.VisualStudioCode"),
        ("start calculator", "calc"),
        ("open calculator app", "calc"),
        ("open up word", "word"),
        ("open photoshop", "ps"),
        ("open notepad++", "npp"),
        ("open notepad plus plus", "npp"),
    ] {
        assert_eq!(opens(said).as_deref(), Some(id), "{said}");
    }
}

#[test]
fn anything_else_is_the_models() {
    for said in [
        "open",
        "open a file",
        "open notepad and type hello",
        "open downloads",
        "open notepad again",
        "start",
        "start over",
        "word",
        "close notepad",
        // Two of them: which one?
        "open paint",
        // Often the settings, or the camera, of what they are looking at.
        "open settings",
        "open camera",
        "open regent",
        "open uninstall notepad++",
        "open uninstall notepad",
    ] {
        assert_eq!(opens(said), None, "{said}");
    }
}

/// "Display settings" was no app, and he clicked his way there (2026-12-28).
#[test]
fn a_page_of_settings_is_opened_like_an_app() {
    let mut apps: Vec<App> = App::settings().collect();
    apps.extend(App::listed(
        "Settings",
        "windows.immersivecontrolpanel!settings",
    ));
    for (said, id) in [
        ("display settings", "ms-settings:display"),
        ("the Wi-Fi settings", "ms-settings:network-wifi"),
        ("Bluetooth Settings", "ms-settings:bluetooth"),
        ("Windows Settings", "windows.immersivecontrolpanel!settings"),
        // Windows' own word for it, which models know.
        ("ms-settings:display", "ms-settings:display"),
    ] {
        assert_eq!(
            named(said, &apps).map(|app| app.id.as_str()),
            Some(id),
            "{said}"
        );
    }
    let asked = asked_to_open("open sound settings", &apps);
    assert_eq!(asked.map(|app| app.id.as_str()), Some("ms-settings:sound"));
    // One word that means many things stays the model's.
    assert_eq!(asked_to_open("open settings", &apps), None);
}
