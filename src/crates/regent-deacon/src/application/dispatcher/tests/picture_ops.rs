//! Unit tests for `picture_ops` (repo convention: tests/ folder via #[path]).

use super::{character, cut};
use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use image::{DynamicImage, ImageFormat, Rgb, RgbImage};
use serde_json::json;
use std::io::Cursor;

fn file(image: &DynamicImage, format: ImageFormat) -> Vec<u8> {
    let mut out = Cursor::new(Vec::new());
    image.write_to(&mut out, format).unwrap();
    out.into_inner()
}

/// What is kept of a photo: its type, and the picture itself.
async fn kept(bytes: &[u8]) -> (String, DynamicImage) {
    let value = cut(STANDARD.encode(bytes)).await.unwrap();
    let uri = value["photo"].as_str().unwrap();
    let (head, data) = uri.split_once(";base64,").unwrap();
    let image = image::load_from_memory(&STANDARD.decode(data).unwrap()).unwrap();
    (head.to_owned(), image)
}

/// White, with one dark side: `dark(x, y)` says where.
fn photo(w: u32, h: u32, dark: impl Fn(u32, u32) -> bool) -> DynamicImage {
    DynamicImage::ImageRgb8(RgbImage::from_fn(w, h, |x, y| {
        Rgb(if dark(x, y) { [0; 3] } else { [255; 3] })
    }))
}

#[tokio::test]
async fn a_photo_becomes_a_small_square_from_its_middle() {
    // The outer quarters are dark: none of them is in the square.
    let wide = photo(2400, 1200, |x, _| !(600..1800).contains(&x));
    let (mime, image) = kept(&file(&wide, ImageFormat::Png)).await;
    assert_eq!((image.width(), image.height()), (512, 512));
    assert_eq!(mime, "data:image/jpeg");
    assert!(image.to_rgb8().pixels().all(|p| p.0[0] > 240));
    // A small one is never blown up.
    let (_, image) = kept(&file(&photo(90, 60, |_, _| true), ImageFormat::Png)).await;
    assert_eq!((image.width(), image.height()), (60, 60));
}

/// Phones store a photo lying down and note which way they were held.
#[tokio::test]
async fn a_photo_from_a_phone_stands_upright() {
    let lying = file(&photo(600, 300, |_, y| y < 150), ImageFormat::Jpeg);
    let mut app1 = b"Exif\0\0II*\0\x08\0\0\0\x01\0".to_vec();
    app1.extend(b"\x12\x01\x03\0\x01\0\0\0\x06\0\0\0\0\0\0\0"); // turn right to see it
    let mut turned = lying[..2].to_vec();
    turned.extend([0xFF, 0xE1]);
    turned.extend((app1.len() as u16 + 2).to_be_bytes());
    turned.extend(app1);
    turned.extend(&lying[2..]);
    let (_, image) = kept(&turned).await;
    let image = image.to_rgb8();
    assert!(image.get_pixel(10, 150).0[0] > 200, "left was the bottom");
    assert!(image.get_pixel(290, 150).0[0] < 50, "right was the top");
}

#[tokio::test]
async fn what_is_no_photo_is_refused() {
    let words = cut(STANDARD.encode("just words")).await.unwrap_err();
    assert!(words.contains("not a photo"), "{words}");
    assert!(cut("%%%".into()).await.unwrap_err().contains("base64"));
}

#[test]
fn a_character_is_three_words_and_maybe_a_drawing() {
    let rows = vec!["..####....ff.."; 14];
    for good in [
        json!({"shape": "teapot", "color": "sky", "face": "wink"}),
        json!({"shape": "drawn:a1", "color": "sky", "face": "wink", "drawing": rows}),
    ] {
        assert_eq!(character(&good), Ok(()), "{good}");
    }
    for bad in [
        json!("teapot"),
        json!({"shape": "teapot", "color": "sky"}),
        json!({"shape": "", "color": "sky", "face": "wink"}),
        json!({"shape": "x".repeat(33), "color": "sky", "face": "wink"}),
        json!({"shape": "teapot", "color": 3, "face": "wink"}),
        json!({"shape": "teapot", "color": "sky", "face": "wink", "html": "x"}),
        json!({"shape": "teapot", "color": "sky", "face": "wink", "drawing": vec!["#"; 33]}),
    ] {
        assert!(character(&bad).is_err(), "{bad}");
    }
}
