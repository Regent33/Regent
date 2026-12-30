//! The Word writer against a layout like the ones the browser measures: every design
//! idea must arrive as the Word object a person would have used.

use super::super::tests_support::zip_entry;
use super::*;
use serde_json::{Value, json};

fn text(tag: &str, words: &str, extra: Value) -> Value {
    let mut block = json!({
        "kind": "text", "tag": tag, "align": "left", "lineHeight": 20.0, "lines": 1,
        "before": 6.0, "left": 0.0, "right": 0.0, "pageBreak": false,
        "shade": null, "edges": [null, null, null, null], "list": null,
        "runs": [{"text": words, "font": "Cambria", "size": 14.0, "bold": false, "italic": false,
                  "underline": false, "strike": false, "color": "1B1F24", "spacing": 0.0,
                  "highlight": null, "link": null, "br": false}],
    });
    for (key, value) in extra.as_object().unwrap() {
        block[key] = value.clone();
    }
    block
}

fn cell(blocks: Vec<Value>, shade: Value) -> Value {
    let line = json!({"color": "0E6E5C", "width": 4.0});
    json!({"blocks": blocks, "shade": shade, "span": 1, "edges": [null, null, null, line], "after": 8.0})
}

fn table(rows: Vec<Vec<Value>>) -> Value {
    json!({"kind": "table", "before": 0.0, "left": -10.0, "right": 0.0, "pageBreak": false,
           "widths": [400.0, 200.0], "rows": rows})
}

fn document(blocks: Vec<Value>, background: &str) -> (tempfile::TempDir, std::path::PathBuf) {
    let layout = json!({
        "paper": {"w": 816.0, "h": 1056.0, "margins": [57.6, 67.2, 57.6, 67.2]},
        "pages": [{"background": background, "notes": "", "blocks": blocks}],
    });
    let bytes = build(&serde_json::to_vec(&layout).unwrap()).unwrap();
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("flow.docx");
    std::fs::write(&path, bytes).unwrap();
    (dir, path)
}

#[test]
fn two_columns_become_one_borderless_table_with_the_sidebar_shaded() {
    let main = cell(vec![text("p", "Main column", json!({}))], Value::Null);
    let side = cell(vec![text("p", "Sidebar", json!({}))], json!("EEF6F4"));
    let (_dir, path) = document(vec![table(vec![vec![main, side]])], "FFFFFF");
    let xml = zip_entry(&path, "word/document.xml");
    assert_eq!(xml.matches("<w:tbl>").count(), 1, "{xml}");
    assert_eq!(xml.matches("<w:tc>").count(), 2);
    assert!(xml.contains("w:fill=\"EEF6F4\""), "sidebar field: {xml}");
    assert!(
        xml.contains("w:w=\"12240\"") && xml.contains("w:h=\"15840\""),
        "Letter paper"
    );
    assert!(
        xml.contains("w:left w:val=\"single\""),
        "the cell's own rule: {xml}"
    );
    assert!(
        !xml.contains("w:background"),
        "a white page has no page colour"
    );
}

#[test]
fn headings_reach_the_navigation_pane_and_each_list_counts_alone() {
    let list = |id: usize, index: usize, style: &str| json!({"list": {"id": id, "style": style, "index": index, "color": "CC0044"}});
    let (_dir, path) = document(
        vec![
            text("h2", "Experience", json!({"pageBreak": true})),
            text("li", "dot", list(0, 1, "disc")),
            text("li", "third", list(1, 3, "decimal")),
            text("li", "alpha", list(2, 1, "lower-alpha")),
        ],
        "FBF7F0",
    );
    let xml = zip_entry(&path, "word/document.xml");
    assert!(xml.contains("<w:outlineLvl w:val=\"1\""), "{xml}");
    assert!(xml.contains("<w:pageBreakBefore"), "{xml}");
    assert!(
        xml.contains("<w:background w:color=\"FBF7F0\""),
        "page colour: {xml}"
    );
    assert!(zip_entry(&path, "word/settings.xml").contains("displayBackgroundShape"));
    let lists = zip_entry(&path, "word/numbering.xml");
    for id in 2..5 {
        // Number 1 is the library's own; one id used twice would mix two lists up.
        let list = format!("<w:abstractNum w:abstractNumId=\"{id}\"");
        assert_eq!(lists.matches(&list).count(), 1, "{lists}");
        assert!(xml.contains(&format!("<w:numId w:val=\"{id}\"")), "{xml}");
    }
    assert!(lists.contains("<w:start w:val=\"3\""), "{lists}");
    assert!(lists.contains("lowerLetter"), "{lists}");
}

#[test]
fn links_stay_links_touching_tables_stay_apart_and_a_bad_picture_is_skipped() {
    let mut linked = text("p", "site", json!({}));
    linked["runs"][0]["link"] = json!("https://example.com/a");
    let row = || vec![vec![cell(vec![], Value::Null)]];
    let picture = |src: &str| {
        json!({"kind": "image", "before": 0.0, "left": 0.0, "right": 0.0, "pageBreak": false,
               "w": 50.0, "h": 50.0, "src": src})
    };
    let (_dir, path) = document(
        vec![
            linked,
            table(row()),
            table(row()),
            picture("data:image/png;base64,AAAA"),
            picture(""),
        ],
        "FFFFFF",
    );
    let xml = zip_entry(&path, "word/document.xml");
    assert!(xml.contains("<w:hyperlink"), "{xml}");
    assert!(zip_entry(&path, "word/_rels/document.xml.rels").contains("https://example.com/a"));
    assert!(
        !xml.contains("</w:tbl><w:tbl>"),
        "Word would join them: {xml}"
    );
    assert!(!xml.contains("<w:drawing"), "{xml}");
}

#[test]
fn a_layout_that_is_not_one_is_an_error_not_a_panic() {
    assert!(build(b"{}").unwrap_err().contains("not readable"));
}

#[test]
fn a_raised_number_stays_raised() {
    let mut power = text("p", "6", json!({}));
    power["runs"][0]["shift"] = json!("super");
    let (_dir, path) = document(vec![power], "FFFFFF");
    let xml = zip_entry(&path, "word/document.xml");
    assert!(xml.contains("w:vertAlign w:val=\"superscript\""), "{xml}");
}
