use super::*;

fn drawn(data: &str) -> Result<Vec<Stroke>, String> {
    strokes(&lines(data)?)
}

fn off((x, y): (i32, i32), middle: f32, r: f32) -> f32 {
    ((x as f32 - middle).hypot(y as f32 - middle) - r).abs()
}

#[test]
fn a_circle_is_round_for_every_kind_of_app() {
    for r in [8.0, 40.0, 300.0] {
        let data = format!("M{} 500a{r} {r} 0 1 0 0 .01z", 500.0 + r);
        let stroke = &drawn(&data).unwrap()[0];
        // One that looks once a moment, and joins what it saw.
        let seen: Vec<_> = stroke.iter().filter_map(|m| m.last().copied()).collect();
        for pair in seen.windows(2) {
            let ((ax, ay), (bx, by)) = (pair[0], pair[1]);
            assert!(
                off(((ax + bx) / 2, (ay + by) / 2), 500.0, r) < 3.0,
                "{r}: {pair:?}"
            );
        }
        // One that takes all of it.
        assert!(stroke.iter().flatten().all(|p| off(*p, 500.0, r) < 1.0));
        assert!(
            (6..70).contains(&stroke.len()),
            "{r}: {} moments",
            stroke.len()
        );
    }
}

#[test]
fn a_straight_line_is_over_in_a_moment_and_each_m_is_a_stroke() {
    let both = drawn("M10 10L200 90M5 5L6 6").unwrap();
    assert_eq!(both.len(), 2);
    assert_eq!(both[0], [vec![(10, 10)], vec![(200, 90)]]);
    // A dot.
    assert_eq!(drawn("M7 8").unwrap(), [[vec![(7, 8)], vec![(7, 8)]]]);
}

#[test]
fn a_path_without_end_is_refused() {
    let long = "M0 0".to_owned() + &"a50 50 0 1 1 1 0".repeat(300);
    assert!(drawn(&long).unwrap_err().contains("split"));
}
