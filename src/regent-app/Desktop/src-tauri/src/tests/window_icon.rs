use super::sizes;

/// Windows' display scale steps, 100% to 300%.
const SCALES: [f64; 8] = [1.0, 1.25, 1.5, 1.75, 2.0, 2.25, 2.5, 3.0];

/// The icon file the exe embeds (tauri-build, resource 32512).
const ICO: &[u8] = include_bytes!("../../icons/icon.ico");

/// Each image's (width, height) in file order, read from the ICO directory:
/// a 6-byte header (0, type 1, count), then one 16-byte entry per image whose
/// first two bytes are width and height, with 0 meaning 256.
fn ico_sizes(ico: &[u8]) -> Vec<(i32, i32)> {
    assert_eq!(&ico[..4], &[0, 0, 1, 0], "icon.ico is not an ICO file");
    let count = u16::from_le_bytes([ico[4], ico[5]]) as usize;
    let px = |b: u8| if b == 0 { 256 } else { i32::from(b) };
    (0..count)
        .map(|i| (px(ico[6 + 16 * i]), px(ico[7 + 16 * i])))
        .collect()
}

#[test]
fn sizes_follow_the_display_scale() {
    assert_eq!(sizes(1.0), (32, 16));
    assert_eq!(sizes(1.25), (40, 20));
    assert_eq!(sizes(1.5), (48, 24));
    assert_eq!(sizes(1.75), (56, 28));
    assert_eq!(sizes(2.0), (64, 32));
    assert_eq!(sizes(3.0), (96, 48));
}

/// Tauri's own window icon is the file's first image, and it is what the
/// taskbar shows before `apply` runs and if loading the resource fails.
#[test]
fn the_first_icon_is_windows_own_32_px() {
    assert_eq!(ico_sizes(ICO)[0], (32, 32));
}

/// Every size a scale step asks for is drawn, not stretched from a neighbour.
#[test]
fn icon_ico_holds_every_size_each_scale_asks_for() {
    let have = ico_sizes(ICO);
    for scale in SCALES {
        let (big, small) = sizes(scale);
        for px in [big, small] {
            assert!(
                have.contains(&(px, px)),
                "{}% needs a {px} px icon",
                scale * 100.0
            );
        }
    }
}
