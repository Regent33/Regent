//! Unit tests for `image_preview`'s decode limits (file-size rule; #[path]).

use super::{build, is_animated};

const NOT_DECODABLE: &str = "image could not be decoded for preview";

fn crc32(data: &[u8]) -> u32 {
    let mut crc = !0u32;
    for byte in data {
        crc ^= u32::from(*byte);
        for _ in 0..8 {
            crc = if crc & 1 == 1 {
                (crc >> 1) ^ 0xEDB8_8320
            } else {
                crc >> 1
            };
        }
    }
    !crc
}

fn chunk(out: &mut Vec<u8>, kind: &[u8; 4], body: &[u8]) {
    out.extend((body.len() as u32).to_be_bytes());
    let mut checked = kind.to_vec();
    checked.extend(body);
    out.extend(&checked);
    out.extend(crc32(&checked).to_be_bytes());
}

/// A few dozen bytes whose header claims `w` x `h` RGBA pixels: a valid
/// signature, IHDR and the start of IDAT, but no pixel data to back the claim.
fn png_claiming(w: u32, h: u32) -> Vec<u8> {
    let mut out = b"\x89PNG\r\n\x1a\n".to_vec();
    let mut ihdr = Vec::new();
    ihdr.extend(w.to_be_bytes());
    ihdr.extend(h.to_be_bytes());
    ihdr.extend([8, 6, 0, 0, 0]);
    chunk(&mut out, b"IHDR", &ihdr);
    chunk(&mut out, b"IDAT", &[0x78, 0x9c, 0x01, 0x00]);
    chunk(&mut out, b"IEND", &[]);
    out
}

#[test]
fn a_header_claiming_30000_square_is_refused_not_decoded() {
    let bytes = png_claiming(30_000, 30_000);
    assert!(
        bytes.len() < 100,
        "the file is tiny; only the claim is huge"
    );
    let error = build(bytes, "image/png").err().expect("refused");
    assert_eq!(error, NOT_DECODABLE);
}

#[test]
fn one_side_over_20000_is_refused_even_when_thin() {
    let error = build(png_claiming(20_001, 1), "image/png")
        .err()
        .expect("refused");
    assert_eq!(error, NOT_DECODABLE);
}

/// A GIF whose logical screen claims `w` x `h` and holds two 1x1 frames (so it
/// reads as animated): about 50 bytes, but the frame walk composites onto a
/// full canvas for each frame.
fn gif_claiming(w: u16, h: u16) -> Vec<u8> {
    let mut out = b"GIF89a".to_vec();
    out.extend(w.to_le_bytes());
    out.extend(h.to_le_bytes());
    // Global colour table of two entries, background 0, no aspect ratio.
    out.extend([0x80, 0, 0]);
    out.extend([0, 0, 0, 255, 255, 255]);
    let frame = [
        0x2C, 0, 0, 0, 0, 1, 0, 1, 0, 0, // 1x1 image descriptor at 0,0
        0x02, 0x02, 0x44, 0x01, 0x00, // LZW data
    ];
    out.extend(frame);
    out.extend(frame);
    out.push(0x3B);
    out
}

/// A RIFF/WEBP file with an animated VP8X header claiming `w` x `h`.
fn animated_webp_claiming(w: u32, h: u32) -> Vec<u8> {
    let le24 = |n: u32| n.saturating_sub(1).to_le_bytes()[..3].to_vec();
    let mut vp8x = vec![0x02, 0, 0, 0]; // animation flag
    vp8x.extend(le24(w));
    vp8x.extend(le24(h));
    let mut body = b"WEBP".to_vec();
    body.extend(b"VP8X");
    body.extend((vp8x.len() as u32).to_le_bytes());
    body.extend(vp8x);
    body.extend(b"ANIM");
    body.extend(6u32.to_le_bytes());
    body.extend([0u8; 6]);
    body.extend(b"ANMF"); // the decoder wants one frame chunk to call it animated
    body.extend(32u32.to_le_bytes());
    body.extend([0u8; 32]);
    let mut out = b"RIFF".to_vec();
    out.extend((body.len() as u32).to_le_bytes());
    out.extend(body);
    out
}

#[test]
fn a_tiny_gif_claiming_20000_square_is_refused_before_any_frame_walk() {
    let bytes = gif_claiming(20_000, 20_000);
    assert!(
        bytes.len() < 100,
        "the file is tiny; only the claim is huge"
    );
    let error = build(bytes, "image/gif").err().expect("refused");
    assert_eq!(error, NOT_DECODABLE);
}

#[test]
fn an_animated_webp_claiming_a_huge_canvas_is_refused() {
    let error = build(animated_webp_claiming(12_000, 12_000), "image/webp")
        .err()
        .expect("refused");
    assert_eq!(error, NOT_DECODABLE);
}

#[test]
fn a_small_animated_gif_still_passes_through() {
    let bytes = gif_claiming(64, 64);
    let preview = build(bytes.clone(), "image/gif").expect("passes");
    assert_eq!(preview.bytes, bytes);
    assert_eq!(preview.size, Some((64, 64)));
}

#[test]
fn a_frameless_gif_whose_walk_fails_is_refused_not_passed_through() {
    // 8000 x 8000 clears the header check (256 MB of canvas is the ceiling's
    // edge) but no frame backs it: the limit-checked walk errors.
    let mut bytes = gif_claiming(8_000, 8_000);
    bytes.truncate(6 + 4 + 3 + 6); // header, screen, colour table, no frames
    bytes.push(0x3B);
    let error = build(bytes, "image/gif").err().expect("refused");
    assert_eq!(error, NOT_DECODABLE);
}

#[test]
fn a_big_canvas_gif_whose_frames_cannot_be_composited_is_refused() {
    // Readable header, 256 MB canvas at the ceiling's edge, real frames.
    let error = build(gif_claiming(8_000, 8_000), "image/gif")
        .err()
        .expect("refused");
    assert_eq!(error, NOT_DECODABLE);
}

/// Critic K6: the walk counts up to two frames and drops each one, so it no
/// longer holds two composited canvases; its answer is unchanged.
#[test]
fn the_frame_walk_counts_frames_and_keeps_its_answer() {
    use image::ImageFormat::Gif;
    assert_eq!(is_animated(&gif_claiming(64, 64), Some(Gif)), Ok(true));
    let mut one = gif_claiming(64, 64);
    one.truncate(one.len() - 16); // drop the second frame and the trailer
    one.push(0x3B);
    assert_eq!(is_animated(&one, Some(Gif)), Ok(false));
    // Frames that cannot be composited on a canvas at the ceiling's edge.
    let bogus = is_animated(&gif_claiming(8_000, 8_000), Some(Gif));
    assert_eq!(bogus, Err(NOT_DECODABLE.to_owned()));
}
