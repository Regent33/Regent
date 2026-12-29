//! A PDF can end the program that reads it. That program is never the engine
//! (blind audit 2026-12-28).

use regent_tools::{ToolCatalog, ToolContext, read_pdfs_with, register_read_document_tool};
use serde_json::{Value, json};
use std::path::Path;
use std::sync::Arc;

fn pdf(path: &Path, objects: &[String]) {
    let mut bytes = String::from("%PDF-1.4\n");
    let mut places = Vec::new();
    for (n, object) in objects.iter().enumerate() {
        places.push(bytes.len());
        bytes += &format!("{} 0 obj\n{object}\nendobj\n", n + 1);
    }
    let table = bytes.len();
    bytes += &format!("xref\n0 {}\n0000000000 65535 f \n", objects.len() + 1);
    for place in places {
        bytes += &format!("{place:010} 00000 n \n");
    }
    bytes += &format!(
        "trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{table}\n%%EOF\n",
        objects.len() + 1
    );
    std::fs::write(path, bytes).unwrap();
}

fn stream(words: &str, more: &str) -> String {
    format!(
        "<< /Length {} {more} >>\nstream\n{words}\nendstream",
        words.len()
    )
}

fn page(contents: &str, resources: &str, last: String) -> Vec<String> {
    vec![
        "<< /Type /Catalog /Pages 2 0 R >>".into(),
        "<< /Type /Pages /Kids [3 0 R] /Count 1 >>".into(),
        format!(
            "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 200 200] /Contents 4 0 R \
             /Resources << {resources} >> >>"
        ),
        stream(contents, ""),
        last,
    ]
}

async fn read(path: &Path) -> Value {
    let mut catalog = ToolCatalog::new();
    register_read_document_tool(&mut catalog).unwrap();
    let ctx = ToolContext::new(std::env::temp_dir(), Arc::new(regent_tools::DenyAll));
    let args = json!({"path": path}).to_string();
    let result = catalog.dispatch("read_document", &args, &ctx).await;
    serde_json::from_str(&result).unwrap()
}

#[tokio::test]
async fn a_pdf_that_draws_itself_ends_only_its_reader() {
    read_pdfs_with(env!("CARGO_BIN_EXE_regent-deacon").into());
    let dir = tempfile::tempdir().unwrap();
    let good = dir.path().join("good.pdf");
    let font = "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>";
    let words = "BT /F1 12 Tf 10 10 Td (A quiet morning by the harbour, and nothing else) Tj ET";
    pdf(
        &good,
        &page(words, "/Font << /F1 5 0 R >>", font.to_owned()),
    );
    let text = read(&good).await["text"].to_string();
    assert!(text.contains("quiet morning"), "{text}");

    let endless = dir.path().join("endless.pdf");
    let itself =
        "/Type /XObject /Subtype /Form /BBox [0 0 9 9] /Resources << /XObject << /X 5 0 R >> >>";
    let form = stream("/X Do", itself);
    pdf(&endless, &page("/X Do", "/XObject << /X 5 0 R >>", form));
    let said = read(&endless).await["error"].to_string();
    assert!(said.contains("PDF extraction failed"), "{said}");
}
