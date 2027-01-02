use super::*;
use crate::domain::timeline::sample_ms;

fn still(w: u32, h: u32, colour: [u8; 3]) -> Vec<u8> {
    let [r, g, b] = colour;
    let mut out = Cursor::new(Vec::new());
    RgbaImage::from_pixel(w, h, Rgba([r, g, b, 255]))
        .write_to(&mut out, ImageFormat::Png)
        .unwrap();
    out.into_inner()
}

#[test]
fn nine_stills_make_one_small_picture_in_reading_order() {
    let times = sample_ms(20.0);
    // As the walk takes them: 320 wide, whatever the film's shape.
    for (w, h) in [(320, 180), (320, 569), (320, 320)] {
        let stills: Vec<_> = (0..9).map(|i| still(w, h, [i * 25, 0, 200])).collect();
        let jpeg = contact_sheet(&stills, &times).unwrap();
        let sheet = image::load_from_memory(&jpeg).unwrap().to_rgb8();
        let (sw, sh) = sheet.dimensions();
        // About 750 pixels a token: every shape costs the same small sum.
        assert!(sw * sh / 750 < 950, "{sw}x{sh}");
        for i in 0..9u32 {
            let (x, y) = ((2 * (i % 3) + 1) * sw / 6, (2 * (i / 3) + 1) * sh / 6);
            let red = i32::from(sheet.get_pixel(x, y).0[0]);
            assert!(
                (red - i as i32 * 25).abs() < 9,
                "still {i} of {w}x{h} is {red}"
            );
        }
    }
}

#[test]
fn each_still_has_its_second_under_it() {
    let black = vec![still(320, 180, [0, 0, 0]); 2];
    let read = |times: [f64; 2]| {
        let jpeg = contact_sheet(&black, &times).unwrap();
        image::load_from_memory(&jpeg).unwrap().to_luma8()
    };
    let lit = |g: &image::GrayImage| g.pixels().filter(|p| p.0[0] > 200).count();
    // "1.1" has 8 + 1 + 8 dots, "8.8" 13 + 1 + 13, each of 3 by 3 pixels.
    let (few, many) = (lit(&read([1100.0, 1100.0])), lit(&read([8800.0, 8800.0])));
    assert!(few > 200 && many > few + 100, "{few} {many}");
    assert!(contact_sheet(&[b"no picture".to_vec()], &[0.0]).is_none());
}
