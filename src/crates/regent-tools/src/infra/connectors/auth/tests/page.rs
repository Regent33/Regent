use super::*;

#[test]
fn a_browser_gets_the_page_in_its_own_language() {
    for (asked, lang, title) in [
        ("en-US,en;q=0.9", "en", "Signed in"),
        ("fil-PH, en;q=0.8", "fil", "Naka-sign in ka na"),
        ("tl", "fil", "Naka-sign in ka na"),
        ("zh-TW,zh;q=0.9", "zh-Hant", "已登入"),
        ("zh-CN", "zh", "已登录"),
        ("pt-BR, fr;q=0.5", "fr", "C'est fait"),
        ("", "en", "Signed in"),
        // "filo" is not Filipino.
        ("filo;q=x, <script>", "en", "Signed in"),
    ] {
        let got = words(asked, &Outcome::Plan);
        assert_eq!((got.0, got.1), (lang, title), "{asked}");
    }
}

#[test]
fn no_title_needs_a_letter_the_headline_font_lacks() {
    for (lang, words) in super::super::words::WORDS {
        let chorus = ["en", "fil", "es", "de", "fr"].contains(&lang);
        for (title, _) in words {
            assert!(!chorus || title.is_ascii(), "{lang}: {title}");
        }
    }
}

#[test]
fn it_never_says_signed_in_when_it_was_not() {
    let failed = answer("en", &Outcome::Failed);
    assert!(failed.contains("<h1>Not signed in</h1>"));
    assert!(!failed.contains("ChatGPT plan"));
    let service = answer("en", &Outcome::Service("hugging-face"));
    assert!(service.contains("<h1>Connected</h1>") && !service.contains("ChatGPT plan"));
}

#[test]
fn a_connector_is_named_and_its_name_stays_a_name() {
    let page = |name| answer("en", &Outcome::Service(name));
    assert!(page("hugging-face").contains("Regent can use Hugging face now."));
    let odd = page("x<script>alert(1)</script>{day}");
    assert!(
        odd.contains("use X script alert(1) /script  day  now."),
        "{odd}"
    );
    assert_eq!(odd.matches("<script").count(), 1);
}

#[test]
fn everything_is_in_the_one_answer() {
    for asked in ["en", "ru", "ja"] {
        let all = answer(asked, &Outcome::Plan);
        let (head, page) = all.split_once("\r\n\r\n").unwrap();
        assert!(head.contains(&format!("Content-Length: {}\r\n", page.len())));
        for left in [
            "{lang}", "{title}", "{text}", "{day}", "{chorus}", "{script}",
        ] {
            assert!(!page.contains(left), "{left}");
        }
        assert!(!page.contains("http://") && !page.contains("https://"));
        assert!(!page.contains(['—', '–']));
        // The one script there is, and it takes the code out of the address.
        assert_eq!(page.matches("<script").count(), 1);
        assert!(page.contains(&format!("<script>{SCRIPT}</script>")));
        assert!(head.contains(&B64.encode(Sha256::digest(SCRIPT))));
    }
}
