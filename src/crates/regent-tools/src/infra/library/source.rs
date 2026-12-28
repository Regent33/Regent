//! Reading a file or a web page for the Library, on this PC alone. What a
//! model gets to see, and what that costs, is the owner's to say yes to first.

use crate::infra::{net, read_document, web_search};
use regent_graph::library::{Source, safe_name, visible};
use std::path::Path;

/// The largest file, and the largest web page.
const LARGEST_FILE: u64 = 20 * 1024 * 1024;
const LARGEST_PAGE: usize = 5 * 1024 * 1024;
const PAGE_SECS: u64 = 20;

/// What `from`, a path or an http(s) address, holds. The address goes through
/// the same checks as `web_fetch`.
pub async fn read_source(from: &str) -> Result<Source, String> {
    let from = from.trim();
    let start = from.get(..8).unwrap_or(from).to_ascii_lowercase();
    let (name, bytes, text) = if start.starts_with("http://") || start == "https://" {
        let page = net::guarded_get_bytes(from, LARGEST_PAGE, PAGE_SECS).await?;
        web_page(from, page)?
    } else {
        file(Path::new(from)).await?
    };
    let text = visible(&text).trim().to_owned();
    if text.is_empty() {
        return Err(format!(
            "no text found in {name}. A scanned document is only pictures: Regent can't add it yet."
        ));
    }
    Ok(Source {
        name,
        from: from.to_owned(),
        bytes,
        text,
    })
}

type Read = (String, Vec<u8>, String);

async fn file(path: &Path) -> Result<Read, String> {
    let shown = path.display();
    let about = tokio::fs::metadata(path)
        .await
        .map_err(|e| format!("can't open {shown}: {e}"))?;
    if !about.is_file() {
        return Err(format!("{shown} is not a file"));
    }
    if about.len() > LARGEST_FILE {
        return Err(format!("{shown} is larger than 20 MB"));
    }
    let ext = path.extension().unwrap_or_default().to_string_lossy();
    let ext = ext.to_ascii_lowercase();
    let bytes = tokio::fs::read(path)
        .await
        .map_err(|e| format!("can't read {shown}: {e}"))?;
    let text = match ext.as_str() {
        "md" | "markdown" | "txt" | "csv" => String::from_utf8(bytes.clone())
            .map_err(|_| format!("{shown} is not UTF-8 text. Save it as UTF-8 and try again."))?,
        "html" | "htm" => web_search::html_to_text(&String::from_utf8_lossy(&bytes)),
        "pdf" | "docx" | "pptx" | "xlsx" | "xlsm" | "xls" | "ods" => {
            read_document::local_text(path, &ext).await?
        }
        _ => {
            return Err(format!(
                "{shown}: use md, txt, csv, html, pdf, docx, pptx, xlsx or ods"
            ));
        }
    };
    let stem = path.file_stem().unwrap_or_default().to_string_lossy();
    let stem = safe_name(&stem).unwrap_or_else(|| "source".to_owned());
    Ok((format!("{stem}.{ext}"), bytes, text))
}

fn web_page(address: &str, (status, bytes): (u16, Vec<u8>)) -> Result<Read, String> {
    if !(200..300).contains(&status) {
        return Err(format!("the page answered with {status}"));
    }
    if bytes.len() >= LARGEST_PAGE {
        return Err("the page is larger than 5 MB".to_owned());
    }
    if bytes.starts_with(b"%PDF") || bytes.contains(&0) {
        return Err(
            "that address is a file, not a web page. Download it, then add the file.".to_owned(),
        );
    }
    let text = web_search::html_to_text(&String::from_utf8_lossy(&bytes));
    let place = address.split_once("://").map_or(address, |(_, rest)| rest);
    let name = safe_name(place).unwrap_or_else(|| "page".to_owned());
    Ok((format!("{name}.html"), bytes, text))
}

#[cfg(test)]
#[path = "tests/source.rs"]
mod tests;
