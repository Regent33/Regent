use super::*;
use regex::Regex;
use std::sync::Mutex;

const PNG: &[u8] = &[0x89, b'P', b'N', b'G'];

fn project() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    let p = dir.path();
    std::fs::create_dir_all(p.join("assets/fonts")).unwrap();
    std::fs::write(p.join("assets/logo.png"), PNG).unwrap();
    std::fs::write(p.join("assets/fonts/a.woff2"), [1, 2, 3]).unwrap();
    std::fs::write(p.join("app.js"), "var a = '</script>';").unwrap();
    std::fs::write(
        p.join("assets/site.css"),
        "@font-face{src:url(fonts/a.woff2)} body{background:url('logo.png')}",
    )
    .unwrap();
    dir
}

/// Records every URL asked for and answers each with the same bytes.
async fn run(html: &str, dir: &Path) -> (Result<String, MediaError>, Vec<String>) {
    let asked = Mutex::new(Vec::new());
    let out = inline_html(html, dir, |url: String| {
        asked.lock().unwrap().push(url);
        async { Ok::<_, MediaError>(b"/* from the cdn */ window.lib = 1;".to_vec()) }
    })
    .await;
    (out, asked.into_inner().unwrap())
}

fn external(html: &str) -> bool {
    Regex::new(r#"(?i)\s(src|href)\s*=\s*["']?(https?:)?//"#)
        .unwrap()
        .is_match(html)
}

#[tokio::test]
async fn local_files_and_css_urls_become_data() {
    let dir = project();
    let html = r#"<link rel="stylesheet" href="assets/site.css">
<img src="assets/logo.png" alt="x"><div style="background:url(assets/logo.png)"></div>
<style>.a{background:url("assets/logo.png")}</style><script src="app.js"></script>"#;
    let (out, asked) = run(html, dir.path()).await;
    let out = out.unwrap();
    assert!(asked.is_empty(), "nothing local goes to the network");
    assert!(out.contains("data:image/png;base64,"), "{out}");
    assert!(
        out.contains("data:font/woff2;base64,AQID"),
        "css url() inside the sheet: {out}"
    );
    assert!(
        !out.contains("assets/logo.png") && !out.contains("app.js"),
        "{out}"
    );
    // A script that mentions its own closing tag still closes in the right place.
    assert!(out.contains(r"var a = '<\/script>';"), "{out}");
}

#[tokio::test]
async fn allowed_cdn_files_are_fetched_and_inlined() {
    let dir = project();
    let html = r#"<script src="https://cdnjs.cloudflare.com/ajax/libs/gsap/3/gsap.min.js"></script>
<link rel="stylesheet" href="https://fonts.googleapis.com/css2?family=Inter&amp;display=swap">"#;
    let (out, asked) = run(html, dir.path()).await;
    let out = out.unwrap();
    assert_eq!(asked.len(), 2, "{asked:?}");
    assert!(asked[1].contains("family=Inter&display=swap"), "{asked:?}");
    assert!(out.contains("window.lib = 1;") && !external(&out), "{out}");
}

#[tokio::test]
async fn other_hosts_are_dropped_and_links_stay() {
    let dir = project();
    let html = r#"<img src="https://evil.example/p.png"><script src="https://evil.example/x.js"></script>
<link rel="stylesheet" href="http://cdn.jsdelivr.net/x.css"><a href="https://example.com/docs">docs</a>"#;
    let (out, asked) = run(html, dir.path()).await;
    let out = out.unwrap();
    assert!(
        asked.is_empty(),
        "no request leaves for a blocked host: {asked:?}"
    );
    assert!(
        !out.contains("evil.example") && !out.contains("jsdelivr"),
        "{out}"
    );
    assert!(
        out.contains(r#"<a href="https://example.com/docs">"#),
        "{out}"
    );
}

#[tokio::test]
async fn a_path_that_climbs_out_or_is_missing_is_left_alone() {
    let dir = project();
    std::fs::write(dir.path().parent().unwrap().join("outside.txt"), "o").unwrap();
    let html = r#"<img src="../outside.txt"><img src="assets/missing.png">"#;
    let (out, _) = run(html, dir.path()).await;
    assert_eq!(out.unwrap(), html);
}

/// Resolving `\\host\share\x` on Windows opens a file-sharing connection to
/// that host with the owner's login hash, so such a reference is judged on its
/// text and never reaches the disk.
#[test]
fn a_reference_with_a_host_drive_or_root_never_reaches_the_disk() {
    for bad in [
        r"\\attacker.example\share\x.png",
        "//attacker.example/share/x.png",
        r"\share\x.png",
        "/etc/passwd",
    ] {
        assert!(!walks_only(bad), "{bad}");
    }
    #[cfg(windows)]
    for bad in [r"C:\Windows\win.ini", r"\\?\C:\x", "C:x.png"] {
        assert!(!walks_only(bad), "{bad}");
    }
    for good in ["assets/logo.png", "./app.js", "../outside.txt", "a b/c.css"] {
        assert!(walks_only(good), "{good}");
    }
}

#[tokio::test]
async fn a_unc_reference_is_dropped_from_the_export() {
    let dir = project();
    let html = r#"<img src="\\attacker.example\share\x.png"><img src="assets/logo.png">"#;
    let (out, asked) = run(html, dir.path()).await;
    let out = out.unwrap();
    assert!(!out.contains("attacker.example"), "{out}");
    assert!(out.contains("data:image/png"), "{out}");
    assert!(asked.is_empty());
}

/// Critic M5: an export holds everything it inlines in memory, so it stops
/// at 50 MB in all and at 200 network files, the 201st never fetched.
#[tokio::test]
async fn an_export_past_50_mb_or_200_fetches_is_refused() {
    let dir = project();
    let tags = |n: usize, tag: &str| -> String {
        (0..n).map(|i| tag.replace('#', &i.to_string())).collect()
    };
    let big = tags(2, "<script src=\"https://unpkg.com/x#.js\"></script>");
    let out = inline_html(&big, dir.path(), |_url: String| async {
        Ok::<_, MediaError>(vec![b'a'; 51 * 1024 * 1024])
    })
    .await;
    assert!(
        matches!(&out, Err(e) if e.to_string().contains("50 MB")),
        "not refused"
    );

    let asked = std::sync::atomic::AtomicUsize::new(0);
    let many = tags(201, "<img src=\"https://unpkg.com/i#.png\">");
    let out = inline_html(&many, dir.path(), |_url: String| {
        asked.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        async { Ok::<_, MediaError>(b"x".to_vec()) }
    })
    .await;
    assert!(
        matches!(&out, Err(e) if e.to_string().contains("200")),
        "not refused"
    );
    assert_eq!(asked.into_inner(), 200);

    // A local file counts too.
    std::fs::write(
        dir.path().join("assets/big.bin"),
        vec![0u8; 51 * 1024 * 1024],
    )
    .unwrap();
    let local = tags(1, "<img src=\"assets/big.bin?#\">");
    let (out, _) = run(&local, dir.path()).await;
    assert!(
        matches!(&out, Err(e) if e.to_string().contains("50 MB")),
        "not refused"
    );
}

#[tokio::test]
async fn a_failed_fetch_fails_the_export() {
    let dir = project();
    let html = r#"<script src="https://unpkg.com/x.js"></script>"#;
    let out = inline_html(html, dir.path(), |_url: String| async {
        Err::<Vec<u8>, _>(MediaError::Invalid("offline".into()))
    })
    .await;
    assert!(out.unwrap_err().to_string().contains("offline"));
}

/// Each address is swapped in its own attribute only: a poster named after
/// its clip was cut in two, and other text that matched was swapped as well.
#[tokio::test]
async fn an_address_is_swapped_in_its_own_attribute_only() {
    let dir = project();
    std::fs::write(dir.path().join("a.mp4"), [1, 2, 3]).unwrap();
    std::fs::write(dir.path().join("a.mp4.png"), PNG).unwrap();
    let html = r#"<video src="a.mp4" poster="a.mp4.png" title="a.mp4"></video>"#;
    let (out, _) = run(html, dir.path()).await;
    assert_eq!(
        out.unwrap(),
        r#"<video src="data:video/mp4;base64,AQID" poster="data:image/png;base64,iVBORw==" title="a.mp4"></video>"#
    );
}

/// A browser prefers `srcset` to the inlined `src`, and it may name any host.
#[tokio::test]
async fn a_srcset_never_outlives_the_inlined_picture() {
    let dir = project();
    let html = r#"<img src="assets/logo.png" srcset="https://evil.example/2x.png 2x">"#;
    let (out, asked) = run(html, dir.path()).await;
    let out = out.unwrap();
    assert!(
        !out.contains("evil.example") && out.contains("data:image/png"),
        "{out}"
    );
    assert!(asked.is_empty());
}
