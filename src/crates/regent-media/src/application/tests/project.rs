use super::*;
use std::collections::BTreeSet;
use std::fs;

const MOTION: &str = r#"{"kind":"motion","width":640,"height":360,"fps":30,"duration_s":2}"#;
const MOCKUP: &str = r#"{"kind":"mockup","width":640,"height":360}"#;
const PAGE: &str = "<!doctype html><body><h1>one</h1></body>";
const SCREENS: &str = "<section data-screen=\"Home\">a</section>";

fn put(root: &Path, slug: Option<&str>, title: &str, html: &str) -> Result<Project, MediaError> {
    write(root, slug, title, html, MOTION, &[])
}

fn read(p: &Project, name: &str) -> String {
    fs::read_to_string(p.dir.join(name)).unwrap()
}

fn problem<T>(r: Result<T, MediaError>) -> String {
    r.map(|_| ()).unwrap_err().to_string()
}

#[test]
fn a_bad_composition_writes_nothing_and_keeps_the_last_version() {
    let home = tempfile::tempdir().unwrap();
    let root = home.path();
    // Nothing exists yet: a bad first write leaves no folder behind.
    let bad = |json: &str, html: &str| write(root, Some("demo"), "Demo", html, json, &[]);
    assert!(problem(bad("{not json", PAGE)).contains("composition.json"));
    assert!(!root.join("demo").exists());

    let good = put(root, Some("demo"), "Demo", PAGE).unwrap();
    let odd = r#"{"kind":"motion","width":641,"height":360,"fps":30,"duration_s":2}"#;
    assert!(problem(bad(odd, PAGE)).contains("even"));
    assert!(problem(bad(MOCKUP, PAGE)).contains("data-screen"));
    assert!(problem(bad(MOTION, "  ")).contains("index.html"));
    let late = r#"{"kind":"motion","width":640,"height":360,"fps":30,"duration_s":9999}"#;
    assert!(problem(bad(late, "<p>x</p>")).contains("duration_s"));

    assert_eq!(read(&good, "index.html"), PAGE);
    assert!(
        !good.dir.join("versions").exists(),
        "no snapshot for a refused write"
    );
    assert_eq!(get(root, "demo").unwrap().version, 1);
}

#[test]
fn an_edit_snapshots_the_previous_version() {
    let home = tempfile::tempdir().unwrap();
    let first = put(home.path(), None, "Logo sting", PAGE).unwrap();
    assert_eq!(first.slug, "logo-sting");
    let second = put(home.path(), Some("logo-sting"), "Logo sting", "<p>two</p>").unwrap();
    assert_eq!(read(&second, "index.html"), "<p>two</p>");
    assert_eq!(read_snapshot(&second, 1, "index.html"), PAGE);
    assert!(second.dir.join("versions/1/composition.json").is_file());
    let detail = get(home.path(), "logo-sting").unwrap();
    assert_eq!((detail.version, detail.versions.clone()), (2, vec![1]));
}

fn read_snapshot(p: &Project, n: u32, name: &str) -> String {
    fs::read_to_string(p.dir.join(format!("versions/{n}")).join(name)).unwrap()
}

#[test]
fn restore_brings_a_version_back() {
    let home = tempfile::tempdir().unwrap();
    let root = home.path();
    put(root, Some("a"), "A", PAGE).unwrap();
    put(root, Some("a"), "A", "<p>two</p>").unwrap();
    let back = restore(root, "a", 1).unwrap();
    assert_eq!(read(&back, "index.html"), PAGE);
    // What was current is kept too, so a restore never loses work.
    assert_eq!(read_snapshot(&back, 2, "index.html"), "<p>two</p>");
    assert_eq!(get(root, "a").unwrap().version, 3);
    assert!(problem(restore(root, "a", 9)).contains("version 9"));
}

#[test]
fn the_last_write_can_be_taken_back() {
    let home = tempfile::tempdir().unwrap();
    let root = home.path();
    put(root, Some("a"), "A", PAGE).unwrap();
    put(root, Some("a"), "A", "<p>two</p>").unwrap();
    discard_last_write(root, "a").unwrap();
    let now = get(root, "a").unwrap();
    assert_eq!(now.version, 1);
    assert_eq!(fs::read_to_string(root.join("a/index.html")).unwrap(), PAGE);
    // The first version has nothing before it: the project goes away.
    discard_last_write(root, "a").unwrap();
    assert!(!root.join("a").exists());
}

/// Critic I4: a version holds its assets too, so "the last good version" is
/// the one that really existed.
#[test]
fn a_rollback_and_a_restore_bring_that_versions_assets_back() {
    let home = tempfile::tempdir().unwrap();
    let root = home.path();
    let save = |assets: &[(&str, u8)]| {
        let assets: Vec<(String, Vec<u8>)> = assets
            .iter()
            .map(|(p, b)| ((*p).to_owned(), vec![*b]))
            .collect();
        write(root, Some("a"), "A", PAGE, MOTION, &assets).unwrap();
    };
    let hero = || fs::read(root.join("a/assets/hero.png")).unwrap();
    save(&[("assets/hero.png", 1)]);
    save(&[("assets/hero.png", 2)]);
    // An edit that replaces the asset (and adds one), then fails, is taken
    // back whole: the old picture returns and the new one goes.
    save(&[("assets/hero.png", 3), ("assets/extra.png", 9)]);
    discard_last_write(root, "a").unwrap();
    assert_eq!(hero(), [2]);
    assert!(!root.join("a/assets/extra.png").exists());
    // A restore brings that version's assets back, and keeps what it replaced.
    restore(root, "a", 1).unwrap();
    assert_eq!(hero(), [1]);
    restore(root, "a", 2).unwrap();
    assert_eq!(hero(), [2]);
    // A version saved before versions kept assets has none: the current ones stay.
    fs::remove_dir_all(root.join("a/versions/1/assets")).unwrap();
    restore(root, "a", 1).unwrap();
    assert_eq!(hero(), [2]);
}

#[test]
fn slugs_are_unique_ascii_and_short() {
    let home = tempfile::tempdir().unwrap();
    let root = home.path();
    let title = "Café ☕ launch — v2";
    let a = put(root, None, title, PAGE).unwrap();
    let b = put(root, None, title, PAGE).unwrap();
    assert_eq!(
        (a.slug.as_str(), b.slug.as_str()),
        ("cafe-launch-v2", "cafe-launch-v2-2")
    );
    // The title is kept verbatim, whatever the slug made of it.
    assert_eq!(a.comp.title.as_deref(), Some(title));
    assert!(read(&a, "composition.json").contains("Café ☕ launch — v2"));

    let long = "word ".repeat(80);
    let taken: BTreeSet<String> = ["creation".into()].into();
    let s = slug_for(&long, &BTreeSet::new());
    assert!(s.len() <= 48 && !s.ends_with('-'), "{s}");
    assert_eq!(slug_for("日本語 ☕", &taken), "creation-2");
    // A suffix never pushes a long slug past the limit.
    let full = slug_for(&long, &BTreeSet::new());
    let next = slug_for(&long, &[full].into());
    assert!(next.len() <= 48 && next.ends_with("-2"), "{next}");
}

#[test]
fn an_asset_path_cannot_climb_out() {
    let home = tempfile::tempdir().unwrap();
    let root = home.path();
    for path in [
        "../x.png",
        "assets/../../x.png",
        "/abs.png",
        "C:\\x.png",
        "assets\\..\\..\\x.png",
        "logo.png",
        "assets/",
        "assets/./a/../b.png",
    ] {
        let e = problem(write(
            root,
            Some("a"),
            "A",
            PAGE,
            MOTION,
            &[(path.into(), vec![1])],
        ));
        assert!(e.contains("asset"), "{path}: {e}");
    }
    assert!(!root.join("a").exists(), "nothing was written");
    let ok = write(
        root,
        Some("a"),
        "A",
        PAGE,
        MOTION,
        &[("assets/img/logo.png".into(), vec![1, 2])],
    );
    assert_eq!(
        fs::read(ok.unwrap().dir.join("assets/img/logo.png")).unwrap(),
        [1, 2]
    );

    let big = vec![0u8; 26 * 1024 * 1024];
    let two = [
        ("assets/a.bin".to_owned(), big.clone()),
        ("assets/b.bin".to_owned(), big),
    ];
    assert!(problem(write(root, Some("b"), "B", PAGE, MOTION, &two)).contains("50 MB"));
}

#[test]
fn only_a_plain_slug_names_a_project() {
    let home = tempfile::tempdir().unwrap();
    for slug in ["../evil", "Up", "a/b", "", &"x".repeat(49), "a b"] {
        assert!(
            problem(put(home.path(), Some(slug), "T", PAGE)).contains("slug"),
            "{slug}"
        );
        assert!(get(home.path(), slug).is_err(), "{slug}");
    }
}

#[test]
fn list_and_get_describe_projects_and_their_exports() {
    let home = tempfile::tempdir().unwrap();
    let root = home.path();
    assert!(list(root).is_empty());
    put(root, Some("one"), "One", PAGE).unwrap();
    let screens = write(root, Some("two"), "Two", SCREENS, MOCKUP, &[]).unwrap();
    fs::create_dir_all(screens.dir.join("exports")).unwrap();
    fs::write(screens.dir.join("exports/home.png"), [0u8; 3]).unwrap();
    let all = list(root);
    assert_eq!(all.len(), 2);
    let two = all.iter().find(|p| p.slug == "two").unwrap();
    assert_eq!((two.title.as_str(), two.kind), ("Two", Kind::Mockup));
    // A motion's timing is in the summary, so the page can run a scrub bar.
    let one = all.iter().find(|p| p.slug == "one").unwrap();
    assert_eq!((one.fps, one.duration_s), (Some(30), Some(2.0)));
    assert_eq!((two.fps, two.duration_s), (None, None));
    // A PNG export is a folder of screens (M8); a run's own half-written file
    // is not an export yet.
    fs::create_dir_all(screens.dir.join("exports/two-1/sub")).unwrap();
    fs::write(screens.dir.join("exports/two-1/Home.png"), [0u8; 4]).unwrap();
    fs::write(screens.dir.join("exports/two.partial-1f.html"), [0u8; 9]).unwrap();
    let detail = get(root, "two").unwrap();
    let mut exports: Vec<(&str, u64)> = detail
        .exports
        .iter()
        .map(|e| (e.name.as_str(), e.bytes))
        .collect();
    exports.sort_unstable();
    assert_eq!(exports, [("home.png", 3), ("two-1", 4)]);
    assert!(problem(get(root, "nope")).contains("nope"));
}
