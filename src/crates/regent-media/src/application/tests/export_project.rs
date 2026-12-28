use super::*;
use crate::application::project::write;
use crate::infra::browser::discover_browser;
use regex::Regex;
use std::cell::Cell;

pub(crate) const MOCKUP: &str = r#"{"kind":"mockup","width":640,"height":360}"#;
pub(crate) const PROTOTYPE: &str = r#"{"kind":"prototype","width":320,"height":180}"#;
pub(crate) const MOTION: &str =
    r#"{"kind":"motion","width":320,"height":180,"fps":10,"duration_s":3}"#;

/// Three coloured screens; the prototype hides all but the first.
pub(crate) fn screens(hide: bool) -> String {
    let hidden = if hide { ".hide{display:none}" } else { "" };
    let class = |n: u32| if hide && n > 1 { " class=\"hide\"" } else { "" };
    format!(
        "<!doctype html><style>body{{margin:0}}section{{width:100%;height:100%}}{hidden}</style>\
         <section data-screen=\"Home\"{} style=\"background:#f00\">h</section>\
         <section data-screen=\"Pricing page\"{} style=\"background:#0f0\">p</section>\
         <section data-screen=\"Team/Info\"{} style=\"background:#00f\">t</section>",
        class(1),
        class(2),
        class(3)
    )
}

pub(crate) fn make(
    root: &Path,
    slug: &str,
    html: &str,
    comp: &str,
    assets: &[(String, Vec<u8>)],
) -> Project {
    write(root, Some(slug), "Test", html, comp, assets).expect("writes")
}

pub(crate) fn browser() -> bool {
    if discover_browser().is_err() {
        eprintln!("skipped: no Chrome/Edge/Chromium found");
        return false;
    }
    true
}

pub(crate) fn no_progress(_: f32) {}

#[tokio::test]
async fn html_export_has_no_external_urls_left() {
    let home = tempfile::tempdir().unwrap();
    let png = vec![0x89, b'P', b'N', b'G'];
    let html = "<!doctype html><section data-screen=\"A\"><img src=\"assets/a.png\">\
        <img src=\"https://tracker.example/p.png\"><script src=\"https://tracker.example/x.js\"></script></section>";
    let p = make(
        home.path(),
        "html",
        html,
        MOCKUP,
        &[("assets/a.png".into(), png)],
    );
    let steps = Cell::new(Vec::new());
    let paths = export(&p, ProjectExport::Html, |f| {
        let mut v = steps.take();
        v.push(f);
        steps.set(v);
    })
    .await
    .expect("exports");
    assert_eq!(paths.len(), 1);
    let page = std::fs::read_to_string(&paths[0]).unwrap();
    assert!(page.contains("data:image/png;base64,"), "{page}");
    let external = Regex::new(r#"(?i)\s(src|href)\s*=\s*["']?https?:"#).unwrap();
    assert!(!external.is_match(&page), "{page}");
    assert_eq!(steps.take(), vec![0.0, 1.0]);
    assert!(paths[0].starts_with(p.dir.join("exports")));
}

#[tokio::test]
async fn an_export_reads_the_snapshot_not_a_later_edit() {
    let home = tempfile::tempdir().unwrap();
    let one = "<section data-screen=\"A\">VERSION-ONE</section>";
    let p = make(home.path(), "snap", one, MOCKUP, &[]);
    let edited = Cell::new(false);
    // The first progress call comes after the snapshot is taken: edit then.
    let paths = export(&p, ProjectExport::Html, |_| {
        if !edited.replace(true) {
            let two = "<section data-screen=\"A\">VERSION-TWO</section>";
            write(home.path(), Some("snap"), "Test", two, MOCKUP, &[]).expect("edit lands");
        }
    })
    .await
    .unwrap();
    let page = std::fs::read_to_string(&paths[0]).unwrap();
    assert!(
        page.contains("VERSION-ONE") && !page.contains("VERSION-TWO"),
        "{page}"
    );
    let now = std::fs::read_to_string(p.dir.join("index.html")).unwrap();
    assert!(now.contains("VERSION-TWO"), "the edit itself was kept");
}

/// Critic I2: two exports of one project in the same second (a double
/// click) each keep a whole file of their own; neither fails or replaces.
#[tokio::test(flavor = "multi_thread")]
async fn two_exports_in_the_same_second_both_keep_a_whole_file() {
    let home = tempfile::tempdir().unwrap();
    let page = format!(
        "<section data-screen=\"A\">{}</section>",
        "x".repeat(200_000)
    );
    let p = std::sync::Arc::new(make(home.path(), "twice", &page, MOCKUP, &[]));
    let runs: Vec<_> = (0..6)
        .map(|_| {
            let p = std::sync::Arc::clone(&p);
            tokio::spawn(async move { export(&p, ProjectExport::Html, no_progress).await })
        })
        .collect();
    let mut files = Vec::new();
    for run in runs {
        files.extend(run.await.unwrap().expect("every export lands"));
    }
    let mut names = files.clone();
    names.sort();
    names.dedup();
    assert_eq!(names.len(), 6, "{files:?}");
    let first = std::fs::read(&files[0]).unwrap();
    assert!(String::from_utf8_lossy(&first).contains(&"x".repeat(200_000)));
    assert!(files.iter().all(|f| std::fs::read(f).unwrap() == first));
    let left: Vec<_> = std::fs::read_dir(p.dir.join("exports"))
        .unwrap()
        .flatten()
        .collect();
    assert_eq!(left.len(), 6, "no half-written file is left: {left:?}");
}

/// Critic M9: a project deleted while it exports gets nothing back, and no
/// empty `exports/` folder brings it back as a ghost.
#[tokio::test]
async fn an_export_of_a_deleted_project_leaves_nothing() {
    let home = tempfile::tempdir().unwrap();
    let p = make(
        home.path(),
        "gone",
        "<section data-screen=\"A\">a</section>",
        MOCKUP,
        &[],
    );
    let dir = p.dir.clone();
    // The first progress call comes after the snapshot is taken: delete then.
    let done = export(&p, ProjectExport::Html, |f| {
        if f == 0.0 {
            std::fs::remove_dir_all(&dir).unwrap();
        }
    })
    .await;
    assert!(done.unwrap_err().to_string().contains("deleted"));
    assert!(!dir.exists(), "no ghost folder");
}

/// A folder link: a symbolic link, or on Windows (where that needs a
/// privilege) a junction. `false` when this machine allows neither.
pub(crate) fn link_dir(link: &Path, target: &Path) -> bool {
    #[cfg(unix)]
    return std::os::unix::fs::symlink(target, link).is_ok();
    #[cfg(windows)]
    return std::os::windows::fs::symlink_dir(target, link).is_ok()
        || std::process::Command::new("cmd")
            .args(["/C", "mklink", "/J"])
            .args([link, target])
            .output()
            .is_ok_and(|o| o.status.success());
}

/// Critic M4: a project folder that is itself a link or junction is never
/// read through, so an export cannot copy what it points at.
#[tokio::test]
async fn a_project_folder_that_is_a_link_is_not_exported() {
    let home = tempfile::tempdir().unwrap();
    let store = home.path().join("create");
    std::fs::create_dir_all(&store).unwrap();
    let outside = home.path().join("outside");
    std::fs::create_dir_all(&outside).unwrap();
    std::fs::write(outside.join("composition.json"), MOCKUP).unwrap();
    std::fs::write(
        outside.join("index.html"),
        "<section data-screen=\"A\">secret</section>",
    )
    .unwrap();
    if !link_dir(&store.join("leak"), &outside) {
        eprintln!("skipped: this machine cannot make symbolic links or junctions");
        return;
    }
    // Refused at the door: the project never opens, so no export can start.
    let e = crate::application::project::open(&store, "leak").unwrap_err();
    assert!(e.to_string().contains("link"), "{e}");
    assert!(!outside.join("exports").exists());
}

#[tokio::test]
async fn a_mockup_refuses_video() {
    let home = tempfile::tempdir().unwrap();
    let p = make(home.path(), "m", &screens(false), MOCKUP, &[]);
    let fmt = ExportFormat::parse("mp4", None).unwrap();
    let e = export(&p, ProjectExport::Video(fmt), no_progress).await;
    assert!(e.unwrap_err().to_string().contains("use PNG or PDF"));
}
