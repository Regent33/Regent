//! The Windows text reader on a made-up picture (`words.png`, two lines of
//! Arial at known places).
use super::*;
use crate::domain::reading::find_phrase;

/// The picture, as if it were a monitor left of the main one.
const PLACE: Rect = Rect {
    x: -560,
    y: 100,
    width: 560,
    height: 110,
};

#[test]
fn words_are_read_where_they_are_drawn() {
    let picture = image::load_from_memory(include_bytes!("words.png")).unwrap();
    let words = match read(&picture.to_rgb8(), PLACE) {
        Ok(words) => words,
        Err(why) if why.contains("no text reader") => return eprintln!("skipped: {why}"),
        Err(why) => panic!("{why}"),
    };
    let near = |found: Rect, (x, y, width, height): (i32, i32, i32, i32)| {
        let off = [
            found.x - (PLACE.x + x),
            found.y - (PLACE.y + y),
            found.width - width,
            found.height - height,
        ];
        assert!(off.iter().all(|d| d.abs() <= 3), "{off:?}");
    };
    // One word, where the picture has it.
    let grew = find_phrase(&words, "grew");
    assert_eq!(grew.len(), 1);
    near(grew[0].whole(), (123, 28, 47, 16));
    // A sentence, over both of its lines.
    let said = find_phrase(&words, "twelve percent last quarter, and costs");
    assert_eq!(said.len(), 1);
    assert_eq!((said[0].off, said[0].lines.len()), (0, 2));
    near(said[0].lines[0], (176, 24, 180, 20));
    near(said[0].lines[1], (30, 64, 173, 20));
}

#[test]
fn a_part_of_the_picture_is_cut_out_row_by_row() {
    let at = |x, y, width, height| Rect {
        x,
        y,
        width,
        height,
    };
    // 3 by 2 pixels, each with its number in every colour.
    let rgb: Vec<u8> = (0..6).flat_map(|n| [n; 3]).collect();
    let part = cut(&rgb, at(-10, 5, 3, 2), at(-9, 6, 2, 1));
    assert_eq!(part, [4, 4, 4, 5, 5, 5]);
}
