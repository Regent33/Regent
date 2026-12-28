use super::*;

fn near(a: Point, b: Point) -> bool {
    (a.0 - b.0).abs() < 0.05 && (a.1 - b.1).abs() < 0.05
}

fn read(data: &str) -> Vec<Vec<Point>> {
    lines(data).unwrap()
}

#[test]
fn straight_lines_in_every_spelling() {
    let square = vec![(1.0, 2.0), (5.0, 2.0), (5.0, 6.0), (1.0, 6.0), (1.0, 2.0)];
    for data in [
        "M1 2 L5 2 L5 6 L1 6 Z",
        "M1,2H5V6H1Z",
        "m1 2 4 0 0 4-4 0z",
        "M1 2l4 0l0 4l-4 0z ",
        "M1 2 5 2 5 6 1 6 1 2Z",
    ] {
        assert_eq!(read(data), std::slice::from_ref(&square), "{data}");
    }
    // Numbers that lean on each other, and a line from where the last one closed.
    let two = read("M.5.5 1e1-2zl1 1");
    assert_eq!(two[0], [(0.5, 0.5), (10.0, -2.0), (0.5, 0.5)]);
    assert_eq!(two[1], [(0.5, 0.5), (1.5, 1.5)]);
}

#[test]
fn curves_go_through_where_they_should() {
    let bend = &read("M0 0C0 10 10 10 10 0S20 -10 20 0")[0];
    assert!(near(bend[BENDS / 2], (5.0, 7.5)), "{bend:?}");
    assert!(near(bend[BENDS + BENDS / 2], (15.0, -7.5)), "{bend:?}");
    let bow = &read("M0 0Q5 10 10 0T20 0")[0];
    assert!(near(bow[BENDS / 2], (5.0, 5.0)));
    assert!(near(bow[BENDS + BENDS / 2], (15.0, -5.0)));
}

#[test]
fn an_arc_keeps_its_distance_from_the_middle() {
    // Half a circle over the top, the flags written against each other.
    for data in ["M0 5A5 5 0 0 1 10 5", "M0 5a5 5 0 0110 0"] {
        let half = &read(data)[0];
        assert!(half.len() > 20, "{data}");
        for p in half {
            assert!(((p.0 - 5.0).hypot(p.1 - 5.0) - 5.0).abs() < 0.01, "{p:?}");
            assert!(p.1 <= 5.01, "over the top: {p:?}");
        }
    }
}

#[test]
fn a_mistake_is_told_before_anything_is_drawn() {
    let told = lines("M0 0L4 4Lx9").unwrap_err();
    assert!(told.contains("L4 4L"), "{told}");
    for wrong in ["", "hello", "L4 4", "M1", "M0 0 L 9e9 1", "M0 0 L1 1 &"] {
        assert!(lines(wrong).is_err(), "{wrong}");
    }
}
