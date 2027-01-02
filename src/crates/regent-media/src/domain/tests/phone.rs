use super::*;

fn text(words: &str, px: f64, [left, top, right, bottom]: [f64; 4]) -> Words {
    Words {
        words: words.into(),
        px,
        left,
        top,
        right,
        bottom,
    }
}

#[test]
fn words_under_the_apps_buttons_are_named_worst_first() {
    // On 1080x1920 the free part is 269 to 1248 down and 65 to 1015 across.
    let fine = text("Fine", 90.0, [65.0, 269.0, 1015.0, 1248.0]);
    let moments = vec![
        (
            0.0,
            vec![
                fine.clone(),
                text("Buy now", 60.0, [200.0, 1300.0, 800.0, 1400.0]),
            ],
        ),
        (
            3700.0,
            vec![fine, text("Buy now", 60.0, [200.0, 1400.0, 800.0, 1500.0])],
        ),
        (
            5000.0,
            vec![text("Logo", 60.0, [200.0, 100.0, 500.0, 180.0])],
        ),
        (
            6000.0,
            vec![text("Wide", 60.0, [0.0, 600.0, 1070.0, 700.0])],
        ),
    ];
    let said = faults(&moments, 1080, 1920);
    assert_eq!(said.len(), 1, "{said:?}");
    let names = said[0].split("there: ").nth(1).unwrap();
    assert_eq!(
        names,
        "\"Buy now\" 252 px too low at 3.7 s; \"Logo\" 169 px too high at 5 s; \
         \"Wide\" 65 px too far left at 6 s"
    );
}

#[test]
fn small_letters_are_measured_as_on_a_film_1080_wide() {
    let at = [200.0, 600.0, 400.0, 700.0];
    // 30 px is what the kit's .body is; on a film 720 wide 37 px are 55.
    let moments = vec![(1000.0, vec![text("body", 30.24, at), text("big", 55.0, at)])];
    let said = faults(&moments, 1080, 1920);
    assert_eq!(
        said,
        ["too small on a phone (at least 55 px on a film 1080 wide): \"body\" 30 px at 1 s"]
    );
    let half = vec![(0.0, vec![text("fine", 37.0, [100.0, 400.0, 300.0, 500.0])])];
    assert!(faults(&half, 720, 1280).is_empty());
}

#[test]
fn many_names_are_counted_and_only_tall_films_are_for_phones() {
    let lots = (0..7).map(|i| {
        text(
            &format!("w{i}"),
            20.0 + f64::from(i),
            [200.0, 600.0, 400.0, 700.0],
        )
    });
    let said = faults(&[(0.0, lots.collect())], 1080, 1920);
    assert!(
        said[0].contains("\"w0\" 20 px") && said[0].ends_with("; and 3 more"),
        "{said:?}"
    );
    assert!(is_vertical(1080, 1920) && is_vertical(390, 844));
    assert!(!is_vertical(1080, 1350) && !is_vertical(1080, 1080) && !is_vertical(1920, 1080));
}
