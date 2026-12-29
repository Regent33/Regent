use super::*;

const fn rect(x: i32, y: i32, width: i32, height: i32) -> Rect {
    Rect {
        x,
        y,
        width,
        height,
    }
}

fn window(id: isize, program: &str, about: &str, title: &str, r: Rect) -> Window {
    Window {
        id,
        owner: id,
        program: program.into(),
        about: about.into(),
        title: title.into(),
        rect: r,
        solid: true,
    }
}

fn names(of: &[&str]) -> Vec<String> {
    of.iter().map(|n| (*n).to_owned()).collect()
}

const FULL: Rect = rect(0, 0, 100, 100);

#[test]
fn an_app_is_known_by_program_by_name_or_by_its_page() {
    let is = |program: &str, about: &str, title: &str, name: &str| {
        is_named(&window(1, program, about, title, FULL), &names(&[name]))
    };
    assert!(is("1Password", "", "", "1 password"));
    assert!(is("1Password", "", "", "1Password.exe"));
    assert!(is("chrome", "Google Chrome", "News", "google chrome"));
    assert!(is("WhatsApp.Root", "", "", "WhatsApp"));
    // A Store app's window belongs to Windows' own frame program.
    assert!(is("ApplicationFrameHost", "", "Calculator", "calculator"));
    assert!(is("ApplicationFrameHost", "", "Inbox - Mail", "Mail"));
    // Its web page, in any browser.
    let page = "(3) WhatsApp - Google Chrome";
    assert!(is("chrome", "Google Chrome", page, "WhatsApp"));
    let page = "WhatsApp and 3 more pages - Personal - Edge";
    assert!(is("msedge", "", page, "WhatsApp"));
}

#[test]
fn a_page_that_only_mentions_the_name_stays() {
    let is = |title: &str, name: &str| {
        let page = window(1, "chrome", "Google Chrome", title, FULL);
        is_named(&page, &names(&[name]))
    };
    assert!(!is("Signal processing - Google Chrome", "Signal"));
    assert!(!is("How to use WhatsApp - Google Chrome", "WhatsApp"));
    assert!(!is("(draft) Notes - Google Chrome", "draft"));
}

#[test]
fn an_empty_name_hides_nothing() {
    let untitled = window(1, "", "", "", FULL);
    assert!(!is_named(&untitled, &names(&["", "  ", "...", ".exe"])));
    assert!(shown_parts(&[untitled], &[]).is_empty());
}

#[test]
fn its_dialogs_and_menus_are_hidden_with_it() {
    let page = window(1, "chrome", "", "WhatsApp - Chrome", FULL);
    let mut dialog = window(2, "chrome", "", "Open", rect(20, 20, 10, 10));
    dialog.owner = 1;
    let other = window(3, "chrome", "", "News - Chrome", rect(200, 0, 50, 50));
    let all = [dialog, page, other];
    assert_eq!(hidden(&all, &names(&["WhatsApp"])), [2, 1]);
}

fn area(parts: &[Rect]) -> i32 {
    parts.iter().map(|p| p.width * p.height).sum()
}

#[test]
fn only_what_shows_of_it_is_blacked_out() {
    let chat = window(1, "Signal", "", "Signal", rect(0, 0, 400, 300));
    let editor = window(2, "notepad", "", "Notes", rect(100, 100, 200, 100));
    let hide = names(&["signal"]);
    assert_eq!(
        shown_parts(&[chat.clone(), editor.clone()], &hide),
        [chat.rect],
        "in front, all of it"
    );
    let parts = shown_parts(&[editor.clone(), chat.clone()], &hide);
    let hole = (200 - 2 * CORNER) * (100 - 2 * CORNER);
    assert_eq!(area(&parts), 400 * 300 - hole, "a window over it stays");
    // One that covers all of it leaves nothing to hide.
    let wide = window(3, "word", "", "Doc", rect(-50, -50, 600, 500));
    assert!(shown_parts(&[wide, chat.clone()], &hide).is_empty());
    // Glass hides nothing behind it.
    let mut glass = editor;
    glass.solid = false;
    assert_eq!(shown_parts(&[glass, chat.clone()], &hide), [chat.rect]);
}

#[test]
fn one_hidden_window_does_not_uncover_another() {
    let a = window(1, "Signal", "", "", rect(0, 0, 100, 100));
    let b = window(2, "Signal", "", "", rect(50, 0, 100, 100));
    let parts = shown_parts(&[a, b], &names(&["Signal"]));
    assert_eq!(parts, [rect(0, 0, 100, 100), rect(50, 0, 100, 100)]);
}

#[test]
fn the_blacked_out_pixels_are_exactly_those() {
    // A monitor to the left of the main one, as white pixels.
    let place = rect(-10, 5, 10, 6);
    let mut pixels = vec![255u8; 10 * 6 * 4];
    let parts = [rect(-8, 6, 3, 2), rect(-1, 0, 50, 7), rect(100, 100, 5, 5)];
    black_out(&mut pixels, place, &parts);
    let black: Vec<(i32, i32)> = pixels
        .as_chunks::<4>()
        .0
        .iter()
        .enumerate()
        .filter(|(_, p)| **p == [0, 0, 0, 0])
        .map(|(i, _)| (i as i32 % 10 - 10, i as i32 / 10 + 5))
        .collect();
    let expected = [
        (-1, 5),
        (-8, 6),
        (-7, 6),
        (-6, 6),
        (-1, 6),
        (-8, 7),
        (-7, 7),
        (-6, 7),
    ];
    assert_eq!(black, expected);
}
