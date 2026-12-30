//! Non-text payload of an OOXML document: embedded media files and hyperlink
//! targets. Documents are rarely text-only — a deck can carry its content in
//! pictures, and links are invisible in stripped text (the rels XML holds
//! them). Extraction never fails the read: any error degrades to "no media".

use super::extractors::{MAX_TEXT, unpacked_text};
use std::io::Read;
use std::path::Path;

/// Cap on extracted images per document — a 200-slide deck of photos should
/// not flood the scratch area (the first N carry the shape).
const MAX_IMAGES: usize = 40;
/// Nor should one that says it is a gigabyte: it is left out.
const MAX_IMAGE: u64 = 64 << 20;

/// Extracts embedded media to `<media_dir>/<file-stem>-media/` and collects
/// hyperlink targets from every `.rels` part. Returns (image paths, links).
pub(super) fn media_and_links(path: &Path, media_dir: Option<&Path>) -> (Vec<String>, Vec<String>) {
    let Ok(file) = std::fs::File::open(path) else {
        return (Vec::new(), Vec::new());
    };
    let Ok(mut archive) = zip::ZipArchive::new(file) else {
        return (Vec::new(), Vec::new());
    };

    let names: Vec<String> = (0..archive.len())
        .filter_map(|i| Some(archive.name_for_index(i)?.ok()?.into_owned()))
        .collect();

    let (mut links, mut left) = (Vec::new(), MAX_TEXT);
    for name in names.iter().filter(|n| n.ends_with(".rels")) {
        let part = archive.by_name(name).ok();
        if let Some(xml) = part.and_then(|part| unpacked_text(part, left).ok()) {
            left -= xml.len() as u64;
            links.extend(hyperlink_targets(&xml));
        }
    }
    links.sort();
    links.dedup();

    let mut images: Vec<String> = Vec::new();
    if let Some(dir) = media_dir {
        let stem = path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("document");
        let out_dir = dir.join(format!("{stem}-media"));
        let pictures = names.iter().filter_map(|n| Some((n, picture_ending(n)?)));
        for (name, ending) in pictures.take(MAX_IMAGES) {
            let mut bytes = Vec::new();
            let read = archive.by_name(name).ok().and_then(|part| {
                let mut part = part.take(MAX_IMAGE + 1);
                part.read_to_end(&mut bytes).ok()
            });
            if read.is_none_or(|size| size as u64 > MAX_IMAGE) {
                continue;
            }
            let target = out_dir.join(format!("image-{}.{ending}", images.len() + 1));
            match std::fs::create_dir_all(&out_dir).and_then(|()| std::fs::write(&target, &bytes)) {
                Ok(()) => images.push(target.display().to_string()),
                Err(error) => {
                    tracing::warn!(%error, media = name, "embedded media extraction failed");
                }
            }
        }
    }
    (images, links)
}

/// What a picture in the document ends in, `None` for any other part. Only
/// this much of its name is used: a document must never choose where something
/// is written. One called `..\\..\\Startup\\hello.cmd` once did (2026-12-27).
fn picture_ending(name: &str) -> Option<&'static str> {
    const KINDS: &[&str] = &[
        "png", "jpg", "jpeg", "gif", "bmp", "webp", "tif", "tiff", "svg", "emf", "wmf",
    ];
    let media = ["word/media/", "ppt/media/", "xl/media/"];
    let (_, ending) = name.rsplit_once('.')?;
    let known = KINDS.iter().find(|kind| ending.eq_ignore_ascii_case(kind));
    known
        .copied()
        .filter(|_| media.iter().any(|p| name.starts_with(p)))
}

/// `Target="…"` of every hyperlink `<Relationship>` in a rels part. External
/// links only — internal anchors (`TargetMode` absent, relative targets) are
/// navigation noise, not content.
fn hyperlink_targets(xml: &str) -> Vec<String> {
    xml.split("<Relationship")
        .filter(|chunk| chunk.contains("/hyperlink\""))
        .filter_map(|chunk| {
            let start = chunk.find("Target=\"")? + "Target=\"".len();
            let end = chunk[start..].find('"')? + start;
            let target = &chunk[start..end];
            target.starts_with("http").then(|| target.to_owned())
        })
        .collect()
}
