//! Unit tests for `image_ops` (extracted for the file-size rule; same module
//! tree via #[path] — `use super::*` still sees the parent).

use super::{MAX_FILE_BYTES, read_image};
use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use image::{ImageReader, RgbImage, RgbaImage};
use std::io::Cursor;
use std::path::PathBuf;

/// Smallest thing that reads as a PNG on disk; content is never parsed here.
const PNG: &[u8] = b"\x89PNG\r\n\x1a\nDATA";

#[test]
fn inlines_a_small_image_as_a_data_uri() {
    let root = tempfile::tempdir().unwrap();
    std::fs::write(root.path().join("shot.png"), PNG).unwrap();
    let roots = vec![root.path().to_path_buf()];

    let got = read_image(&roots, "shot.png").unwrap();
    assert_eq!(got["mime"], "image/png");
    let uri = got["data_uri"].as_str().unwrap();
    assert!(uri.starts_with("data:image/png;base64,"), "{uri}");
    assert!(uri.len() > "data:image/png;base64,".len());
}

/// The path the app actually sends for a model-emitted image: absolute.
/// `Path::join` returns it unchanged, so it takes the same within-root gate.
#[test]
fn an_absolute_path_inside_a_root_resolves() {
    let root = tempfile::tempdir().unwrap();
    let file = root.path().join("shot.png");
    std::fs::write(&file, PNG).unwrap();
    let roots = vec![root.path().to_path_buf()];

    let got = read_image(&roots, &file.display().to_string()).unwrap();
    assert_eq!(got["mime"], "image/png");
}

#[test]
fn a_later_root_is_tried_when_the_first_misses() {
    let miss = tempfile::tempdir().unwrap();
    let hit = tempfile::tempdir().unwrap();
    std::fs::write(hit.path().join("shot.png"), PNG).unwrap();
    let roots = vec![miss.path().to_path_buf(), hit.path().to_path_buf()];

    assert!(read_image(&roots, "shot.png").is_ok());
}

#[test]
fn rejects_traversal_out_of_every_root() {
    let root = tempfile::tempdir().unwrap();
    let outside = tempfile::tempdir().unwrap();
    let secret = outside.path().join("secret.png");
    std::fs::write(&secret, PNG).unwrap();
    let roots = vec![root.path().to_path_buf()];

    // Relative climb…
    let rel = format!(
        "../{}/secret.png",
        outside.path().file_name().unwrap().to_str().unwrap()
    );
    assert!(read_image(&roots, &rel).is_err());
    // …and the absolute form of the same file.
    assert!(read_image(&roots, &secret.display().to_string()).is_err());
}

#[test]
fn rejects_a_path_that_is_not_an_image() {
    let root = tempfile::tempdir().unwrap();
    std::fs::write(root.path().join("secrets.env"), b"KEY=1").unwrap();
    let roots = vec![root.path().to_path_buf()];

    // Never a general file-read oracle: the extension gate runs before the
    // path is even resolved.
    assert!(read_image(&roots, "secrets.env").is_err());
}

#[test]
fn rejects_an_image_over_the_attachment_cap() {
    let root = tempfile::tempdir().unwrap();
    let big = vec![0u8; usize::try_from(MAX_FILE_BYTES).unwrap() + 1];
    std::fs::write(root.path().join("huge.png"), &big).unwrap();
    let roots = vec![root.path().to_path_buf()];

    let error = read_image(&roots, "huge.png").unwrap_err();
    assert!(error.contains("exceeds"), "{error}");
}

#[test]
fn a_missing_file_is_an_error_not_a_panic() {
    let root = tempfile::tempdir().unwrap();
    let roots: Vec<PathBuf> = vec![root.path().to_path_buf()];

    assert!(read_image(&roots, "ghost.png").is_err());
    assert!(read_image(&[], "shot.png").is_err());
}

/// Decode the data URI of a reply back into pixels.
fn decode(got: &serde_json::Value) -> image::DynamicImage {
    let uri = got["data_uri"].as_str().unwrap();
    let (_, b64) = uri.split_once(";base64,").unwrap();
    let bytes = STANDARD.decode(b64).unwrap();
    ImageReader::new(Cursor::new(bytes))
        .with_guessed_format()
        .unwrap()
        .decode()
        .unwrap()
}

/// A 4000x3000 PNG: noise in the top rows so the file is over the 5 MB
/// pass-through size, flat below so the test stays fast.
fn big_png(path: &std::path::Path) {
    let mut img = RgbImage::new(4000, 3000);
    let mut seed = 12345u32;
    for (_, y, px) in img.enumerate_pixels_mut() {
        if y < 600 {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            *px = image::Rgb([(seed >> 8) as u8, (seed >> 16) as u8, (seed >> 24) as u8]);
        }
    }
    img.save(path).unwrap();
}

#[test]
fn a_large_png_becomes_a_capped_jpeg_that_keeps_the_original_size() {
    let root = tempfile::tempdir().unwrap();
    let file = root.path().join("big.png");
    big_png(&file);
    assert!(std::fs::metadata(&file).unwrap().len() > 5 * 1024 * 1024);
    let roots = vec![root.path().to_path_buf()];

    let got = read_image(&roots, "big.png").unwrap();
    assert_eq!(got["mime"], "image/jpeg");
    assert_eq!(
        (got["width"].as_u64(), got["height"].as_u64()),
        (Some(4000), Some(3000))
    );
    let preview = decode(&got);
    assert_eq!(preview.width().max(preview.height()), 2048);
}

#[test]
fn a_large_png_with_alpha_stays_a_png() {
    let root = tempfile::tempdir().unwrap();
    RgbaImage::new(3000, 100)
        .save(root.path().join("wide.png"))
        .unwrap();
    let roots = vec![root.path().to_path_buf()];

    let got = read_image(&roots, "wide.png").unwrap();
    assert_eq!(got["mime"], "image/png");
    assert_eq!(got["width"], 3000);
    assert_eq!(decode(&got).width(), 2048);
}

#[test]
fn a_tiff_is_converted_to_a_png() {
    let root = tempfile::tempdir().unwrap();
    RgbImage::new(1, 4)
        .save(root.path().join("scan.tiff"))
        .unwrap();
    let roots = vec![root.path().to_path_buf()];

    let got = read_image(&roots, "scan.tiff").unwrap();
    assert_eq!(got["mime"], "image/png");
    assert_eq!(
        (got["width"].as_u64(), got["height"].as_u64()),
        (Some(1), Some(4))
    );
    assert_eq!(decode(&got).height(), 4);
}

/// A 3000-px-wide GIF with two frames: over the side cap, yet animated, so it
/// must go through byte for byte (re-encoding would freeze it).
#[test]
fn an_animated_gif_passes_through_unchanged() {
    use image::codecs::gif::GifEncoder;
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("loop.gif");
    let mut enc = GifEncoder::new(std::fs::File::create(&path).unwrap());
    for _ in 0..2 {
        enc.encode_frame(image::Frame::new(RgbaImage::new(3000, 10)))
            .unwrap();
    }
    drop(enc);
    let roots = vec![root.path().to_path_buf()];

    let got = read_image(&roots, "loop.gif").unwrap();
    assert_eq!(got["mime"], "image/gif");
    let uri = got["data_uri"].as_str().unwrap();
    let (_, b64) = uri.split_once(";base64,").unwrap();
    assert_eq!(STANDARD.decode(b64).unwrap(), std::fs::read(&path).unwrap());
}

#[test]
fn a_small_web_image_passes_through_with_its_size() {
    let root = tempfile::tempdir().unwrap();
    RgbImage::new(30, 20)
        .save(root.path().join("tiny.png"))
        .unwrap();
    let roots = vec![root.path().to_path_buf()];

    let got = read_image(&roots, "tiny.png").unwrap();
    assert_eq!(
        (got["width"].as_u64(), got["height"].as_u64()),
        (Some(30), Some(20))
    );
}

/// No AVIF decoder is built in: a small file passes through as `image/avif`
/// (the webview decodes it), and the extension counts as an image.
#[test]
fn a_small_avif_passes_through() {
    let root = tempfile::tempdir().unwrap();
    std::fs::write(root.path().join("pic.avif"), b"\0\0\0\x1cftypavif").unwrap();
    let roots = vec![root.path().to_path_buf()];

    let got = read_image(&roots, "pic.avif").unwrap();
    assert_eq!(got["mime"], "image/avif");
}
