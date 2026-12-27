use super::*;

fn apps() -> Vec<App> {
    ["Notepad", "Paint", "Paint", "Snipping Tool", "Tool Box"]
        .iter()
        .enumerate()
        .filter_map(|(i, name)| App::listed(name, &format!("id-{i}")))
        .collect()
}

#[test]
fn only_an_app_in_the_list_can_be_opened() {
    let apps = apps();
    assert_eq!(pick("Notepad", &apps).unwrap().id, "id-0");
    for not_an_app in ["cmd /c del", r"C:\Windows\notepad.exe", "", "  "] {
        let refused = pick(not_an_app, &apps).unwrap_err();
        assert!(refused.contains("no installed app"), "{refused}");
    }
}

#[test]
fn a_name_that_fits_several_asks_which() {
    let refused = pick("tool", &apps()).unwrap_err();
    assert_eq!(refused, "which one? installed: Snipping Tool, Tool Box");
    assert!(pick("paint", &apps()).unwrap_err().contains("which one?"));
}

/// The list read in this process is the one Windows gives a script, id for
/// id, only sooner. Prints numbers, never the names of this computer's apps.
#[cfg(windows)]
#[tokio::test]
#[ignore = "reads this computer's Start menu"]
async fn the_start_menu_is_read_whole_and_quickly() {
    let began = Instant::now();
    let mine = os::installed().unwrap();
    let took = began.elapsed();
    let began = Instant::now();
    let script = "[Console]::OutputEncoding = [Text.Encoding]::UTF8; \
                  Get-StartApps | ForEach-Object { $_.AppID }";
    let theirs = super::super::powershell::run_ps(script).await.unwrap();
    let theirs: Vec<&str> = theirs.lines().map(str::trim).collect();
    let missed = theirs
        .iter()
        .filter(|id| !mine.iter().any(|(_, m)| m == *id));
    let missed = missed.count();
    println!(
        "{} apps in {took:?}, a script {} in {:?}",
        mine.len(),
        theirs.len(),
        began.elapsed()
    );
    assert_eq!((missed, mine.is_empty()), (0, false));
}
