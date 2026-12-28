//! Documents the model designs itself: the checks before the browser, and the round
//! trip through it. The attacks on the page itself are tested where the lock lives
//! (`runtime/lockdown.test.ts` in the CLI).

use super::super::renderer;
use super::super::tests_support::{create, zip_entry, zip_names};
use super::super::theme;
use super::*;
use crate::domain::contracts::{DenyAll, ToolExecutor};
use std::sync::Arc;

fn spec(value: Value) -> DocumentSpec {
    serde_json::from_value(value).unwrap()
}

#[test]
fn html_counts_only_when_it_says_something_and_never_for_excel() {
    assert!(is_authored(&spec(
        json!({"format": "pdf", "html": "<h1>Invoice</h1>"})
    )));
    assert!(!is_authored(&spec(
        json!({"format": "pdf", "html": "   \n\t "})
    )));
    assert!(!is_authored(&spec(
        json!({"format": "xlsx", "html": "<h1>x</h1>"})
    )));
}

#[test]
fn oversized_markup_is_refused_rather_than_handed_to_the_browser() {
    let half = "x".repeat(MAX_AUTHORED_HTML / 2 + 1);
    let huge = spec(json!({"format": "pdf", "html": half, "css": half}));
    let err = huge.validate().unwrap_err();
    assert!(err.contains("over the"), "the limit is stated: {err}");
}

#[test]
fn a_deck_without_slides_in_it_is_told_what_a_slide_is() {
    let deck = spec(json!({"format": "pptx", "html": "<h1>Pitch</h1>"}));
    assert!(deck.validate().unwrap_err().contains("class=\"slide\""));
    let deck = spec(json!({"format": "pptx", "html": "<section class=\"slide\">x</section>"}));
    assert!(deck.validate().is_ok(), "no `slides` needed beside it");
}

#[test]
fn a_theme_lies_under_a_design_only_when_asked_for_or_when_there_is_no_design() {
    let look = theme::resolve(Some(&theme::ThemeChoice::Named("royal".into())), "seed");
    let css = |extra: Value| {
        let mut args = json!({"format": "pdf", "html": "<p>x</p>"});
        args.as_object_mut()
            .unwrap()
            .extend(extra.as_object().unwrap().clone());
        job("pdf", &spec(args), &look)["css"]
            .as_str()
            .unwrap()
            .to_owned()
    };
    let asked = css(json!({"css": "p{color:red}", "theme": "royal"}));
    assert!(asked.contains("--accent:#6D4AC4"), "{asked}");
    assert!(asked.ends_with("p{color:red}"), "{asked}");
    assert!(css(json!({})).contains("--accent:#6D4AC4"));
    assert_eq!(css(json!({"css": "p{color:red}"})), "p{color:red}");
}

/// The tool's own answer, or nothing on a machine without the renderer or a browser.
async fn made(dir: &tempfile::TempDir, args: Value) -> Option<Value> {
    renderer::find_renderer()?;
    let ctx = ToolContext::new(dir.path().to_path_buf(), Arc::new(DenyAll));
    let tool = super::super::CreateDocumentTool;
    let made: Value = serde_json::from_str(&tool.execute(args, &ctx).await.unwrap()).unwrap();
    let error = made["error"].as_str().unwrap_or_default();
    (!error.contains("no Chrome/Edge")).then_some(made)
}

/// The whole path, when this machine has the renderer and a browser: an authored
/// document keeps its text, a script and a page redirect in it do nothing, and an
/// edit patches the saved HTML.
#[tokio::test]
async fn an_authored_pdf_prints_its_text_and_ignores_script_and_redirect() {
    let dir = tempfile::tempdir().unwrap();
    let args = json!({
        "format": "pdf", "path": "invoice.pdf",
        "html": "<meta http-equiv=\"refresh\" content=\"0;url=file:///C:/Windows/win.ini\">\
                 <script>document.body.innerHTML='HIJACKED'</script><h1>InvoiceToken</h1>",
    });
    let Some(made) = made(&dir, args).await else {
        return;
    };
    assert!(
        made["preview"].is_string(),
        "a design comes with its picture: {made}"
    );
    let text = |path: &Path| -> String {
        let text = pdf_extract::extract_text(path).unwrap();
        text.chars().filter(|c| !c.is_whitespace()).collect()
    };
    let path = dir.path().join("invoice.pdf");
    assert!(text(&path).contains("InvoiceToken"), "{}", text(&path));
    assert!(!text(&path).contains("HIJACKED"));

    let edit = json!({"format": "pdf", "path": "invoice.pdf", "operation": "edit",
                      "patch": {"html": "<h1>RevisedToken</h1>"}, "preview": false});
    create(&dir, edit).await;
    assert!(text(&path).contains("RevisedToken"));
}

#[tokio::test]
async fn an_authored_word_file_holds_real_text_and_its_picture() {
    let dir = tempfile::tempdir().unwrap();
    image::RgbImage::from_pixel(8, 4, image::Rgb([16, 161, 155]))
        .save(dir.path().join("logo.png"))
        .unwrap();
    let args = json!({
        "format": "docx", "path": "letter.docx", "images": {"logo": {"path": "logo.png"}},
        "html": "<h1>LetterToken</h1><img src=\"logo\" width=\"80\" height=\"40\"><p>Body</p>",
    });
    let Some(made) = made(&dir, args).await else {
        return;
    };
    assert!(
        made.get("error").is_none() && made.get("image_notes").is_none(),
        "{made}"
    );
    let path = dir.path().join("letter.docx");
    let page = zip_entry(&path, "word/document.xml");
    assert!(
        page.contains("LetterToken") && page.contains("w:outlineLvl"),
        "{page}"
    );
    let names = zip_names(&path);
    assert!(
        names.iter().any(|n| n.starts_with("word/media/")),
        "{names:?}"
    );
}
