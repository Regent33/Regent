use super::super::pixel;
use super::*;

fn ink(rows: &[&str]) -> Ink {
    Ink {
        width: rows[0].len(),
        height: rows.len(),
        dark: rows
            .iter()
            .flat_map(|r| r.bytes().map(|b| b == b'#'))
            .collect(),
    }
}

const AREA: Rect = Rect {
    x: 1000,
    y: 500,
    width: 400,
    height: 200,
};

#[test]
fn a_thick_stroke_becomes_one_line_through_its_middle() {
    let bar = "#".repeat(40);
    let gap = ".".repeat(40);
    let bar = ink(&[&gap, &bar, &bar, &bar, &bar, &bar, &gap]);
    let lines = written(bar, &AREA);
    assert_eq!(lines.len(), 1, "{lines:?}");
    let (first, last) = (pixel(lines[0][0]), pixel(*lines[0].last().unwrap()));
    // From left to right, in the middle, and within its margins.
    assert!(
        first.0 >= 1030 && last.0 <= 1370 && last.0 - first.0 > 300,
        "{first:?} {last:?}"
    );
    assert!((590..=610).contains(&first.1) && (590..=610).contains(&last.1));
}

#[test]
fn a_ring_is_closed_and_two_letters_are_two_strokes() {
    let ring = [
        "..######............",
        ".##....##......##...",
        ".#......#......##...",
        ".#......#......##...",
        ".##....##......##...",
        "..######.......##...",
    ];
    let lines = written(ink(&ring), &AREA);
    assert_eq!(lines.len(), 2, "{lines:?}");
    let round = &lines[0];
    let (a, b) = (pixel(round[0]), pixel(*round.last().unwrap()));
    assert!(
        (a.0 - b.0).abs() < 60 && (a.1 - b.1).abs() < 60,
        "{a:?} {b:?}"
    );
    assert!(written(ink(&["....", "...."]), &AREA).is_empty());
}
